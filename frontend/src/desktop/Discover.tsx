// Discover ("Entdecken", 2026-12-15): the Steam Store's charts and deals and the free games, told in the language of
// Home, Library, the game page and Statistics. A stage with one featured game, then new releases, the top seller
// chart, one offers area (free games and deals) and coming soon. Each Steam app appears once on the page. What comes
// from Steam is labelled as such; what is the user's own (games already in the library, "Überrasch mich") carries
// ICHI's library marks. Only data the backend already delivers; nothing is invented or ranked by ICHI.
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { formatDuration, useI18n } from '../shared/i18n';
import type { Api, GameDto, Giveaway, StoreFeatured, StoreItem, UserPreferences } from '../shared/ipc/api';
import { pickRandomGame } from '../shared/library/insights';
import { selectVisibleGames, titleKey } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { HeroArt } from './CoverArt';
import { Icon } from './Icons';
import { FreeGameList } from './Modules';
import { PlatformLogo } from './PlatformLogo';
import { StorePrice, useFeatured, useStoreDetails, useStoreValue, type StoreCategory } from './Store';
import { primaryAction, type useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;

/** Featured games on the stage at most. */
const SPOTLIGHT_SIZE = 5;
const NO_GIVEAWAYS: Giveaway[] = [];
/** Places of the top seller chart. */
const CHART_SIZE = 10;

export interface Spot { item: StoreItem; category: 'newReleases' | 'specials' }
export interface DiscoverPlan {
  spotlight: Spot[];
  topSellers: StoreItem[];
  newReleases: StoreItem[];
  specials: StoreItem[];
  comingSoon: StoreItem[];
}

/** Library games by `titleKey`, the same rule the game page uses for "Auch in deiner Bibliothek" and the backend for store facts. */
export function ownedByTitle(games: GameDto[]): Map<string, GameDto> {
  const owned = new Map<string, GameDto>();
  for (const game of games) {
    if (game.isTechnical) continue;
    const key = titleKey(game.displayTitle);
    const known = owned.get(key);
    // Prefer an installed version, so "In deiner Bibliothek" leads to the one that starts.
    if (key && (!known || (known.installState !== 'installed' && game.installState === 'installed'))) owned.set(key, game);
  }
  return owned;
}

const giveawayMatches = (item: StoreItem, giveaways: readonly Giveaway[]) => {
  const key = titleKey(item.name);
  return key.length >= 4 && giveaways.some(giveaway => ` ${titleKey(giveaway.title)} `.includes(` ${key} `));
};

/**
 * Splits Steam's featured lists into the page's sections so that no app appears twice:
 * 1. the top seller chart keeps Steam's order and every place (owned games stay, marked),
 * 2. the stage features up to five new releases and deals in turn, only games with artwork that are not owned,
 * 3. new releases, deals and coming soon take what is left; a deal that is also a current giveaway stays with the
 *    free games, so the same game is never offered twice.
 */
export function planDiscover(featured: StoreFeatured, owned: ReadonlyMap<string, GameDto>, giveaways: readonly Giveaway[] = []): DiscoverPlan {
  const seen = new Set<number>();
  const take = (item: StoreItem) => !seen.has(item.appId) && !!seen.add(item.appId);
  const topSellers = featured.topSellers.slice(0, CHART_SIZE).filter(take);

  const spotlight: Spot[] = [];
  const candidates = (category: Spot['category']) => featured[category]
    .filter(item => item.image && !seen.has(item.appId) && !owned.has(titleKey(item.name)) && !(category === 'specials' && giveawayMatches(item, giveaways)))
    .map(item => ({ item, category }));
  const releases = candidates('newReleases');
  const deals = candidates('specials');
  for (let i = 0; spotlight.length < SPOTLIGHT_SIZE && (i < releases.length || i < deals.length); i += 1) {
    for (const spot of [releases[i], deals[i]]) {
      if (spot && spotlight.length < SPOTLIGHT_SIZE && take(spot.item)) spotlight.push(spot);
    }
  }

  return {
    spotlight,
    topSellers,
    newReleases: featured.newReleases.filter(take),
    specials: featured.specials.filter(item => !giveawayMatches(item, giveaways)).filter(take),
    comingSoon: featured.comingSoon.filter(take),
  };
}

export function DiscoverPage({ api, games, preferences, actions, fullscreen, section, hidden, pickId, onPick, onOpenApp, onOpenGame, onError }: {
  api: Api;
  games: GameDto[];
  preferences: UserPreferences;
  actions: Actions;
  fullscreen: boolean;
  /** The section to bring into view once loaded (Start's "Alle anzeigen"). */
  section: StoreCategory | null;
  /** Kept mounted but hidden while a store app page is open, so its place and loaded data survive. */
  hidden?: boolean;
  /** The library game "Überrasch mich" shows; kept by the app, so a visit to its game page does not roll again. */
  pickId: string | null;
  onPick: (gameId: string | null) => void;
  onOpenApp: (appId: number) => void;
  onOpenGame: (gameId: string) => void;
  onError: (text: string) => void;
}) {
  const t = useTranslation();
  const language = useLanguage();
  // Two layouts (Joe, 2026-12-15): the monitor gets the chart and the deal grid, the TV only rails to walk sideways
  // with the controller, the top sellers as numbered tiles. Same data, same order, same marks.
  const tv = fullscreen;
  const [attempt, setAttempt] = useState(0);
  const featured = useFeatured(api, preferences.showStore, attempt);
  const free = useStoreValue(() => preferences.freeGames ? api.modules.freeGames() : Promise.resolve(null), `discover-free:${preferences.freeGames}`);
  const giveaways = useMemo(() => free?.enabled ? free.items : NO_GIVEAWAYS, [free]);
  const visible = useMemo(() => selectVisibleGames(games, preferences, fullscreen ? 'fullscreen' : 'desktop', language), [games, preferences, fullscreen, language]);
  const owned = useMemo(() => ownedByTitle(visible), [visible]);
  const plan = useMemo(() => featured ? planDiscover(featured, owned, giveaways) : null, [featured, owned, giveaways]);
  const ownedOf = (item: StoreItem) => owned.get(titleKey(item.name));
  const openSteam = (appId: number) => void api.store.open(appId).catch(error => {
    console.error(error);
    onError(t('Steam konnte nicht geöffnet werden.', 'Steam could not be opened.'));
  });
  const openGiveaway = (id: number) => void api.modules.openFreeGame(id).catch(error => {
    console.error(error);
    onError(t('Die Aktion konnte nicht im Browser geöffnet werden.', 'The offer could not be opened in the browser.'));
  });

  const sections = [
    { id: 'newReleases', title: t('Neuerscheinungen', 'New releases'), shown: !!plan?.newReleases.length },
    { id: 'topSellers', title: t('Topseller', 'Top sellers'), shown: !!plan?.topSellers.length },
    { id: 'specials', title: t('Angebote', 'Specials'), shown: !!plan?.specials.length || giveaways.length > 0 },
    { id: 'comingSoon', title: t('Demnächst', 'Coming soon'), shown: !!plan?.comingSoon.length },
  ] as const satisfies readonly { id: StoreCategory; title: string; shown: boolean }[];
  const shown = sections.filter(entry => entry.shown);
  const anchor = (id: StoreCategory) => `discover-${id}`;
  const jump = (id: StoreCategory) => document.getElementById(anchor(id))?.scrollIntoView?.({ block: 'start' });

  // Start's "Alle anzeigen" names a section: bring it into view as soon as it exists.
  const jumped = useRef<StoreCategory | null>(null);
  useLayoutEffect(() => {
    if (!section || jumped.current === section || hidden) return;
    const target = document.getElementById(anchor(section));
    if (!target) return;
    jumped.current = section;
    target.scrollIntoView?.({ block: 'start' });
  }, [section, plan, giveaways.length, hidden]);

  const sourceLine = preferences.showStore
    ? t('Charts und Angebote aus dem Steam Store', 'Charts and deals from the Steam Store')
    : t('Gratis-Aktionen verschiedener Stores', 'Giveaways from several stores');

  return (
    <div className="discover-page" data-layout={tv ? 'tv' : 'monitor'} hidden={hidden}>
      {preferences.showStore ? (
        <Spotlight api={api} spots={plan?.spotlight ?? []} state={featured === undefined ? 'loading' : featured === null ? 'failed' : 'ready'}
          sourceLine={sourceLine} fullscreen={fullscreen} hidden={hidden} onRetry={() => setAttempt(attempt + 1)} onOpen={onOpenApp} onSteam={openSteam} />
      ) : (
        <div className="page-heading discover-heading">
          <div><h1>{t('Entdecken', 'Discover')}</h1><p className="section-note">{sourceLine}</p></div>
        </div>
      )}

      {!tv && shown.length > 1 && (
        <nav className="discover-jump" aria-label={t('Abschnitte', 'Sections')}>
          {shown.map(entry => <button key={entry.id} type="button" onClick={() => jump(entry.id)}>{entry.title}</button>)}
        </nav>
      )}

      {featured === undefined && preferences.showStore && <RailSkeleton />}

      {plan && plan.newReleases.length > 0 && (
        <DiscoverSection id={anchor('newReleases')} title={t('Neuerscheinungen', 'New releases')} note={t('Neu bei Steam', 'New on Steam')}>
          <ul className="discover-rail">{plan.newReleases.map(item => <li key={item.appId}><StoreTile item={item} owned={ownedOf(item)} onOpen={onOpenApp} /></li>)}</ul>
        </DiscoverSection>
      )}

      {plan && plan.topSellers.length > 0 && (
        <DiscoverSection id={anchor('topSellers')} title={t('Topseller', 'Top sellers')} note={t('Steam-Charts, meistverkauft', 'Steam charts, best-selling')}>
          {tv ? (
            <ol className="discover-rail discover-top-rail">
              {plan.topSellers.map((item, index) => (
                <li key={item.appId}><StoreTile item={item} owned={ownedOf(item)} onOpen={onOpenApp} rank={index + 1} /></li>
              ))}
            </ol>
          ) : (
            <ol className="discover-chart">
              {plan.topSellers.map((item, index) => (
                <li key={item.appId}><ChartRow rank={index + 1} item={item} owned={ownedOf(item)} onOpen={onOpenApp} /></li>
              ))}
            </ol>
          )}
        </DiscoverSection>
      )}

      <LibraryPick games={visible} mode={preferences.suggestMode} pickedId={pickId} onPick={onPick} actions={actions} onOpenGame={onOpenGame} />

      {((plan && plan.specials.length > 0) || giveaways.length > 0) && (
        <DiscoverSection id={anchor('specials')} title={t('Angebote', 'Specials')}
          note={plan?.specials.length ? t('Rabatte im Steam Store', 'Discounts in the Steam Store') : undefined}>
          {giveaways.length > 0 && (
            <section className="discover-free free-games" aria-label={t('Gerade gratis', 'Free right now')}>
              <div className="shelf-head">
                <h3>{t('Gerade gratis', 'Free right now')}</h3>
                <span className="section-note">{t('In verschiedenen Stores · Daten von GamerPower.com', 'In several stores · Data from GamerPower.com')}</span>
              </div>
              <FreeGameList items={giveaways} onOpen={openGiveaway} />
            </section>
          )}
          {plan && plan.specials.length > 0 && (
            <ul className={tv ? 'discover-rail discover-deals' : 'discover-deals'} aria-label={t('Steam-Angebote', 'Steam deals')}>
              {plan.specials.map(item => <li key={item.appId}><StoreTile item={item} owned={ownedOf(item)} onOpen={onOpenApp} deal /></li>)}
            </ul>
          )}
        </DiscoverSection>
      )}

      {plan && plan.comingSoon.length > 0 && (
        <DiscoverSection id={anchor('comingSoon')} title={t('Demnächst', 'Coming soon')} note={t('Bald bei Steam', 'Soon on Steam')}>
          {/* Steam sends price 0 for unreleased games without a price, which is not "free". */}
          <ul className="discover-rail">{plan.comingSoon.map(item => <li key={item.appId}><StoreTile item={item.finalPrice === 0 ? { ...item, finalPrice: null } : item} owned={ownedOf(item)} onOpen={onOpenApp} /></li>)}</ul>
        </DiscoverSection>
      )}

      {preferences.showStore && <p className="discover-credit">{t('Preise und Charts: Steam Store. Gekauft wird im Steam-Client; ICHI verkauft nichts.', 'Prices and charts: Steam Store. Purchases happen in the Steam client; ICHI sells nothing.')}</p>}
    </div>
  );
}

function DiscoverSection({ id, title, note, children }: { id: string; title: string; note?: string; children: ReactNode }) {
  return (
    <section id={id} className="discover-section" aria-label={title}>
      <div className="section-head"><h2>{title}</h2>{note && <span className="section-note">{note}</span>}</div>
      {children}
    </section>
  );
}

/** The mark of a store app the user already owns: ICHI's own, not Steam's. */
function OwnedMark({ game }: { game: GameDto }) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  return (
    <span className="owned-mark" title={t(`In deiner Bibliothek (${sourceName[game.platform]})`, `In your library (${sourceName[game.platform]})`)}>
      <span className="signet" aria-hidden="true" />{t('In deiner Bibliothek', 'In your library')}
    </span>
  );
}

