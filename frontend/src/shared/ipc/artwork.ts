/** WebView2 maps the registered ichi-img scheme to this host (ADR-0010). */
export function artworkUrl(id: string, variant: 'w300' | 'original'): string {
  return `http://ichi-img.localhost/${encodeURIComponent(id)}/${variant}`;
}

export function artworkPreviewUrl(assetRef: string): string {
  return `http://ichi-img.localhost/preview/${encodeURIComponent(assetRef)}`;
}
