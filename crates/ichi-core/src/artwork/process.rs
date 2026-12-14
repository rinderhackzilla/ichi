//! Image processing once on import (ADR-0010 "Verarbeitung"): size, dominant color (32×32 average), alpha and the
//! `w300` thumb (JPEG q85; PNG if the image has transparency).
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};

/// Upper bound for a source file [A, ADR-0010 "z. B. 20 MB"].
pub const MAX_BYTES: usize = 20 * 1024 * 1024;
pub const THUMB_WIDTH: u32 = 300;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Processed {
    pub width: u32,
    pub height: u32,
    /// `#rrggbb`
    pub dominant_color: String,
    pub has_alpha: bool,
    /// Extension of the original (`jpg`/`png`), from the file signature.
    pub ext: &'static str,
    pub thumb: Vec<u8>,
}

/// `None`: too large, not JPEG/PNG by signature, or not decodable.
pub fn process(bytes: &[u8]) -> Option<Processed> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let format = image::guess_format(bytes).ok()?;
    let ext = match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        _ => return None,
    };
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 << 20);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let has_alpha = img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p[3] < 255);
    let thumb_img = if img.width() > THUMB_WIDTH || img.height() > 900 {
        img.resize(THUMB_WIDTH, 900, FilterType::Triangle)
    } else {
        img.clone()
    };
    let mut thumb = Vec::new();
    if has_alpha {
        thumb_img
            .write_to(&mut std::io::Cursor::new(&mut thumb), ImageFormat::Png)
            .ok()?;
    } else {
        JpegEncoder::new_with_quality(&mut thumb, 85)
            .encode_image(&DynamicImage::ImageRgb8(thumb_img.to_rgb8()))
            .ok()?;
    }
    Some(Processed {
        width: img.width(),
        height: img.height(),
        dominant_color: dominant_color(&img),
        has_alpha,
        ext,
        thumb,
    })
}

/// Average of the 32×32 downscale, weighted by alpha (fully transparent pixels do not count).
fn dominant_color(img: &DynamicImage) -> String {
    let small = img.resize_exact(32, 32, FilterType::Triangle).to_rgba8();
    let (mut sum, mut weight) = ([0u64; 3], 0u64);
    for p in small.pixels() {
        let a = u64::from(p[3]);
        for c in 0..3 {
            sum[c] += u64::from(p[c]) * a;
        }
        weight += a;
    }
    let avg = |c: usize| sum[c].checked_div(weight).unwrap_or(0);
    format!("#{:02x}{:02x}{:02x}", avg(0), avg(1), avg(2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    fn encode(img: DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut out = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut out), format)
            .unwrap();
        out
    }

    #[test]
    fn jpeg_cover_is_measured_and_thumbed() {
        let img = RgbImage::from_pixel(600, 900, Rgb([200, 10, 10]));
        let p = process(&encode(DynamicImage::ImageRgb8(img), ImageFormat::Jpeg)).unwrap();
        assert_eq!(
            (p.width, p.height, p.ext, p.has_alpha),
            (600, 900, "jpg", false)
        );
        // JPEG is lossy; the color stays close.
        let r = u8::from_str_radix(&p.dominant_color[1..3], 16).unwrap();
        assert!(r > 180, "{}", p.dominant_color);
        let t = image::load_from_memory(&p.thumb).unwrap();
        assert_eq!(image::guess_format(&p.thumb).unwrap(), ImageFormat::Jpeg);
        assert_eq!((t.width(), t.height()), (300, 450));
    }

    #[test]
    fn png_logo_keeps_alpha_and_small_images_are_not_upscaled() {
        let mut img = RgbaImage::from_pixel(200, 50, Rgba([0, 0, 0, 0]));
        for x in 0..100 {
            for y in 0..50 {
                img.put_pixel(x, y, Rgba([0, 0, 255, 255]));
            }
        }
        let p = process(&encode(DynamicImage::ImageRgba8(img), ImageFormat::Png)).unwrap();
        assert_eq!((p.ext, p.has_alpha), ("png", true));
        // Transparent pixels do not count (only the resize edge blends a little).
        assert!(
            p.dominant_color.starts_with("#0000f"),
            "{}",
            p.dominant_color
        );
        assert_eq!(image::guess_format(&p.thumb).unwrap(), ImageFormat::Png);
        let t = image::load_from_memory(&p.thumb).unwrap();
        assert_eq!((t.width(), t.height()), (200, 50));
        // An opaque PNG has no alpha.
        let opaque = RgbaImage::from_pixel(10, 10, Rgba([1, 2, 3, 255]));
        let p = process(&encode(DynamicImage::ImageRgba8(opaque), ImageFormat::Png)).unwrap();
        assert!(!p.has_alpha);
    }

    #[test]
    fn rejects_other_formats_garbage_and_oversize() {
        assert_eq!(process(b"GIF89a\x01\x00\x01\x00\x00\x00\x00;"), None);
        assert_eq!(process(b"not an image"), None);
        let mut truncated = encode(
            DynamicImage::ImageRgb8(RgbImage::new(64, 64)),
            ImageFormat::Png,
        );
        truncated.truncate(40);
        assert_eq!(process(&truncated), None);
        assert_eq!(process(&vec![0u8; MAX_BYTES + 1]), None);
    }
}
