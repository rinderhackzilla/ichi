import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from 'react';
import { useI18n } from '../shared/i18n';
import type { GameDto } from '../shared/ipc/api';
import { isNotInstalled } from '../shared/library/select';
import { CoverArt, HeroArt } from './CoverArt';
import { artworkUrl } from '../shared/ipc/artwork';
import { PlatformLogo } from './PlatformLogo';
import { ContextMenu } from './Overlays';
import { Rail } from './Rail';
import { primaryAction, type useGameActions } from './useGameActions';

export interface GameGridProps {
  games: GameDto[];
  onSelect: (id: string) => void;
  actions: ReturnType<typeof useGameActions>;
  recent?: boolean;
  shelf?: boolean;
  label?: string;
  layout?: 'grid' | 'list';
  /**
   * Large libraries: render the first cards and add more while scrolling. The value identifies the query; the same
   * value keeps the rendered count, so returning from a game page finds its card again.
   */
  incremental?: string;
}

const STEP = 96;

/** Shelves scroll sideways in a rail (drag, arrows); the library grid is a plain list. */
function List({ shelf, className, label, children }: { shelf: boolean; className: string; label?: string; children: ReactNode }) {
  return shelf ? <Rail className={className} label={label}>{children}</Rail> : <ul className={className} aria-label={label}>{children}</ul>;
}
let rendered: { key: string; count: number } | null = null;

export function GameShelf({ title, ...props }: Omit<GameGridProps, 'shelf' | 'label'> & { title: string }) {
  if (!props.games.length) return null;
  return (
    <section className={props.recent ? 'game-shelf recent-shelf' : 'game-shelf'} aria-label={title}>
      <h2>{title}</h2>
      <GameGrid {...props} shelf />
    </section>
  );
}

function menuEntry(game: GameDto, ui: ReturnType<typeof useI18n>['ui']) {
  if (game.isTechnical) return null;
  if (game.status === 'launching') return { label: ui.launching, disabled: true };
  if (game.status === 'unavailable') return { label: ui.play, disabled: true };
  const action = primaryAction(game);
  return action && { label: action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : ui.play, disabled: false };
}

function GameState({ game }: { game: GameDto }) {
  const { status, ui } = useI18n();
  switch (game.status) {
    case 'launching': return <span className="state">{ui.launching}</span>;
    case 'running': return <span className="state running">● {ui.running}</span>;
    case 'error': return <span className="state failed">● {ui.launchFailed}</span>;
    case 'unavailable': return <span className="state">{ui.unavailable}</span>;
    case 'notInstalled': return <span className="state owned">{status.notInstalled}</span>;
    default: return null;
  }
}

function moveFocus(event: KeyboardEvent<HTMLButtonElement>, shelf: boolean) {
  const { key, currentTarget } = event;
  if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(key)) return;
  if (shelf && (key === 'ArrowUp' || key === 'ArrowDown')) return;
  const list = currentTarget.closest('ul');
  if (!list) return;
  const buttons = Array.from(list.querySelectorAll<HTMLButtonElement>('.game-card'));
  const current = buttons.indexOf(currentTarget);
  const columns = getComputedStyle(list).gridTemplateColumns.split(' ').length;
  const offset = key === 'ArrowLeft' ? -1 : key === 'ArrowRight' ? 1 : key === 'ArrowUp' ? -columns : columns;
  const next = buttons[current + offset];
  if (!next) return;
  event.preventDefault();
  next.focus();
}

/** tvOS-like parallax (ADR-0017): the pointer position tilts the cover and moves the glare. CSS ignores it on reduced motion. */
function tilt(event: PointerEvent<HTMLButtonElement>) {
  if (event.pointerType !== 'mouse') return;
  const media = event.currentTarget.querySelector<HTMLElement>('.card-media');
  if (!media) return;
  const box = media.getBoundingClientRect();
  if (!box.width || !box.height) return;
  const x = Math.min(1, Math.max(0, (event.clientX - box.left) / box.width));
  const y = Math.min(1, Math.max(0, (event.clientY - box.top) / box.height));
  media.style.setProperty('--tilt-x', `${((0.5 - y) * 8).toFixed(2)}deg`);
  media.style.setProperty('--tilt-y', `${((x - 0.5) * 10).toFixed(2)}deg`);
  media.style.setProperty('--glare-x', `${(x * 100).toFixed(1)}%`);
  media.style.setProperty('--glare-y', `${(y * 100).toFixed(1)}%`);
}

function untilt(event: PointerEvent<HTMLButtonElement>) {
  const media = event.currentTarget.querySelector<HTMLElement>('.card-media');
  ['--tilt-x', '--tilt-y', '--glare-x', '--glare-y'].forEach(name => media?.style.removeProperty(name));
}

