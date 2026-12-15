import { useState, type CSSProperties } from 'react';
import { artworkUrl } from '../shared/ipc/artwork';

/**
 * The colour wash behind a detail page (Joe, 2026-12-16: "an den Farben des Headers/Covers orientieren, mit Verläufen
 * und Unschärfen"): the game's own artwork, small, heavily blurred and faded into the page, so every page takes the
 * colours of its game without reading pixels. Decorative only; it appears once the image has loaded.
 */
export function CoverGlow({ src }: { src: string | null | undefined }) {
  const [ready, setReady] = useState<string | null>(null);
  if (!src) return null;
  return (
    <div className="cover-glow" aria-hidden="true" data-ready={ready === src || undefined}>
      <img src={src} alt="" decoding="async" draggable={false} onLoad={() => setReady(src)} />
    </div>
  );
}

/** The small artwork a game's colour wash is made from: its cover first (the most colourful), else its hero. */
export const glowSource = (game: { coverId: string | null; heroId: string | null }) =>
  game.coverId ? artworkUrl(game.coverId, 'w300') : game.heroId ? artworkUrl(game.heroId, 'w300') : null;

export function CoverArt({ coverId, title }: { coverId: string | null; title?: string }) {
  return <Artwork key={coverId} id={coverId} kind="cover" title={title} />;
}

export function HeroArt({ heroId, coverId }: { heroId: string | null; coverId?: string | null }) {
  return <Artwork key={JSON.stringify([heroId, coverId])} id={heroId} kind="hero" coverId={coverId} />;
}

export function GameTitle({ title, logoId, as: Heading }: {
  title: string;
  logoId?: string | null;
  as: 'h1' | 'h2';
}) {
  return <Heading className="stage-title" dir="auto">
    <TitleArtwork key={logoId} title={title} logoId={logoId} />
  </Heading>;
}

function TitleArtwork({ title, logoId }: { title: string; logoId?: string | null }) {
  const [state, setState] = useState<'loading' | 'ready' | 'failed'>('loading');
  return (
    <>
      <span className={state === 'ready' ? 'sr-only' : undefined}>{title}</span>
      {logoId && state !== 'failed' && (
        <img className="stage-logo" src={artworkUrl(logoId, 'original')} alt="" aria-hidden="true"
          hidden={state !== 'ready'} decoding="async" draggable={false}
          onLoad={() => setState('ready')} onError={() => setState('failed')} />
      )}
    </>
  );
}

function Artwork({ id, kind, title, coverId }: { id: string | null; kind: 'cover' | 'hero'; title?: string; coverId?: string | null }) {
  const [attempt, setAttempt] = useState(0);
  const variants = kind === 'cover' ? ['w300', 'original'] as const : ['original', 'w300'] as const;
  const useCover = kind === 'hero' && !!coverId && (!id || attempt >= variants.length);
  const variant = useCover ? variants[attempt - (id ? variants.length : 0)] : variants[attempt];
  const artworkId = useCover ? coverId : id;
  const src = artworkId && variant ? artworkUrl(artworkId, variant) : null;
  const artClass = src ? (useCover ? ' hero-from-cover' : '') : ` ${kind}-fallback`;

  // A missing cover gets its own calm tint from the title, so neighbouring placeholders differ (tokens.css).
  const hue = !src && title ? [...title].reduce((sum, char) => (sum * 31 + char.charCodeAt(0)) % 360, 7) : undefined;
  return (
    <span data-title={src ? undefined : title} className={`${kind}-art${artClass}`} aria-hidden="true"
      style={hue === undefined ? undefined : { '--fallback-hue': hue } as CSSProperties}>
      {src && <img key={src} src={src} alt="" loading={kind === 'cover' ? 'lazy' : 'eager'} decoding="async" draggable={false} onError={() => setAttempt(attempt + 1)} />}
      {/* No wide artwork: the 2:3 cover stands whole on its own blurred backdrop instead of a cut or stretched copy.
          Only landscape cards show it (design.css); stages keep the calm backdrop. */}
      {src && useCover && <img key={`${src}-inset`} className="hero-cover-inset" src={src} alt="" decoding="async" draggable={false} />}
    </span>
  );
}
