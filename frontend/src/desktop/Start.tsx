import { Fragment, type ReactNode } from 'react';
import { formatClock, useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, StoreDetails, UserPreferences } from '../shared/ipc/api';
import { artworkUrl } from '../shared/ipc/artwork';
import { visibleSections, type SectionId } from '../shared/layout';
import { missingGames, newGames, readyToPlay, weekSummary, type ForYouPick, type WeekSummary } from '../shared/library/home';
import { homeHighlights, isInstalled, selectVisibleGames, type LibraryQuery } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { CoverArt, GameTitle, HeroArt } from './CoverArt';
import { hoursText, Ownership, ownershipOf, useForYouReason, useGameFacts, useHomeData, useStageAction, type WishEntry } from './HomeParts';
import { Icon } from './Icons';
import { CollectionShelves, FreeGames } from './Modules';
import { PlatformLogo } from './PlatformLogo';
import { StoreShelf, useFeatured, useStoreDetails, type StoreCategory } from './Store';
import { canOpenInstallPage, type useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;
type T = ReturnType<typeof useTranslation>;

const READY_LIMIT = 8;
const RECENT_LIMIT = 3;

/**
 * Desktop Start, "Stille Bühne" (docs/design/concepts/home, 2026-12-20). From top to bottom:
 * 1. the stage "Weiterspielen": the last played game, its artwork dissolving into the page, one filled action;
 *    the last played games as small cards at its foot,
 * 2. "Bereit zum Spielen": installed games only,
 * 3. "Für dich": a game from the library never started, with its reason; beside it the last 7 days of ICHI sessions
 *    and "Gut zu wissen" (new games, wishlist deals, missing files),
 * 4. the user's collections, 5. "Aus deiner Wunschliste" (small, priced, with its source), 6. the Steam teaser.
 * The page takes its atmosphere from the stage game's artwork (no brand colour). Settings → Seiten orders the
 * sections (ADR-0022). Every block without data is left out.
 */
export function Start({ api, games, preferences, collections = [], actions, onSelect, onStoreApp, onStore, onLibrary }: {
  api: Api;
  games: GameDto[];
  preferences: UserPreferences;
  collections?: Collection[];
  actions: Actions;
  onSelect: (id: string) => void;
  onStoreApp: (appId: number) => void;
  onStore: (category: StoreCategory | null) => void;
  /** Opens the library with these filters (a drill-down; back returns to Start). */
  onLibrary: (query: Partial<LibraryQuery>) => void;
}) {
  const language = useLanguage();
  const t = useTranslation();
  const { ui } = useI18n();
  const visible = selectVisibleGames(games, preferences, 'desktop', language);
  const order = visibleSections('start', preferences) as SectionId<'start'>[];
  const heroShown = order.includes('hero');
  const { hero, recent } = homeHighlights(visible, preferences.continuePlaying ? Math.min(RECENT_LIMIT, preferences.continuePlayingLimit) : 0, language, heroShown);
  const ready = readyToPlay(visible, heroShown ? hero?.gameId : null, READY_LIMIT, language);
  const data = useHomeData(api, visible, collections, preferences, hero?.gameId, order.includes('wishlist'));
  const shelfClass = preferences.coverSize === 'compact' ? 'library compact-covers' : 'library';
  const discoverEnabled = preferences.showStore || preferences.freeGames;
  const ambient = hero && (hero.heroId ?? hero.coverId);

  const sections: Record<SectionId<'start'>, () => ReactNode> = {
    hero: () => hero && <Stage api={api} game={hero} actions={actions} onSelect={onSelect} storeEnabled={preferences.showStore} />,
    continue: () => recent.length > 0 && <RecentStrip games={recent} onSelect={onSelect} />,
    installed: () => ready.games.length > 0 && (
      <section className="home-band" aria-label={t('Bereit zum Spielen', 'Ready to play')}>
        <div className="home-head">
          <h2>{t('Bereit zum Spielen', 'Ready to play')}</h2>
          <button type="button" className="home-link" onClick={() => onLibrary({ installedOnly: true, sort: 'lastPlayed' })}>
            {t(`${ready.total} installiert`, `${ready.total} installed`)}<Icon name="arrow" />
          </button>
        </div>
        <ul className="home-covers" aria-label={t('Installierte Spiele', 'Installed games')}>
          {ready.games.map(game => <li key={game.gameId}><CoverTile game={game} actions={actions} onSelect={onSelect} /></li>)}
        </ul>
      </section>
    ),
    forYou: () => <ForYou games={visible} picks={data.forYou} sessions={data.sessions} wishes={data.wishes} actions={actions}
      onSelect={onSelect} onStoreApp={preferences.showStore ? onStoreApp : undefined} onLibrary={onLibrary} onDiscover={discoverEnabled ? () => onStore(null) : undefined} />,
    collections: () => collections.length > 0 && (
      <div className={`${shelfClass} home-collections`}>
        <CollectionShelves collections={collections} games={visible} onSelect={onSelect} actions={actions} />
      </div>
    ),
    wishlist: () => data.wishes.length > 0 && (
      <Wishlist entries={data.wishes} onOpen={preferences.showStore ? onStoreApp : undefined} onAll={discoverEnabled ? () => onStore(null) : undefined} />
    ),
    discover: () => <Discover api={api} store={preferences.showStore} freeGames={preferences.freeGames} onOpen={onStoreApp} onAll={onStore} />,
  };
  return (
    <div className="start home-desk">
      <h1 className="sr-only">Start</h1>
      {ambient && <div className="home-ambient" aria-hidden="true"><img key={ambient} src={artworkUrl(ambient, 'w300')} alt="" decoding="async" draggable={false} /></div>}
      {order.map(id => <Fragment key={id}>{sections[id]()}</Fragment>)}
      {!hero && ready.games.length === 0 && <p className="home-quiet">{ui.homeEmpty}</p>}
    </div>
  );
}

/** "zuletzt gestern, 23:40" (the clock only within two days, where it still says something). */
function lastPlayedText(game: GameDto, formatAgo: (iso: string) => string, language: string, t: T) {
  if (!game.lastPlayedAt) return null;
  const recent = Date.now() - Date.parse(game.lastPlayedAt) < 2 * 86_400_000;
  const ago = formatAgo(game.lastPlayedAt);
  return t(`zuletzt ${ago}${recent ? `, ${formatClock(game.lastPlayedAt, language as 'de')}` : ''}`, `last played ${ago}${recent ? `, ${formatClock(game.lastPlayedAt, 'en')}` : ''}`);
}

/**
 * The stage: artwork on the right, masked into the page to the left and bottom, the copy on calm ground. The Steam
 * background stands in only when the game has no wide artwork and the Store module is on.
 */
function Stage({ api, game, actions, onSelect, storeEnabled }: { api: Api; game: GameDto; actions: Actions; onSelect: (id: string) => void; storeEnabled: boolean }) {
  const t = useTranslation();
  const language = useLanguage();
  const { formatAgo, ui } = useI18n();
  const details = useStoreDetails(api, storeEnabled && !game.heroId ? { gameId: game.gameId } : null);
  const action = useStageAction(actions)(game);
  const facts = useGameFacts()(game);
  const context = game.status === 'running' ? ui.running : game.status === 'launching' ? ui.launching : game.lastPlayedAt ? ui.continuePlaying : t('Aus deiner Bibliothek', 'From your library');
  const when = game.status === 'running' || game.status === 'launching' ? null : lastPlayedText(game, formatAgo, language, t);
  return (
    <section className="home-stage" data-status={game.status} aria-label={ui.continuePlaying}>
      <div className="home-stage-art">
        {!game.heroId && details?.background
          ? <span className="hero-art" aria-hidden="true"><img src={details.background} alt="" decoding="async" /></span>
          : <HeroArt heroId={game.heroId} coverId={game.coverId} />}
      </div>
      <div className="home-stage-copy">
        <p className="home-eyebrow">
          {game.status === 'running' && <span className="live-dot" aria-hidden="true" />}
          <b>{context}</b>{when && <> · {when}</>}
        </p>
        <GameTitle as="h2" title={game.displayTitle} logoId={game.logoId} />
        <p className="home-facts">
          {facts.played && <span><b>{facts.played}</b> {t('gespielt', 'played')}</span>}
          <span className="home-platform"><PlatformLogo platform={game.platform} size={14} />{facts.platform}</span>
          <Ownership kind={facts.ownership}>{facts.ownershipLabel}</Ownership>
        </p>
        <div className="home-actions">
          {action && (
            <button type="button" className="primary home-primary" disabled={action.disabled} onClick={action.run}>
              {action.kind === 'launch' && <Icon name="play" />}{action.kind === 'install' && <Icon name="download" />}{action.label}
            </button>
          )}
          <button type="button" className="home-quiet-button" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}>{t('Zur Spielseite', 'Game page')}</button>
        </div>
      </div>
    </section>
  );
}