function StoreTile({ item, owned, onOpen, deal = false, rank }: { item: StoreItem; owned?: GameDto; onOpen: (appId: number) => void; deal?: boolean; rank?: number }) {
  const t = useTranslation();
  return (
    <button type="button" className="discover-tile" data-app-id={item.appId} data-owned={owned ? true : undefined} data-rank={rank} onClick={() => onOpen(item.appId)}>
      {rank !== undefined && <span className="tile-rank" aria-label={t(`Platz ${rank}`, `Rank ${rank}`)}>{rank}</span>}
      <span className="store-capsule">
        {item.image ? <img src={item.image} alt="" loading="lazy" decoding="async" draggable={false} /> : <span className="capsule-name" aria-hidden="true">{item.name}</span>}
        {deal && item.discountPercent > 0 && <span className="deal-flag" aria-hidden="true">−{item.discountPercent} %</span>}
      </span>
      <span className="discover-tile-meta">
        <strong>{item.name}</strong>
        <StorePrice item={item} />
        {owned && <OwnedMark game={owned} />}
      </span>
    </button>
  );
}

function ChartRow({ rank, item, owned, onOpen }: { rank: number; item: StoreItem; owned?: GameDto; onOpen: (appId: number) => void }) {
  const t = useTranslation();
  return (
    <button type="button" className="chart-row" data-app-id={item.appId} data-owned={owned ? true : undefined} onClick={() => onOpen(item.appId)}>
      <span className="chart-rank" aria-label={t(`Platz ${rank}`, `Rank ${rank}`)}>{rank}</span>
      <span className="store-capsule">{item.image && <img src={item.image} alt="" loading="lazy" decoding="async" draggable={false} />}</span>
      <span className="chart-copy">
        <strong>{item.name}</strong>
        {owned ? <OwnedMark game={owned} /> : <StorePrice item={item} />}
      </span>
    </button>
  );
}

