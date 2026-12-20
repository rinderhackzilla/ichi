import { useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { visibleSections, type SectionId } from '../shared/layout';
import { useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, UserPreferences } from '../shared/ipc/api';
import { artworkUrl } from '../shared/ipc/artwork';
import type { ForYouPick } from '../shared/library/home';
import { homeGames, isInstalled, recentGames, selectVisibleGames, type LibraryQuery } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { GameTitle, HeroArt } from './CoverArt';
import { Ownership, useForYouReason, useGameFacts, useHomeData, useStageAction } from './HomeParts';
import { PlatformLogo } from './PlatformLogo';
import type { useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;

/** Tiles per row before the "Alle …" tile (the row scrolls with the focus). */
const ROW_LIMIT = 14;

interface Row {
  id: string;
  kind: SectionId<'home'>;
  title: string;
  games: GameDto[];
  /** "Für dich": the reason per game. */
  picks?: Map<string, ForYouPick>;
  /** The tile after the last game ("Alle 23 installierten Spiele"). */
  all?: { label: string; run: () => void };
}

/** The row the user was in, so B (back) from a game page returns to it (concept: restore the chosen element). */
let rememberedRow: string | null = null;

/**
 * Big Picture Home, "Stille Bühne" (docs/design/concepts/home, 2026-12-20), its own composition for the couch:
 * the focused game's artwork fills the screen, its copy and one action sit on the left, below is exactly one row of
 * wide tiles. ←/→ moves through the row and the stage follows; ↓/↑ switches the row (and with it the stage);
 * A (Enter) plays or installs the focused game, X opens its game page, Y searches. Rows: installed games with the
 * recent ones first, "Für dich" (owned, never started), favourites, collections, all games (Settings → Seiten).
 */
export function Home({ api, games, preferences, collections = [], onSelect, onExit, actions, gamepad = false, returning = false, onLibrary }: {
  api: Api;
  games: GameDto[];
  preferences: UserPreferences;
  collections?: Collection[];
  onSelect: (id: string) => void;
  onExit: () => void;
  actions: Actions;
  gamepad?: boolean;
  /** Coming back along the way back: the app restores the focus, Home keeps the row it had. */
  returning?: boolean;
  onLibrary?: (query: Partial<LibraryQuery>) => void;
}) {
  const t = useTranslation();
  const { ui } = useI18n();
  const language = useLanguage();
  const { allGames, favorites } = homeGames(games, preferences, 0, language);
  const order = visibleSections('home', preferences) as SectionId<'home'>[];
  const visible = useMemo(() => selectVisibleGames(games, preferences, 'fullscreen', language), [games, preferences, language]);
  const data = useHomeData(api, visible, collections, preferences, null, false);
  const exit = useRef<HTMLButtonElement>(null);
  const track = useRef<HTMLUListElement>(null);
  const isEmpty = allGames.length === 0;

  const rows = useMemo((): Row[] => {
    const installed = allGames.filter(isInstalled);
    const recent = preferences.continuePlaying ? recentGames(installed, preferences.continuePlayingLimit, language) : [];
    const rest = installed.filter(game => !recent.includes(game)).sort((a, b) => a.sortTitle.localeCompare(b.sortTitle, language));
    const byId = new Map(allGames.map(game => [game.gameId, game]));
    const list: Row[] = [];
    for (const kind of order) {
      if (kind === 'hero') continue;
      if (kind === 'installed') {
        const shown = [...recent, ...rest].slice(0, ROW_LIMIT);
        list.push({
          id: 'installed', kind, games: shown,
          title: recent.length ? t('Weiterspielen & installiert', 'Continue & installed') : t('Installiert', 'Installed'),
          all: onLibrary && installed.length > shown.length ? { label: t(`Alle ${installed.length} installierten Spiele`, `All ${installed.length} installed games`), run: () => onLibrary({ installedOnly: true, sort: 'lastPlayed' }) } : undefined,
        });
      } else if (kind === 'forYou') {
        const picks = data.forYou.slice(0, ROW_LIMIT);
        list.push({ id: 'forYou', kind, games: picks.map(pick => pick.game), picks: new Map(picks.map(pick => [pick.game.gameId, pick])), title: t('Für dich · aus deiner Bibliothek', 'For you · from your library') });
      } else if (kind === 'favorites') {
        list.push({ id: 'favorites', kind, games: favorites.slice(0, ROW_LIMIT), title: ui.favorites });
      } else if (kind === 'collections') {
        if (!preferences.collectionShelves) continue;
        for (const collection of collections) {
          const members = collection.gameIds.map(id => byId.get(id)).filter((game): game is GameDto => !!game);
          list.push({ id: `collection:${collection.id}`, kind, games: members.slice(0, ROW_LIMIT), title: collection.name });
        }
      } else if (kind === 'allGames') {
        const shown = allGames.slice(0, ROW_LIMIT);
        list.push({
          id: 'allGames', kind, games: shown, title: ui.allGames,
          all: onLibrary && allGames.length > shown.length ? { label: t(`Ganze Bibliothek · ${allGames.length} Spiele`, `Whole library · ${allGames.length} games`), run: () => onLibrary({}) } : undefined,
        });
      }
    }
    return list.filter(row => row.games.length > 0);
  }, [allGames, favorites, order.join(','), data.forYou, collections, preferences.continuePlaying, preferences.continuePlayingLimit, preferences.collectionShelves, language, onLibrary]);

  const [rowId, setRowId] = useState<string | null>(() => returning ? rememberedRow : null);
  const index = Math.max(0, rows.findIndex(row => row.id === rowId));
  const row = rows[index];
  const next = rows[index + 1];
  const [focusedId, setFocusedId] = useState<string | null>(null);
  const stageGame = row?.games.find(game => game.gameId === focusedId) ?? row?.games[0];
  rememberedRow = row?.id ?? null;

  // Entering Home: the first tile of the top row; a new row: its first tile. Coming back, the app restores the focus.
  const skipFocus = useRef(returning);
  useLayoutEffect(() => {
    if (skipFocus.current) { skipFocus.current = false; return; }
    const target = isEmpty ? exit.current : track.current?.querySelector<HTMLButtonElement>('button');
    (target ?? document.querySelector<HTMLButtonElement>('.bp-stage button'))?.focus({ preventScroll: true });
    if (track.current) track.current.scrollLeft = 0;
  }, [isEmpty, row?.id]);

  if (isEmpty) {
    return (
      <section className="empty">
        <h2>{ui.homeEmpty}</h2>
        <p>{ui.homeSetup}</p>
        <button ref={exit} type="button" className="primary" onClick={onExit}>{ui.toDesktop}</button>
      </section>
    );
  }

  const switchRow = (delta: 1 | -1) => {
    const target = rows[index + delta];
    if (!target) return false;
    setFocusedId(null);
    setRowId(target.id);
    return true;
  };
  const keys = (event: KeyboardEvent<HTMLUListElement>) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    // ↓ always stays in the rows (nothing lies below); ↑ from the top row goes up to the stage's buttons.
    if (event.key === 'ArrowDown') {
      switchRow(1);
      event.preventDefault();
    } else if (event.key === 'ArrowUp' && switchRow(-1)) event.preventDefault();
  };

  return (
    <div className="bp-home" data-row={row?.kind}>
      {stageGame && <StageArt game={stageGame} />}
      {order.includes('hero') && stageGame && row && <Stage game={stageGame} row={row} actions={actions} onSelect={onSelect} />}
      {row && (
        <section className="bp-row" aria-label={row.title}>
          <h2>{row.title}</h2>
          <ul ref={track} className="bp-track" onKeyDown={keys}>
            {row.games.map(game => <li key={game.gameId}><Tile game={game} actions={actions} onSelect={onSelect} onFocus={() => setFocusedId(game.gameId)} /></li>)}
            {row.all && <li><button type="button" className="bp-all" onClick={row.all.run}>{row.all.label}</button></li>}
          </ul>
          {stageGame && <FocusCaption game={stageGame} />}
          {next && <p className="bp-next" aria-hidden="true">↓ {next.title}</p>}
        </section>
      )}
      <Legend game={stageGame} actions={actions} gamepad={gamepad} />
    </div>
  );
}

/** The focused game's artwork across the whole screen; a new game fades in (no fade with reduced motion). */
function StageArt({ game }: { game: GameDto }) {
  return (
    <div className="bp-home-art" aria-hidden="true">
      <div key={game.gameId} className="bp-home-art-layer"><HeroArt heroId={game.heroId} coverId={game.coverId} /></div>
    </div>
  );
}

/** The copy on the left: context, wordmark, facts (or the reason in "Für dich"), the A and X actions. */
function Stage({ game, row, actions, onSelect }: { game: GameDto; row: Row; actions: Actions; onSelect: (id: string) => void }) {
  const t = useTranslation();
  const { formatAgo, ui } = useI18n();
  const action = useStageAction(actions)(game);
  const facts = useGameFacts()(game);
  const reasonOf = useForYouReason();
  const pick = row.picks?.get(game.gameId);
  const reason = pick ? reasonOf(pick) : null;
  const eyebrow = row.kind === 'forYou'
    ? <><b>{t('Für dich', 'For you')}</b> · {t('schon in deiner Bibliothek, nie gestartet', 'already in your library, never started')}</>
    : game.status === 'running' ? <><span className="live-dot" aria-hidden="true" /><b>{ui.running}</b></>
      : game.lastPlayedAt ? <><b>{ui.continuePlaying}</b> · {formatAgo(game.lastPlayedAt)}</>
        : <b>{isInstalled(game) ? t('Bereit zum Spielen', 'Ready to play') : t('Aus deiner Bibliothek', 'From your library')}</b>;
  return (
    <section className="bp-stage" aria-label={row.kind === 'forYou' ? t('Für dich', 'For you') : ui.continuePlaying}>
      <p className="bp-eyebrow">{eyebrow}</p>
      <GameTitle as="h2" title={game.displayTitle} logoId={game.logoId} />
      {reason ? <p className="bp-why">{reason}</p> : (
        <p className="bp-facts">
          {facts.played && <span><b>{facts.played}</b> {t('gespielt', 'played')}</span>}
          <span><PlatformLogo platform={game.platform} size={18} />{facts.platform}</span>
          <Ownership kind={facts.ownership}>{facts.ownershipLabel}</Ownership>
        </p>
      )}
      <div className="bp-actions">
        {action && (
          <button type="button" className="primary bp-primary" disabled={action.disabled} onClick={action.run}>
            <span className="bp-glyph" aria-hidden="true">A</span>{action.label}
          </button>
        )}
        <button type="button" className="bp-veil" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}>
          <span className="bp-glyph" aria-hidden="true">X</span>{t('Spielseite', 'Game page')}
        </button>
      </div>
    </section>
  );
}