/** The last played games as three small veiled cards at the foot of the stage (or on their own without one). */
function RecentStrip({ games, onSelect }: { games: GameDto[]; onSelect: (id: string) => void }) {
  const { formatAgo, ui } = useI18n();
  return (
    <section className="home-recent-strip" aria-label={ui.recentlyPlayed}>
      <ul>
        {games.map(game => (
          <li key={game.gameId}>
            <button type="button" className="home-mini" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}>
              <span className="home-mini-art"><HeroArt heroId={game.heroId} coverId={game.coverId} /></span>
              <span className="home-mini-copy">
                <strong dir="auto">{game.displayTitle}</strong>
                <span>{game.lastPlayedAt ? formatAgo(game.lastPlayedAt) : ''}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** A cover of "Bereit zum Spielen": a click opens the game page, Ctrl+Enter starts the game (like the library). */
function CoverTile({ game, actions, onSelect }: { game: GameDto; actions: Actions; onSelect: (id: string) => void }) {
  const t = useTranslation();
  const { formatAgo } = useI18n();
  const caption = game.status === 'running' ? t('Läuft gerade', 'Running')
    : game.lastPlayedAt ? formatAgo(game.lastPlayedAt) : t('Noch nie gespielt', 'Never played');
  return (
    <button type="button" className="home-cover" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}
      onKeyDown={event => {
        if (event.ctrlKey && event.key === 'Enter') {
          event.preventDefault();
          actions.quick(game);
        }
      }}>
      <span className="card-media home-cover-art">
        <CoverArt coverId={game.coverId} title={game.displayTitle} />
        {game.favorite && <span className="favorite-mark" role="img" aria-label={t('Favorit', 'Favourite')}>★</span>}
      </span>
      <strong className="home-cover-title" dir="auto" title={game.displayTitle}>{game.displayTitle}</strong>
      <Ownership kind={ownershipOf(game)}>{caption}</Ownership>
    </button>
  );
}

/**
 * "Für dich": on the left the one pick (a game the user owns and never started, preferably one that resembles what
 * they play), on the right the last 7 days of ICHI sessions and up to three notes. Each part is left out without data.
 */
function ForYou({ games, picks, sessions, wishes, actions, onSelect, onStoreApp, onLibrary, onDiscover }: {
  games: GameDto[];
  picks: ForYouPick[];
  sessions: { gameId: string; startedAt: string; endedAt: string | null; minutes: number }[] | null | undefined;
  wishes: WishEntry[];
  actions: Actions;
  onSelect: (id: string) => void;
  onStoreApp?: (appId: number) => void;
  onLibrary: (query: Partial<LibraryQuery>) => void;
  onDiscover?: () => void;
}) {
  const t = useTranslation();
  const pick = picks[0];
  const week = sessions ? weekSummary(sessions, new Date()) : null;
  const notes = useNotes(games, wishes, onSelect, onStoreApp, onLibrary);
  if (!pick && !week && notes.length === 0) return null;
  return (
    <section className="home-band" aria-label={t('Für dich', 'For you')}>
      <div className="home-head">
        <h2>{t('Für dich', 'For you')}</h2>
        {onDiscover && <button type="button" className="home-link" onClick={onDiscover}>{t('Mehr in Entdecken', 'More in Discover')}<Icon name="arrow" /></button>}
      </div>
      <div className="home-two" data-single={!pick || (!week && notes.length === 0) ? '' : undefined}>
        {pick && <Pick pick={pick} actions={actions} onSelect={onSelect} />}
        {(week || notes.length > 0) && (
          <div className="home-side">
            {week && <Week week={week} />}
            {notes.length > 0 && (
              <div className="home-panel">
                <p className="home-eyebrow">{t('Gut zu wissen', 'Good to know')}</p>
                <ul className="home-notes">
                  {notes.map(note => (
                    <li key={note.id}>
                      <button type="button" className="home-note" onClick={note.run}>
                        <Ownership kind={note.kind} />
                        <span className="home-note-text">{note.title}<small>{note.sub}</small></span>
                        <span className="home-note-end">{note.end}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        )}
      </div>
    </section>
  );
}

/** The large pick: the game's artwork across the panel, its reason in one sentence, its one action. */
function Pick({ pick, actions, onSelect }: { pick: ForYouPick; actions: Actions; onSelect: (id: string) => void }) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  const reasonOf = useForYouReason();
  const game = pick.game;
  const details: StoreDetails | null = pick.details;
  const reason = reasonOf(pick);
  const action = useStageAction(actions)(game);
  const background = !game.heroId && details?.background ? details.background : null;
  return (
    <article className="home-pick" data-game-id={game.gameId} aria-label={game.displayTitle}>
      <div className="home-pick-art">
        {background ? <span className="hero-art" aria-hidden="true"><img src={background} alt="" decoding="async" /></span> : <HeroArt heroId={game.heroId} coverId={game.coverId} />}
      </div>
      <div className="home-pick-copy">
        <p className="home-eyebrow">{t('Schon in deiner Bibliothek · nie gestartet', 'Already in your library · never started')}</p>
        <GameTitle as="h2" title={game.displayTitle} logoId={game.logoId} />
        {(details?.shortDescription || reason) && (
          <p className="home-why">{details?.shortDescription && <span>{details.shortDescription} </span>}{reason && <b>{reason}</b>}</p>
        )}
        <div className="home-pick-foot">
          {action ? (
            <button type="button" className="home-veil-button" disabled={action.disabled} onClick={action.run}>
              {action.kind === 'install' ? <Icon name="download" /> : <Icon name="play" />}{action.label}
            </button>
          ) : (
            <button type="button" className="home-veil-button" onClick={() => onSelect(game.gameId)}>{t('Zur Spielseite', 'Game page')}</button>
          )}
          {action && <button type="button" className="home-quiet-button" onClick={() => onSelect(game.gameId)}>{t('Spielseite', 'Game page')}</button>}
          <Ownership kind={ownershipOf(game)}>{isInstalled(game) ? t('Installiert', 'Installed') : t('Im Besitz', 'Owned')} · {sourceName[game.platform]}</Ownership>
        </div>
        {!canOpenInstallPage(game) && !isInstalled(game) && !action && <p className="home-hint">{t(`Installieren über ${sourceName[game.platform]}.`, `Install through ${sourceName[game.platform]}.`)}</p>}
      </div>
    </article>
  );
}

/** "Letzte 7 Tage": ICHI's own sessions, a bar per day; the comparison only when there was play before. */
function Week({ week }: { week: WeekSummary }) {
  const t = useTranslation();
  const language = useLanguage();
  const max = Math.max(...week.days.map(day => day.minutes), 1);
  const hours = Math.floor(week.minutes / 60);
  const minutes = week.minutes % 60;
  const diff = week.minutes - week.previous;
  const compare = week.previous === 0 ? null
    : Math.abs(diff) < 30 ? t('so viel wie die 7 Tage davor', 'as much as the 7 days before')
      : diff > 0 ? t(`${hoursText(diff, t)} mehr als die 7 Tage davor`, `${hoursText(diff, t)} more than the 7 days before`)
        : t(`${hoursText(-diff, t)} weniger als die 7 Tage davor`, `${hoursText(-diff, t)} less than the 7 days before`);
  const weekday = new Intl.DateTimeFormat(language, { weekday: 'narrow' });
  const long = new Intl.DateTimeFormat(language, { weekday: 'long' });
  const today = week.days.length - 1;
  return (
    <div className="home-panel home-week">
      <p className="home-eyebrow">{t('Letzte 7 Tage', 'Last 7 days')}</p>
      <div className="home-week-row">
        <div>
          <p className="home-big">
            {week.minutes === 0 ? <>0<small>{t('Min.', 'min')}</small></> : <>{hours > 0 && <>{hours}<small>{t('Std.', 'h')}</small> </>}{(minutes > 0 || hours === 0) && <>{minutes}<small>{t('Min.', 'min')}</small></>}</>}
          </p>
          <p className="home-eyebrow">
            {week.minutes === 0 ? t('In diesen 7 Tagen nicht gespielt', 'Not played in these 7 days')
              : week.games === 1 ? t('1 Spiel', '1 game') : t(`${week.games} Spiele`, `${week.games} games`)}
            {compare && week.minutes > 0 && <> · {compare}</>}
          </p>
        </div>
        <ol className="home-bars" aria-label={t('Spielzeit pro Tag, mit ICHI erfasst', 'Playtime per day, tracked by ICHI')}>
          {week.days.map((day, index) => {
            const date = new Date(`${day.day}T12:00:00`);
            return (
              <li key={day.day} data-today={index === today || undefined} aria-label={`${long.format(date)}: ${day.minutes ? hoursText(day.minutes, t) : t('nicht gespielt', 'not played')}`}>
                <i style={{ height: `${Math.max(3, Math.round((day.minutes / max) * 54))}px` }} data-peak={day.minutes === max && day.minutes > 0 || undefined} />
                <span aria-hidden="true">{weekday.format(date)}</span>
              </li>
            );
          })}
        </ol>
      </div>
      <p className="home-source">{t('Aus ICHIs Spielverlauf', 'From ICHI’s play history')}</p>
    </div>
  );
}

interface Note { id: string; kind: 'installed' | 'owned' | 'wish'; title: string; sub: string; end: string; run: () => void }

/** "Gut zu wissen", at most three: wishlist deals, new games in the library, games whose files are missing. */
function useNotes(games: GameDto[], wishes: WishEntry[], onSelect: (id: string) => void, onStoreApp: ((appId: number) => void) | undefined, onLibrary: (query: Partial<LibraryQuery>) => void): Note[] {
  const t = useTranslation();
  const language = useLanguage();
  const { formatAgo, sourceName } = useI18n();
  const notes: Note[] = [];
  for (const wish of wishes) {
    const off = wish.details?.discountPercent ?? 0;
    if (off > 0 && onStoreApp && notes.length < 2) {
      notes.push({ id: `wish-${wish.appId}`, kind: 'wish', title: t(`${wish.name} ist im Angebot`, `${wish.name} is on sale`),
        sub: wish.steam ? t('Steam-Wunschliste', 'Steam wishlist') : t('In ICHI gemerkt · Steam', 'Kept in ICHI · Steam'), end: `−${off} %`, run: () => onStoreApp(wish.appId) });
    }
  }
  const fresh = newGames(games);
  if (fresh.length > 0) {
    const platforms = new Intl.ListFormat(language).format([...new Set(fresh.map(game => sourceName[game.platform]))]);
    notes.push({
      id: 'new', kind: 'owned',
      title: fresh.length === 1 ? t(`${fresh[0].displayTitle} ist neu in deiner Bibliothek`, `${fresh[0].displayTitle} is new in your library`)
        : t(`${fresh.length} neue Spiele in deiner Bibliothek`, `${fresh.length} new games in your library`),
      sub: `${platforms} · ${t('seit', 'since')} ${formatAgo(fresh[fresh.length - 1].addedAt)}`,
      end: t('Ansehen', 'View'),
      run: () => fresh.length === 1 ? onSelect(fresh[0].gameId) : onLibrary({ sort: 'added' }),
    });
  }
  const missing = missingGames(games);
  if (missing.length > 0) {
    notes.push({
      id: 'missing', kind: 'owned',
      title: missing.length === 1 ? t(`${missing[0].displayTitle} wurde nicht mehr gefunden`, `${missing[0].displayTitle} was not found anymore`)
        : t(`${missing.length} Spiele wurden nicht mehr gefunden`, `${missing.length} games were not found anymore`),
      sub: t('Installation prüfen', 'Check the installation'),
      end: t('Ansehen', 'View'),
      run: () => missing.length === 1 ? onSelect(missing[0].gameId) : onLibrary({ installedOnly: false, sort: 'name' }),
    });
  }
  return notes.slice(0, 3);
}

/** "Aus deiner Wunschliste": last, small, each with today's Steam price and where it is kept. */
function Wishlist({ entries, onOpen, onAll }: { entries: WishEntry[]; onOpen?: (appId: number) => void; onAll?: () => void }) {
  const t = useTranslation();
  return (
    <section className="home-band home-wish" aria-label={t('Aus deiner Wunschliste', 'From your wishlist')}>
      <div className="home-head">
        <h2>{t('Aus deiner Wunschliste', 'From your wishlist')}</h2>
        {onAll && <button type="button" className="home-link" onClick={onAll}>{t('Wunschliste öffnen', 'Open wishlist')}<Icon name="arrow" /></button>}
      </div>
      <ul className="home-wishes">
        {entries.slice(0, 4).map(entry => {
          const body = (
            <>
              <span className="home-wish-art">{entry.image ? <img src={entry.image} alt="" decoding="async" draggable={false} /> : <span className="cover-fallback" />}</span>
              <span className="home-wish-copy">
                <strong dir="auto">{entry.name || t('Steam-Spiel', 'Steam game')}</strong>
                <WishPrice details={entry.details} />
                <Ownership kind="wish">{entry.steam ? t('Steam-Wunschliste', 'Steam wishlist') : t('In ICHI gemerkt', 'Kept in ICHI')}</Ownership>
              </span>
            </>
          );
          return <li key={entry.appId}>{onOpen ? <button type="button" className="home-wish-item" data-app-id={entry.appId} onClick={() => onOpen(entry.appId)}>{body}</button> : <div className="home-wish-item">{body}</div>}</li>;
        })}
      </ul>
    </section>
  );
}

function WishPrice({ details }: { details: StoreDetails | null | undefined }) {
  const t = useTranslation();
  if (details === undefined) return <span className="home-price">{t('Preis wird geladen …', 'Loading price…')}</span>;
  if (details === null) return <span className="home-price">{t('Preis gerade nicht abrufbar', 'Price not available right now')}</span>;
  if (details.comingSoon) return <span className="home-price">{details.releaseDate ? t(`Erscheint ${details.releaseDate}`, `Releases ${details.releaseDate}`) : t('Erscheint bald', 'Coming soon')}</span>;
  if (details.isFree) return <span className="home-price"><b>{t('Kostenlos', 'Free')}</b></span>;
  return (
    <span className="home-price">
      {details.price && <b>{details.price}</b>}
      <em>{details.discountPercent > 0 ? `−${details.discountPercent} %` : t('Kein Rabatt', 'No discount')}</em>
    </span>
  );
}

/**
 * "Entdecken" on Start is a teaser, not a second Discover page (Joe, 2026-12-16: "schau, was wirklich drauf muss"):
 * one rail of Steam deals, the free games, and the other lists as quiet links into Discover.
 */
function Discover({ api, store, freeGames, onOpen, onAll }: {
  api: Api;
  store: boolean;
  freeGames: boolean;
  onOpen: (appId: number) => void;
  onAll: (category: StoreCategory) => void;
}) {
  const t = useTranslation();
  const featured = useFeatured(api, store);
  if (!store && !freeGames) return null;
  const links = featured ? ([
    ['newReleases', t('Neuerscheinungen', 'New releases')],
    ['topSellers', t('Topseller', 'Top sellers')],
    ['comingSoon', t('Demnächst', 'Coming soon')],
  ] as const).filter(([id]) => featured[id].length > 0) : [];

  return (
    <section className="discover" aria-label={t('Entdecken', 'Discover')}>
      <div className="discover-head">
        <h2>{t('Entdecken', 'Discover')}</h2>
        {links.length > 0 && (
          <nav className="discover-links" aria-label={t('Mehr im Steam Store', 'More in the Steam Store')}>
            {links.map(([id, title]) => <button key={id} type="button" className="shelf-link" onClick={() => onAll(id)}>{title}</button>)}
          </nav>
        )}
      </div>
      {/* Deals on the left, the free games as a quiet list on the right (Joe, 2026-12-16: "links-rechts teilen"). */}
      <div className="discover-split">
        {store && (featured === undefined
          ? <p className="store-note">{t('Steam Store wird geladen …', 'Loading Steam Store…')}</p>
          : featured === null
            ? <p className="store-note">{t('Der Steam Store ist gerade nicht erreichbar. Deine Bibliothek ist davon nicht betroffen.', 'The Steam Store is not reachable right now. Your library is not affected.')}</p>
            : featured.specials.length > 0 && <StoreShelf title={t('Angebote', 'Specials')} items={featured.specials.slice(0, 12)} onOpen={onOpen} onAll={() => onAll('specials')} />)}
        {freeGames && <FreeGames api={api} enabled />}
      </div>
    </section>
  );
}