/** Space in the final proportions while Steam answers, so nothing jumps when the rails arrive. */
function RailSkeleton() {
  return (
    <div className="discover-skeleton" aria-hidden="true">
      <span className="skeleton-head" />
      <div>{Array.from({ length: 4 }, (_, index) => <span key={index} className="store-capsule" />)}</div>
    </div>
  );
}

/**
 * The stage: one featured game at a time, chosen by Steam's lists (see `planDiscover`), its first screenshot across
 * the window. The picker switches between the featured games; nothing rotates on its own.
 */
function Spotlight({ api, spots, state, sourceLine, fullscreen, hidden, onRetry, onOpen, onSteam }: {
  api: Api;
  spots: Spot[];
  state: 'loading' | 'failed' | 'ready';
  sourceLine: string;
  fullscreen: boolean;
  hidden?: boolean;
  onRetry: () => void;
  onOpen: (appId: number) => void;
  onSteam: (appId: number) => void;
}) {
  const t = useTranslation();
  const [index, setIndex] = useState(0);
  const spot = spots[Math.min(index, spots.length - 1)] as Spot | undefined;
  const details = useStoreDetails(api, spot ? { appId: spot.item.appId } : null);
  const ready = details && details.appId === spot?.item.appId ? details : null;
  const art = ready?.screenshots[0] ?? ready?.background ?? null;
  const primary = useRef<HTMLButtonElement>(null);
  const focused = useRef(false);

  // Big Picture: the featured game's main action takes the focus once, so the controller starts on the stage.
  useEffect(() => {
    if (!fullscreen || hidden || focused.current || !spot) return;
    focused.current = true;
    if (!document.activeElement || document.activeElement === document.body) primary.current?.focus({ preventScroll: true });
  }, [fullscreen, hidden, spot]);

  const context = spot?.category === 'specials'
    ? t(`Angebot · −${spot.item.discountPercent} %`, `Deal · −${spot.item.discountPercent} %`)
    : t('Neuerscheinung', 'New release');
  const meta = [ready?.genres.slice(0, 3).join(', '), ready?.developers[0], ready?.releaseDate].filter(Boolean);

  return (
    <section className="game-stage discover-stage" aria-labelledby="discover-title" data-state={state}>
      <span className="hero-art" aria-hidden="true">
        {spot?.item.image && <img className="discover-capsule-art" src={spot.item.image} alt="" decoding="async" />}
        {art && <StageImage key={art} src={art} />}
      </span>
      <div className="discover-stage-head">
        <h1 id="discover-title">{t('Entdecken', 'Discover')}</h1>
        <p className="discover-source">{sourceLine}</p>
      </div>
      {state === 'loading' && <p className="discover-stage-note" role="status">{t('Steam Store wird geladen …', 'Loading Steam Store…')}</p>}
      {state === 'failed' && (
        <div className="discover-stage-note" role="status">
          <p>{t('Der Steam Store ist gerade nicht erreichbar. Deine Bibliothek ist davon nicht betroffen.', 'The Steam Store is not reachable right now. Your library is not affected.')}</p>
          <button type="button" className="stage-button" onClick={onRetry}><Icon name="refresh" />{t('Erneut versuchen', 'Try again')}</button>
        </div>
      )}
      {state === 'ready' && !spot && <p className="discover-stage-note">{t('Steam stellt gerade keine Spiele vor.', 'Steam features no games right now.')}</p>}
      {spot && (
        <div className="discover-feature">
          <div className="discover-copy" aria-live="polite">
            <p className="hero-context">{context}</p>
            <h2 className="stage-title">{spot.item.name}</h2>
            {meta.length > 0 && <p className="stage-meta">{meta.join(' · ')}</p>}
            {ready?.shortDescription && <p className="start-hero-quote">{ready.shortDescription}</p>}
            <div className="discover-buy">
              <StorePrice item={spot.item} />
              <span className="discover-buy-source">{t('bei Steam', 'on Steam')}</span>
            </div>
            <div className="stage-actions">
              <button ref={primary} type="button" className="primary" data-app-id={spot.item.appId} onClick={() => onOpen(spot.item.appId)}>{t('Ansehen', 'View')}</button>
              <button type="button" className="stage-button" onClick={() => onSteam(spot.item.appId)}><Icon name="external" />{t('Im Steam Store öffnen', 'Open in Steam Store')}</button>
            </div>
          </div>
          {spots.length > 1 && (
            <div className="discover-picker" role="group" aria-label={t('Vorgestellte Spiele', 'Featured games')}>
              {spots.map((entry, position) => (
                <button key={entry.item.appId} type="button" aria-pressed={entry === spot}
                  aria-label={t(`${position + 1} von ${spots.length}: ${entry.item.name}`, `${position + 1} of ${spots.length}: ${entry.item.name}`)}
                  onClick={() => setIndex(position)}>
                  <img src={entry.item.image!} alt="" loading="lazy" decoding="async" draggable={false} />
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}

/** The screenshot fades in over the capsule once it has loaded, so the stage never flashes empty. */
function StageImage({ src }: { src: string }) {
  const [loaded, setLoaded] = useState(false);
  return <img className="discover-shot" data-loaded={loaded || undefined} src={src} alt="" decoding="async" onLoad={() => setLoaded(true)} />;
}

/**
 * "Überrasch mich" on Discover: one game from the user's own library, picked by the suggestion mode from Settings,
 * shown in place. It is the page's only part that is not from a store, and it looks like the library.
 */
function LibraryPick({ games, mode, pickedId, onPick, actions, onOpenGame }: {
  games: GameDto[];
  mode: UserPreferences['suggestMode'];
  pickedId: string | null;
  onPick: (gameId: string | null) => void;
  actions: Actions;
  onOpenGame: (gameId: string) => void;
}) {
  const t = useTranslation();
  const { formatAgo, sourceName, ui } = useI18n();
  const pick = (exclude?: string) => pickRandomGame(games, Math.random, Date.now(), exclude, mode)?.gameId ?? null;
  const game = games.find(entry => entry.gameId === pickedId) ?? null;
  // First visit, or the pick disappeared (hidden, uninstalled): roll one instead of leaving an empty band.
  const missing = !game;
  useEffect(() => {
    if (missing) {
      const next = pick();
      if (next !== pickedId) onPick(next);
    }
  }, [missing, games]);
  if (!game) return null;

  const why = mode === 'backlog' ? t('Aus deinem Backlog: kaum oder nie gespielt', 'From your backlog: barely or never played')
    : mode === 'forgotten' ? t('Seit mindestens 30 Tagen nicht gespielt', 'Not played for 30 days or more')
      : mode === 'random' ? t('Reiner Zufall aus deinen installierten Spielen', 'Pure chance among your installed games')
        : t('Länger nicht gespielte Spiele kommen öfter dran', 'Games you have not played for a while come up more often');
  const action = primaryAction(game);
  const launching = game.status === 'launching';
  const label = launching ? ui.launching : action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : ui.play;
  const meta = [
    game.lastPlayedAt ? t(`zuletzt ${formatAgo(game.lastPlayedAt)}`, `last played ${formatAgo(game.lastPlayedAt)}`) : t('noch nie gespielt', 'never played'),
    game.playtimeMinutes != null && game.playtimeMinutes > 0 && formatDuration(game.playtimeMinutes),
  ].filter(Boolean).join(' · ');

  return (
    <section className="discover-pick" aria-label={t('Überrasch mich', 'Surprise me')}>
      <button type="button" className="pick-art" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)} aria-label={t(`${game.displayTitle}: Details`, `${game.displayTitle}: details`)}>
        <HeroArt heroId={game.heroId} coverId={game.coverId} />
      </button>
      <div className="pick-copy">
        <p className="pick-label"><span className="signet" aria-hidden="true" />{t('Aus deiner Bibliothek · Überrasch mich', 'From your library · Surprise me')}</p>
        <h2>{game.displayTitle}</h2>
        <p className="pick-meta"><PlatformLogo platform={game.platform} size={16} />{sourceName[game.platform]}{meta && ` · ${meta}`}</p>
        <p className="pick-why">{why}</p>
        <div className="stage-actions">
          {(action || launching) && (
            <button type="button" className="primary" disabled={launching || actions.busy.has(game.gameId)} onClick={() => actions.run(game)}>
              {action === 'launch' && <Icon name="play" />}{label}
            </button>
          )}
          <button type="button" className="stage-button" onClick={() => onPick(pick(game.gameId))}><Icon name="dice" />{t('Anderes Spiel', 'Another game')}</button>
        </div>
      </div>
    </section>
  );
}