/** A wide tile: the game's backdrop with its wordmark and the ownership dot. A (Enter, click) plays or installs. */
function Tile({ game, actions, onSelect, onFocus }: { game: GameDto; actions: Actions; onSelect: (id: string) => void; onFocus: () => void }) {
  const t = useTranslation();
  const [logoFailed, setLogoFailed] = useState(false);
  const action = useStageAction(actions)(game);
  const installed = isInstalled(game);
  return (
    <button type="button" className="bp-tile" data-game-id={game.gameId} onFocus={onFocus}
      onClick={() => {
        // A plays, switches to or installs the game; a game without such an action opens its page.
        if (!action) onSelect(game.gameId);
        else if (!action.disabled) action.run();
      }}>
      <span className="bp-tile-art"><HeroArt heroId={game.heroId} coverId={game.coverId} /></span>
      {game.logoId && !logoFailed
        ? <img className="bp-tile-logo" src={artworkUrl(game.logoId, 'original')} alt="" aria-hidden="true" decoding="async" draggable={false} onError={() => setLogoFailed(true)} />
        : <span className="bp-tile-name" aria-hidden="true">{game.displayTitle}</span>}
      <span className="sr-only">{game.displayTitle}{action ? `, ${action.label}` : ''}</span>
      <span className="bp-dot" data-kind={installed ? 'installed' : 'owned'} role="img" aria-label={installed ? t('Installiert', 'Installed') : t('Nicht installiert', 'Not installed')} />
    </button>
  );
}