export function GameGrid({ games, actions, onSelect, recent = false, shelf = false, label, layout = 'grid', incremental }: GameGridProps) {
  const limited = incremental !== undefined && typeof IntersectionObserver !== 'undefined';
  const remembered = () => (rendered && rendered.key === incremental ? rendered.count : STEP);
  const [count, setCount] = useState(remembered);
  useEffect(() => setCount(remembered()), [incremental]);
  const shown = limited ? games.slice(0, count) : games;
  const more = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!limited || shown.length >= games.length || !more.current) return;
    const observer = new IntersectionObserver(entries => {
      if (!entries.some(entry => entry.isIntersecting)) return;
      setCount(current => {
        const next = current + STEP;
        rendered = { key: incremental!, count: next };
        return next;
      });
    }, { rootMargin: '1600px 0px' });
    observer.observe(more.current);
    return () => observer.disconnect();
  }, [limited, shown.length, games.length, incremental]);
  const { formatAgo, missingText, sourceName, ui } = useI18n();
  const [menu, setMenu] = useState<{ gameId: string; x: number; y: number } | null>(null);
  const pendingClick = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(pendingClick.current), []);
  const trigger = useRef<HTMLButtonElement | null>(null);
  const closeMenu = useCallback(() => {
    trigger.current?.focus();
    setMenu(null);
  }, []);
  const menuGame = menu && games.find(game => game.gameId === menu.gameId);
  const entry = menuGame && menuEntry(menuGame, ui);

  return (
    <>
      <List shelf={shelf} className={`games game-grid${shelf ? ` game-rail${recent ? ' recent-rail' : ''}` : layout === 'list' ? ' game-list' : ''}`} label={label}>
        {shown.map(game => (
          <li key={game.gameId} data-owned={isNotInstalled(game) ? '' : undefined}>
            <button type="button" className="row game-card" data-game-id={game.gameId}
              onClick={event => {
                window.clearTimeout(pendingClick.current);
                const action = primaryAction(game);
                // Keep the card mounted long enough for a pointer double-click to quick-start.
                if (event.detail === 0 || (action !== 'launch' && action !== 'focus')) onSelect(game.gameId);
                else if (event.detail === 1) pendingClick.current = window.setTimeout(() => onSelect(game.gameId), 250);
              }}
              onDoubleClick={() => {
                window.clearTimeout(pendingClick.current);
                actions.quick(game);
              }}
              onKeyDown={event => {
                if (event.ctrlKey && event.key === 'Enter') {
                  event.preventDefault();
                  window.clearTimeout(pendingClick.current);
                  actions.quick(game);
                } else {
                  moveFocus(event, shelf);
                }
              }}
              onPointerMove={tilt}
              onPointerLeave={untilt}
              onContextMenu={event => {
                event.preventDefault();
                window.clearTimeout(pendingClick.current);
                const box = event.currentTarget.getBoundingClientRect();
                const keyboard = event.clientX === 0 && event.clientY === 0;
                trigger.current = event.currentTarget;
                setMenu(menuEntry(game, ui) ? { gameId: game.gameId, x: keyboard ? box.left + 16 : event.clientX, y: keyboard ? box.bottom : event.clientY } : null);
              }}
            >
              <span className="card-media">
                {/* Weiterspielen uses the landscape backdrop with the wordmark; the library keeps the 2:3 cover. */}
                {recent ? <HeroArt heroId={game.heroId} coverId={game.coverId} /> : <CoverArt coverId={game.coverId} title={game.displayTitle} />}
                {recent && game.logoId && <img className="card-logo" src={artworkUrl(game.logoId, 'original')} alt="" aria-hidden="true" decoding="async" draggable={false} onError={event => { event.currentTarget.hidden = true; }} />}
                <span className="card-glare" aria-hidden="true" />
                {game.favorite && <span className="favorite-mark" role="img" aria-label={ui.favorite}>★</span>}
                {!game.isTechnical && <span className="platform-badge" data-platform={game.platform} aria-hidden="true"><PlatformLogo platform={game.platform} size={14} /></span>}
                {game.status === 'launching' && <span className="progress card-progress" aria-hidden="true" />}
              </span>
              <span className="card-meta">
                <strong className="title" dir="auto" title={game.displayTitle}>{game.displayTitle}</strong>
                {(game.installState === 'missing' || game.status === 'missing') && !isNotInstalled(game) && (
                  <span className="missing"><span aria-hidden="true">⚠</span> {missingText}</span>
                )}
                <GameState game={game} />
                <span className="source" data-platform={game.platform}><PlatformLogo platform={game.platform} size={12} />{recent && game.lastPlayedAt ? `${sourceName[game.platform]} · ${formatAgo(game.lastPlayedAt)}` : sourceName[game.platform]}</span>
              </span>
            </button>
            {/* Hover play button (creative-foundation.md §4.3), ready only. A pointer shortcut: keyboard and screen readers
                use Ctrl+Enter and the details, so it stays out of the tab order and the accessibility tree. */}
            {primaryAction(game) === 'launch' && (
              <button type="button" className="card-play" tabIndex={-1} aria-hidden="true" title={ui.play}
                disabled={actions.busy.has(game.gameId)} onMouseDown={event => event.preventDefault()} onClick={() => actions.run(game)}>
                ▶
              </button>
            )}
          </li>
        ))}
      </List>
      {limited && shown.length < games.length && <div ref={more} className="grid-more" aria-hidden="true" />}
      {menu && menuGame && entry && (
        <ContextMenu x={menu.x} y={menu.y} items={[{ ...entry, onSelect: () => actions.run(menuGame) }]} onClose={closeMenu} />
      )}
    </>
  );
}