/** Under the row: the focused game's name and state in words (the dot alone is never enough). */
function FocusCaption({ game }: { game: GameDto }) {
  const t = useTranslation();
  const { formatAgo, sourceName } = useI18n();
  const state = isInstalled(game)
    ? game.lastPlayedAt ? t(`Installiert · zuletzt ${formatAgo(game.lastPlayedAt)}`, `Installed · last played ${formatAgo(game.lastPlayedAt)}`) : t('Installiert · noch nie gespielt', 'Installed · never played')
    : t(`Im Besitz · nicht installiert · ${sourceName[game.platform]}`, `Owned · not installed · ${sourceName[game.platform]}`);
  return (
    <p className="bp-focus-cap" aria-hidden="true">
      <strong dir="auto">{game.displayTitle}</strong>
      <Ownership kind={isInstalled(game) ? 'installed' : 'owned'}>{state}</Ownership>
    </p>
  );
}

/** The legend at the foot follows the focused game (A: play or install) and the input (controller or keyboard). */
function Legend({ game, actions, gamepad }: { game: GameDto | undefined; actions: Actions; gamepad: boolean }) {
  const t = useTranslation();
  const action = useStageAction(actions);
  const primary = game && action(game);
  const label = primary?.label ?? t('Spielseite', 'Game page');
  const hints: [string, string][] = gamepad
    ? [['A', label], ['X', t('Spielseite', 'Game page')], ['Y', t('Suchen', 'Search')], ['☰', t('Desktop', 'Desktop')]]
    : [['↵', label], ['↑ ↓', t('Reihe', 'Row')], ['Strg K', t('Suchen', 'Search')], ['Esc', t('Desktop', 'Desktop')]];
  return (
    <footer className="bp-legend" aria-label={t('Steuerung', 'Controls')}>
      {hints.map(([key, text]) => <span key={key}><kbd>{key}</kbd>{text}</span>)}
    </footer>
  );
}
