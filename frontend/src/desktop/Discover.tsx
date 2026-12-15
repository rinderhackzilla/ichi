// Discover ("Entdecken"), iteration 2 (2026-12-15): a personal discovery page. It starts with "Für dich": games from
// Steam's current lists that fit what the user plays, each with its reason ("Weil du … spielst"), then the taste
// itself ("Dein Geschmack", adjustable), shelves per library game, something outside the usual genres, new and
// upcoming games, the user's wishlist, offers and, last and plainly general, the Steam charts.
//
// Honest by construction (see shared/library/taste.ts): the taste comes from the library, ICHI's sessions,
// favourites, collections and the genres on the games' Steam pages; candidates are only the apps Steam currently
// features, and "similar" means shared genres or the same studio. With no taste to go by the page says so instead of
// pretending. Steam stays the data source and the place to buy; the design is ICHI's.
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { formatDuration, useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, Giveaway, StoreDetails, StoreItem, UserPreferences } from '../shared/ipc/api';
import { pickRandomGame } from '../shared/library/insights';
import { selectVisibleGames, titleKey } from '../shared/library/select';
import {
  RECENT_DAYS, buildProfile, candidateItems, planPersonal, tasteSeeds,
  type AnchorShelf, type DiscoverFeedback, type PersonalPlan, type Recommendation, type TasteProfile, type TasteSeed,
} from '../shared/library/taste';
import { useLanguage, useTranslation } from '../shared/locale';
import { CoverArt, HeroArt } from './CoverArt';
import { toggle, useDiscoverFeedback, useStoreDetailsBatch, type DetailRequest } from './discoverData';
import { Icon } from './Icons';
import { FreeGameList } from './Modules';
import { PlatformLogo } from './PlatformLogo';
import { StorePrice, useFeatured, useStoreValue, type StoreCategory } from './Store';
import { primaryAction, type useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;
type T = ReturnType<typeof useTranslation>;

const NO_GIVEAWAYS: Giveaway[] = [];
const NO_COLLECTIONS: Collection[] = [];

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

export const giveawayMatches = (item: Pick<StoreItem, 'name'>, giveaways: readonly Giveaway[]) => {
  const key = titleKey(item.name);
  return key.length >= 4 && giveaways.some(giveaway => ` ${titleKey(giveaway.title)} `.includes(` ${key} `));
};

/** What the page does with a card; one set of handlers for every card format. */
interface CardHandlers {
  feedback: DiscoverFeedback;
  onOpen: (appId: number) => void;
  onSteam: (appId: number) => void;
  onInterested: (item: StoreItem) => void;
  onDismiss: (item: StoreItem) => void;
  onWish: (item: StoreItem) => void;
}

export function DiscoverPage({ api, games, collections = NO_COLLECTIONS, preferences, actions, fullscreen, section, hidden, pickId, onPick, onOpenApp, onOpenGame, onError }: {
  api: Api;
  games: GameDto[];
  collections?: Collection[];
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
  // Two layouts (Joe, 2026-12-15): the monitor gets grids and a two-column chart, the TV rails to walk sideways.
  const tv = fullscreen;
  const store = preferences.showStore;
  const [attempt, setAttempt] = useState(0);
  const featured = useFeatured(api, store, attempt);
  const free = useStoreValue(() => preferences.freeGames ? api.modules.freeGames() : Promise.resolve(null), `discover-free:${preferences.freeGames}`);
  const giveaways = useMemo(() => free?.enabled ? free.items : NO_GIVEAWAYS, [free]);
  const visible = useMemo(() => selectVisibleGames(games, preferences, fullscreen ? 'fullscreen' : 'desktop', language), [games, preferences, fullscreen, language]);
  const owned = useMemo(() => ownedByTitle(visible), [visible]);
  const sessions = useStoreValue(() => api.playHistory(null, RECENT_DAYS), `discover-sessions:${games.length}`);
  const seeds = useMemo(() => tasteSeeds(visible, sessions ?? [], collections), [visible, sessions, collections]);
  const [feedback, setFeedback] = useDiscoverFeedback();

  // Everything Discover needs from Steam's app pages: the library games that carry the taste first, then every app
  // in Steam's lists that is not the user's own, then the wishlist and what was marked as interesting.
  const isOwned = (item: StoreItem) => owned.has(titleKey(item.name));
  const requests = useMemo((): DetailRequest[] => {
    if (!store || sessions === undefined) return [];
    const list: DetailRequest[] = seeds.map(seed => ({ key: `game:${seed.game.gameId}`, target: { gameId: seed.game.gameId } }));
    const apps = new Set<number>();
    for (const item of featured ? candidateItems(featured) : []) {
      if (!owned.has(titleKey(item.name)) && !feedback.dismissed.includes(item.appId)) apps.add(item.appId);
    }
    for (const entry of feedback.wishlist) apps.add(entry.appId);
    for (const appId of feedback.interested) apps.add(appId);
    for (const appId of apps) list.push({ key: `app:${appId}`, target: { appId } });
    return list;
  }, [store, sessions, seeds, featured, owned, feedback]);
  const batch = useStoreDetailsBatch(api, requests, language);
  const app = (appId: number) => batch.get(`app:${appId}`);
  const seedsDone = seeds.every(seed => batch.get(`game:${seed.game.gameId}`) !== undefined);
  const profile = useMemo(() => buildProfile(seeds, seed => batch.get(`game:${seed.game.gameId}`), feedback,
    feedback.interested.map(app).filter((entry): entry is StoreDetails => !!entry)),
  [seeds, feedback, batch.done, seedsDone]);
  const plan = useMemo(() => featured && seedsDone ? planPersonal(featured, app, profile, feedback, isOwned, item => giveawayMatches(item, giveaways)) : null,
    [featured, seedsDone, batch.done, profile, feedback, owned, giveaways]);
  // Show the personal page at once when everything is known, so cards do not reshuffle while Steam answers.
  const ready = plan !== null && plan.pending === 0;
  const hasTaste = profile.genres.some(genre => genre.weight > 0);

  const openSteam = (appId: number) => void api.store.open(appId).catch(error => {
    console.error(error);
    onError(t('Steam konnte nicht geöffnet werden.', 'Steam could not be opened.'));
  });
  const openGiveaway = (id: number) => void api.modules.openFreeGame(id).catch(error => {
    console.error(error);
    onError(t('Die Aktion konnte nicht im Browser geöffnet werden.', 'The offer could not be opened in the browser.'));
  });
  const handlers: CardHandlers = {
    feedback,
    onOpen: onOpenApp,
    onSteam: openSteam,
    onInterested: item => setFeedback(current => toggle(current, 'interested', item.appId, 'dismissed')),
    onDismiss: item => setFeedback(current => ({ ...toggle(current, 'dismissed', item.appId, 'interested'), wishlist: current.wishlist.filter(entry => entry.appId !== item.appId) })),
    onWish: item => setFeedback(current => current.wishlist.some(entry => entry.appId === item.appId)
      ? { ...current, wishlist: current.wishlist.filter(entry => entry.appId !== item.appId) }
      : { ...current, wishlist: [{ appId: item.appId, name: item.name, image: item.image }, ...current.wishlist], dismissed: current.dismissed.filter(id => id !== item.appId) }),
  };

  const wishlist = feedback.wishlist.map(entry => ({ entry, details: app(entry.appId) }));
  const anchor = (id: StoreCategory) => `discover-${id}`;
  const jumps = [
    { id: 'discover-for-you', title: t('Für dich', 'For you'), shown: !!plan?.top.length },
    { id: 'discover-taste', title: t('Dein Geschmack', 'Your taste'), shown: ready && seeds.length > 0 },
    { id: anchor('newReleases'), title: t('Neu und bald', 'New and upcoming'), shown: ready && !!(plan.newReleases.length || plan.comingSoon.length) },
    { id: 'discover-wishlist', title: t('Wunschliste', 'Wishlist'), shown: feedback.wishlist.length > 0 },
    { id: anchor('specials'), title: t('Angebote', 'Specials'), shown: (ready && !!plan.deals.length) || giveaways.length > 0 },
    { id: anchor('topSellers'), title: t('Steam-Charts', 'Steam charts'), shown: !!plan?.chart.length },
  ].filter(entry => entry.shown);
  const jump = (id: string) => document.getElementById(id)?.scrollIntoView?.({ block: 'start' });

  // Start's "Alle anzeigen" names a section: bring it into view as soon as it exists.
  const jumped = useRef<StoreCategory | null>(null);
  useLayoutEffect(() => {
    if (!section || jumped.current === section || hidden) return;
    const target = document.getElementById(anchor(section));
    if (!target) return;
    jumped.current = section;
    target.scrollIntoView?.({ block: 'start' });
  }, [section, ready, giveaways.length, hidden]);

  if (!store) {
    return (
      <div className="discover-page" data-layout={tv ? 'tv' : 'monitor'} hidden={hidden}>
        <div className="page-heading discover-heading">
          <div><h1>{t('Entdecken', 'Discover')}</h1><p className="section-note">{t('Gratis-Aktionen verschiedener Stores', 'Giveaways from several stores')}</p></div>
        </div>
        <p className="discover-off">{t('Persönliche Empfehlungen brauchen den Steam Store. Er ist in den Einstellungen ausgeschaltet.', 'Personal recommendations need the Steam Store. It is switched off in Settings.')}</p>
        {giveaways.length > 0 && <FreeSection items={giveaways} onOpen={openGiveaway} />}
        <LibraryPick games={visible} mode={preferences.suggestMode} pickedId={pickId} onPick={onPick} actions={actions} onOpenGame={onOpenGame} />
      </div>
    );
  }

  const state = featured === undefined ? 'loading' : featured === null ? 'failed' : 'ready';
  return (
    <div className="discover-page" data-layout={tv ? 'tv' : 'monitor'} hidden={hidden}>
      <ForYouStage state={state} ready={ready} progress={{ done: batch.done, total: batch.total }} picks={ready ? plan.top : []} hasTaste={hasTaste}
        seeds={seeds} fullscreen={fullscreen} hidden={hidden} handlers={handlers} onRetry={() => setAttempt(attempt + 1)} />

      {!tv && ready && jumps.length > 1 && (
        <nav className="discover-jump" aria-label={t('Abschnitte', 'Sections')}>
          {jumps.map(entry => <button key={entry.id} type="button" onClick={() => jump(entry.id)}>{entry.title}</button>)}
        </nav>
      )}

      {ready && seeds.length > 0 && (
        <TastePanel profile={profile} seeds={seeds} games={visible} sessions={sessions?.length ?? 0} collections={collections} feedback={feedback} tv={tv}
          onMore={genre => setFeedback(current => toggle(current, 'more', genre, 'less'))}
          onLess={genre => setFeedback(current => toggle(current, 'less', genre, 'more'))}
          onRestore={() => setFeedback(current => ({ ...current, dismissed: [] }))}
          onOpenGame={onOpenGame} />
      )}

      {ready && plan.anchors.map(shelf => <AnchorSection key={shelf.seed.game.gameId} shelf={shelf} tv={tv} handlers={handlers} onOpenGame={onOpenGame} />)}

      {ready && plan.genre.length > 0 && (
        <DiscoverSection id="discover-genres" title={t('Aus deinen Genres', 'From your genres')}
          note={t(`Passend zu ${topGenres(profile).join(', ')}`, `Matching ${topGenres(profile).join(', ')}`)}>
          <ul className={tv ? 'discover-rail' : 'discover-mosaic'}>
            {plan.genre.map((rec, index) => <li key={rec.item.appId} data-size={!tv && index < 2 ? 'large' : undefined}>
              {!tv && index < 2 ? <FeatureCard rec={rec} handlers={handlers} /> : <CompactCard rec={rec} handlers={handlers} />}
            </li>)}
          </ul>
        </DiscoverSection>
      )}

      {ready && plan.outside.length > 0 && (
        <DiscoverSection id="discover-outside" title={t('Mal was anderes', 'Something different')}
          note={t('Gut bewertet und außerhalb deiner gewohnten Genres', 'Well rated and outside your usual genres')}>
          <ul className={tv ? 'discover-rail discover-wide-rail' : 'discover-wide'}>
            {plan.outside.map(rec => <li key={rec.item.appId}><WideCard rec={rec} handlers={handlers} /></li>)}
          </ul>
        </DiscoverSection>
      )}

      <LibraryPick games={visible} mode={preferences.suggestMode} pickedId={pickId} onPick={onPick} actions={actions} onOpenGame={onOpenGame} />

      {ready && (plan.newReleases.length > 0 || plan.comingSoon.length > 0) && (
        <DiscoverSection id={anchor('newReleases')} title={t('Neu und bald', 'New and upcoming')}
          note={hasTaste ? t('Neu bei Steam, was zu dir passt zuerst', 'New on Steam, what fits you first') : t('Neu bei Steam', 'New on Steam')}>
          <div className="discover-lanes">
            {plan.newReleases.length > 0 && <Lane title={t('Gerade erschienen', 'Just released')} recs={plan.newReleases} handlers={handlers} />}
            {plan.comingSoon.length > 0 && <Lane id={anchor('comingSoon')} title={t('Erscheint bald', 'Coming soon')} recs={plan.comingSoon} handlers={handlers} upcoming />}
          </div>
        </DiscoverSection>
      )}

      {wishlist.length > 0 && (
        <DiscoverSection id="discover-wishlist" title={t('Deine Wunschliste', 'Your wishlist')}
          note={t('In ICHI gemerkt, nicht mit deinem Steam-Konto verbunden', 'Kept in ICHI, not linked to your Steam account')}>
          <ul className="discover-rail discover-wish-rail">
            {wishlist.map(({ entry, details }) => <li key={entry.appId}><WishCard entry={entry} details={details ?? null} handlers={handlers} /></li>)}
          </ul>
        </DiscoverSection>
      )}

      {((ready && plan.deals.length > 0) || giveaways.length > 0) && (
        <DiscoverSection id={anchor('specials')} title={t('Angebote', 'Specials')}
          note={ready && plan.deals.length ? hasTaste ? t('Steam-Rabatte, nach Passung sortiert', 'Steam discounts, sorted by fit') : t('Rabatte im Steam Store', 'Discounts in the Steam Store') : undefined}>
          {giveaways.length > 0 && <FreeSection items={giveaways} onOpen={openGiveaway} nested />}
          {ready && plan.deals.length > 0 && (
            <ul className={tv ? 'discover-rail discover-deals' : 'discover-deals'} aria-label={t('Steam-Angebote', 'Steam deals')}>
              {plan.deals.map(rec => <li key={rec.item.appId}><DealCard rec={rec} handlers={handlers} /></li>)}
            </ul>
          )}
        </DiscoverSection>
      )}

      {plan && plan.chart.length > 0 && <Charts chart={plan.chart} owned={owned} tv={tv} onOpen={onOpenApp} />}

      <p className="discover-credit">{t(
        'Empfehlungen: ICHI, aus deiner Bibliothek und Steams aktuellen Listen. Preise, Genres und Charts: Steam Store. Gekauft wird im Steam-Client; ICHI verkauft nichts.',
        'Recommendations: ICHI, from your library and Steam\'s current lists. Prices, genres and charts: Steam Store. Purchases happen in the Steam client; ICHI sells nothing.',
      )}</p>
    </div>
  );
}

const topGenres = (profile: TasteProfile) => profile.genres.filter(genre => genre.weight > 0).slice(0, 3).map(genre => genre.name);

function DiscoverSection({ id, title, note, children, className }: { id: string; title: string; note?: string; children: ReactNode; className?: string }) {
  return (
    <section id={id} className={className ? `discover-section ${className}` : 'discover-section'} aria-label={title}>
      <div className="section-head"><h2>{title}</h2>{note && <span className="section-note">{note}</span>}</div>
      {children}
    </section>
  );
}

// ---------- Reasons ----------

/** "Weil du Hades spielst", "Vom Studio hinter Hades", "Passt zu Action und Rollenspiel": one line, the strongest reason. */
function reasonOf(rec: Recommendation, t: T): string {
  const anchor = rec.anchor;
  if (anchor?.developer) return t(`Vom Studio hinter ${anchor.seed.game.displayTitle}`, `From the studio behind ${anchor.seed.game.displayTitle}`);
  if (anchor) return t(`Weil du ${anchor.seed.game.displayTitle} spielst`, `Because you play ${anchor.seed.game.displayTitle}`);
  if (rec.shared.length) return t(`Passt zu ${joinWords(rec.shared.slice(0, 2), 'und')}`, `Fits ${joinWords(rec.shared.slice(0, 2), 'and')}`);
  return '';
}

/** What the reason rests on, as facts: shared genres, the studio, how long the user played the anchor. */
function evidenceOf(rec: Recommendation, t: T): string {
  const parts: string[] = [];
  if (rec.anchor?.developer) parts.push(rec.anchor.developer);
  const genres = rec.anchor?.genres.length ? rec.anchor.genres : rec.shared;
  if (genres.length) parts.push(t(`Gemeinsam: ${genres.slice(0, 3).join(', ')}`, `In common: ${genres.slice(0, 3).join(', ')}`));
  if (rec.anchor) parts.push(`${rec.anchor.seed.game.displayTitle}: ${seedFact(rec.anchor.seed, t)}`);
  return parts.filter(Boolean).join(' · ');
}

function seedFact(seed: TasteSeed, t: T): string {
  const parts: string[] = [];
  if (seed.game.playtimeMinutes && seed.game.playtimeMinutes >= 60) parts.push(t(`${formatDuration(seed.game.playtimeMinutes)} gespielt`, `${formatDuration(seed.game.playtimeMinutes)} played`));
  if (seed.game.favorite) parts.push(t('Favorit', 'Favourite'));
  if (seed.sessions > 0) parts.push(t(`${seed.sessions} ${seed.sessions === 1 ? 'Session' : 'Sessions'} in 4 Wochen`, `${seed.sessions} ${seed.sessions === 1 ? 'session' : 'sessions'} in 4 weeks`));
  return parts.join(' · ');
}

const joinWords = (words: string[], and: string) => words.length < 2 ? words.join('') : `${words.slice(0, -1).join(', ')} ${and} ${words.at(-1)}`;

/** Steam's own judgement, as facts: Metacritic and the number of recommendations. */
function Rating({ details }: { details: StoreDetails }) {
  const t = useTranslation();
  const language = useLanguage();
  if (details.metacritic == null && details.recommendations == null) return null;
  const count = details.recommendations != null ? new Intl.NumberFormat(language, { notation: 'compact', maximumFractionDigits: 1 }).format(details.recommendations) : null;
  return (
    <span className="rec-rating">
      {details.metacritic != null && <span className="metascore" data-tier={details.metacritic >= 75 ? 'high' : details.metacritic >= 50 ? 'mid' : 'low'} title="Metacritic">{details.metacritic}</span>}
      {count && <span>{t(`${count} Empfehlungen`, `${count} recommendations`)}</span>}
    </span>
  );
}

/** Genres with the shared ones lit: the reason, visible at a glance. */
function GenreChips({ details, shared, limit = 4 }: { details: StoreDetails; shared: string[]; limit?: number }) {
  const genres = [...shared, ...details.genres.filter(genre => !shared.includes(genre))].slice(0, limit);
  if (!genres.length) return null;
  return <span className="rec-genres">{genres.map(genre => <span key={genre} className="genre-chip" data-match={shared.includes(genre) || undefined}>{genre}</span>)}</span>;
}

/** The four answers to a recommendation. Icons only on compact cards; their names stay for screen readers. */
function RecActions({ item, handlers, compact = false }: { item: StoreItem; handlers: CardHandlers; compact?: boolean }) {
  const t = useTranslation();
  const { feedback } = handlers;
  const interested = feedback.interested.includes(item.appId);
  const wished = feedback.wishlist.some(entry => entry.appId === item.appId);
  const label = (text: string) => compact ? { 'aria-label': `${text}: ${item.name}`, title: text } : {};
  return (
    <span className="rec-actions" data-compact={compact || undefined}>
      <button type="button" className="rec-action" aria-pressed={interested} {...label(t('Interessiert mich', 'Interested'))} onClick={() => handlers.onInterested(item)}>
        <Icon name="thumb" />{!compact && t('Interessiert mich', 'Interested')}
      </button>
      <button type="button" className="rec-action" aria-pressed={wished} {...label(t('Wunschliste', 'Wishlist'))} onClick={() => handlers.onWish(item)}>
        <Icon name="heart" />{!compact && t('Wunschliste', 'Wishlist')}
      </button>
      <button type="button" className="rec-action" {...label(t('Nicht interessiert', 'Not interested'))} onClick={() => handlers.onDismiss(item)}>
        <Icon name="close" />{!compact && t('Nicht interessiert', 'Not interested')}
      </button>
      <button type="button" className="rec-action" {...label(t('Im Steam Store', 'In the Steam Store'))} onClick={() => handlers.onSteam(item.appId)}>
        <Icon name="external" />{!compact && t('Im Steam Store', 'In the Steam Store')}
      </button>
    </span>
  );
}

const artOf = (details: StoreDetails, index = 0) => details.screenshots[index] ?? details.background ?? null;
const Img = ({ src }: { src: string }) => <img src={src} alt="" loading="lazy" decoding="async" draggable={false} />;

/** Capsule art; a capsule without artwork shows the name, drawn large (hidden from screen readers). */
const Capsule = ({ item, children }: { item: Pick<StoreItem, 'name' | 'image'>; children?: ReactNode }) => (
  <span className="store-capsule">{item.image ? <Img src={item.image} /> : <span className="capsule-name" aria-hidden="true">{item.name}</span>}{children}</span>
);

/** Wide artwork card: screenshot across the card, name and reason on it. Used for the strongest matches. */
function FeatureCard({ rec, handlers }: { rec: Recommendation; handlers: CardHandlers }) {
  const t = useTranslation();
  const art = artOf(rec.details) ?? rec.item.image;
  const reason = reasonOf(rec, t);
  return (
    <article className="rec-card rec-feature" data-app-id={rec.item.appId} aria-label={rec.item.name}>
      <OpenButton item={rec.item} handlers={handlers}><span className="rec-art">{art && <Img src={art} />}</span></OpenButton>
      <div className="rec-body">
        {reason && <p className="rec-reason"><Icon name="sparkle" />{reason}</p>}
        <h3>{rec.item.name}</h3>
        <p className="rec-evidence">{evidenceOf(rec, t)}</p>
        <div className="rec-facts"><GenreChips details={rec.details} shared={rec.shared} /><Rating details={rec.details} /></div>
        <div className="rec-foot"><StorePrice item={rec.item} /><RecActions item={rec.item} handlers={handlers} compact /></div>
      </div>
    </article>
  );
}

function OpenButton({ item, handlers, children }: { item: Pick<StoreItem, 'appId' | 'name'>; handlers: CardHandlers; children: ReactNode }) {
  const t = useTranslation();
  return (
    <button type="button" className="rec-open" onClick={() => handlers.onOpen(item.appId)} aria-label={t(`${item.name}: Details`, `${item.name}: details`)}>
      {children}
    </button>
  );
}

/** Capsule card: the everyday format, with the reason in one line. */
function CompactCard({ rec, handlers, upcoming = false }: { rec: Recommendation; handlers: CardHandlers; upcoming?: boolean }) {
  const t = useTranslation();
  const reason = reasonOf(rec, t);
  return (
    <article className="rec-card rec-compact" data-app-id={rec.item.appId} aria-label={rec.item.name}>
      <OpenButton item={rec.item} handlers={handlers}><Capsule item={rec.item} /></OpenButton>
      <div className="rec-body">
        <h3>{rec.item.name}</h3>
        {reason ? <p className="rec-reason"><Icon name="sparkle" />{reason}</p> : <p className="rec-evidence">{rec.details.genres.slice(0, 3).join(', ')}</p>}
        <div className="rec-foot">
          {upcoming ? <span className="rec-date">{rec.details.releaseDate ?? t('Termin offen', 'Date to be announced')}</span> : <StorePrice item={rec.item} />}
          <RecActions item={rec.item} handlers={handlers} compact />
        </div>
      </div>
    </article>
  );
}

/** "Mal was anderes": screenshot beside the copy, with the genres that are new to the user named. */
function WideCard({ rec, handlers }: { rec: Recommendation; handlers: CardHandlers }) {
  const t = useTranslation();
  const art = artOf(rec.details) ?? rec.item.image;
  return (
    <article className="rec-card rec-wide" data-app-id={rec.item.appId} aria-label={rec.item.name}>
      <OpenButton item={rec.item} handlers={handlers}><span className="rec-art">{art && <Img src={art} />}</span></OpenButton>
      <div className="rec-body">
        <p className="rec-reason rec-reason-fresh">{t(`Neu für dich: ${joinWords(rec.fresh.slice(0, 2), 'und')}`, `New to you: ${joinWords(rec.fresh.slice(0, 2), 'and')}`)}</p>
        <h3>{rec.item.name}</h3>
        {rec.details.shortDescription && <p className="rec-blurb">{rec.details.shortDescription}</p>}
        <div className="rec-facts"><Rating details={rec.details} /></div>
        <div className="rec-foot"><StorePrice item={rec.item} /><RecActions item={rec.item} handlers={handlers} compact /></div>
      </div>
    </article>
  );
}

/** Offers: the price cut is the headline, the fit a small mark. */
function DealCard({ rec, handlers }: { rec: Recommendation; handlers: CardHandlers }) {
  const t = useTranslation();
  const fits = rec.shared.length > 0 && rec.score > 0.12;
  return (
    <article className="rec-card rec-deal" data-app-id={rec.item.appId} aria-label={rec.item.name}>
      <OpenButton item={rec.item} handlers={handlers}>
        <Capsule item={rec.item}>{rec.item.discountPercent > 0 && <span className="deal-flag" aria-hidden="true">−{rec.item.discountPercent} %</span>}</Capsule>
      </OpenButton>
      <div className="rec-body">
        <h3>{rec.item.name}</h3>
        {fits && <p className="rec-fit"><Icon name="sparkle" />{reasonOf(rec, t)}</p>}
        <div className="rec-foot"><StorePrice item={rec.item} /><RecActions item={rec.item} handlers={handlers} compact /></div>
      </div>
    </article>
  );
}

/** A wishlist entry with today's price from Steam's app page (the list itself keeps only name and capsule). */
function WishCard({ entry, details, handlers }: { entry: { appId: number; name: string; image: string | null }; details: StoreDetails | null; handlers: CardHandlers }) {
  const t = useTranslation();
  const item: StoreItem = { appId: entry.appId, name: entry.name, image: entry.image, discountPercent: details?.discountPercent ?? 0, originalPrice: null, finalPrice: null, currency: null };
  const price = details === null ? t('Preis gerade nicht abrufbar', 'Price not available right now')
    : details.comingSoon ? details.releaseDate ?? t('Erscheint bald', 'Coming soon')
      : details.isFree ? t('Kostenlos', 'Free')
        : [details.discountPercent > 0 && t(`Gerade −${details.discountPercent} %`, `Now −${details.discountPercent} %`), details.price].filter(Boolean).join(' · ');
  return (
    <article className="rec-card rec-compact rec-wish" data-app-id={entry.appId} aria-label={entry.name}>
      <OpenButton item={item} handlers={handlers}>
        <Capsule item={item}>{(details?.discountPercent ?? 0) > 0 && <span className="deal-flag" aria-hidden="true">−{details!.discountPercent} %</span>}</Capsule>
      </OpenButton>
      <div className="rec-body">
        <h3>{entry.name}</h3>
        <p className="rec-evidence">{price}</p>
        <div className="rec-foot"><span /><RecActions item={item} handlers={handlers} compact /></div>
      </div>
    </article>
  );
}

function Lane({ id, title, recs, handlers, upcoming = false }: { id?: string; title: string; recs: Recommendation[]; handlers: CardHandlers; upcoming?: boolean }) {
  return (
    <section id={id} className="discover-lane" aria-label={title}>
      <h3 className="lane-title">{title}</h3>
      <ul className="discover-rail">{recs.map(rec => <li key={rec.item.appId}><CompactCard rec={rec} handlers={handlers} upcoming={upcoming} /></li>)}</ul>
    </section>
  );
}

function FreeSection({ items, onOpen, nested = false }: { items: Giveaway[]; onOpen: (id: number) => void; nested?: boolean }) {
  const t = useTranslation();
  return (
    <section className="discover-free free-games" aria-label={t('Gerade gratis', 'Free right now')} data-nested={nested || undefined}>
      <div className="shelf-head">
        <h3>{t('Gerade gratis', 'Free right now')}</h3>
        <span className="section-note">{t('In verschiedenen Stores · Daten von GamerPower.com', 'In several stores · Data from GamerPower.com')}</span>
      </div>
      <FreeGameList items={items} onOpen={onOpen} />
    </section>
  );
}

// ---------- Für dich ----------

/**
 * The stage: the strongest recommendations, one large with its first screenshot across the window, the others in a
 * column beside it. Each says why it is there. Nothing rotates on its own.
 */
function ForYouStage({ state, ready, progress, picks, hasTaste, seeds, fullscreen, hidden, handlers, onRetry }: {
  state: 'loading' | 'failed' | 'ready';
  ready: boolean;
  progress: { done: number; total: number };
  picks: Recommendation[];
  hasTaste: boolean;
  seeds: TasteSeed[];
  fullscreen: boolean;
  hidden?: boolean;
  handlers: CardHandlers;
  onRetry: () => void;
}) {
  const t = useTranslation();
  const [index, setIndex] = useState(0);
  const pick = picks[Math.min(index, picks.length - 1)] as Recommendation | undefined;
  const art = pick ? artOf(pick.details) : null;
  const primary = useRef<HTMLButtonElement>(null);
  const focused = useRef(false);

  // Big Picture: the first recommendation's main action takes the focus once, so the controller starts on the stage.
  useEffect(() => {
    if (!fullscreen || hidden || focused.current || !pick) return;
    focused.current = true;
    if (!document.activeElement || document.activeElement === document.body) primary.current?.focus({ preventScroll: true });
  }, [fullscreen, hidden, pick]);

  let status: ReactNode = null;
  if (state === 'loading' || (state === 'ready' && !ready)) {
    status = (
      <div className="discover-stage-note" role="status">
        <p>{state === 'loading' ? t('Steam Store wird geladen …', 'Loading Steam Store…')
          : t(`Ich gleiche Steams aktuelle Spiele mit deiner Bibliothek ab … ${progress.done} von ${progress.total}`, `Matching Steam's current games with your library… ${progress.done} of ${progress.total}`)}</p>
        {state === 'ready' && progress.total > 0 && <span className="discover-progress" aria-hidden="true"><span style={{ width: `${Math.round(progress.done / progress.total * 100)}%` }} /></span>}
      </div>
    );
  } else if (state === 'failed') {
    status = (
      <div className="discover-stage-note" role="status">
        <p>{t('Der Steam Store ist gerade nicht erreichbar. Deine Bibliothek ist davon nicht betroffen.', 'The Steam Store is not reachable right now. Your library is not affected.')}</p>
        <button type="button" className="stage-button" onClick={onRetry}><Icon name="refresh" />{t('Erneut versuchen', 'Try again')}</button>
      </div>
    );
  } else if (!pick) {
    const text = hasTaste
      ? t('Unter Steams aktuellen Spielen ist keins, das deinen Lieblingsspielen ähnelt. Unten findest du, was neu ist und was es gerade günstiger gibt.', 'None of Steam\'s current games resembles your favourites. Below is what is new and what is on sale.')
      : seeds.length
        ? t('Für deine meistgespielten Spiele hat Steam keine Store-Seite mit Genres. Unten findest du, was neu ist und was es gerade günstiger gibt.', 'Steam has no store page with genres for your most played games. Below is what is new and what is on sale.')
        : t('Spiel ein paar Spiele über ICHI oder markiere Favoriten in deiner Bibliothek. Dann stellt Entdecken hier Spiele für dich zusammen, mit Begründung.', 'Play a few games through ICHI or mark favourites in your library. Then Discover puts games together for you here, with reasons.');
    status = (
      <div className="discover-stage-note discover-cold">
        <p className="hero-context">{t('Für dich', 'For you')}</p>
        <h2 className="stage-title">{hasTaste ? t('Heute passt nichts Neues', 'Nothing new fits today') : t('Noch kein Geschmacksprofil', 'No taste profile yet')}</h2>
        <p>{text}</p>
      </div>
    );
  }

  return (
    <section id="discover-for-you" className="game-stage discover-stage" aria-labelledby="discover-title" data-state={state}>
      <span className="hero-art" aria-hidden="true">
        {pick?.item.image && <img className="discover-capsule-art" src={pick.item.image} alt="" decoding="async" />}
        {art && <StageImage key={art} src={art} />}
      </span>
      <div className="discover-stage-head">
        <h1 id="discover-title">{t('Entdecken', 'Discover')}</h1>
        <p className="discover-source">{t('Für dich zusammengestellt aus deiner Bibliothek und dem Steam Store', 'Put together for you from your library and the Steam Store')}</p>
      </div>
      {status}
      {pick && (
        <div className="discover-feature">
          <div className="discover-copy" aria-live="polite">
            <p className="hero-context foryou-kicker"><Icon name="sparkle" />{t('Für dich', 'For you')} · {reasonOf(pick, t)}</p>
            <h2 className="stage-title">{pick.item.name}</h2>
            <p className="stage-meta">{evidenceOf(pick, t)}</p>
            <div className="rec-facts"><GenreChips details={pick.details} shared={pick.shared} limit={5} /><Rating details={pick.details} /></div>
            {pick.details.shortDescription && <p className="start-hero-quote">{pick.details.shortDescription}</p>}
            <div className="discover-buy">
              <StorePrice item={pick.item} />
              <span className="discover-buy-source">{t('bei Steam', 'on Steam')}</span>
            </div>
            <div className="stage-actions">
              <button ref={primary} type="button" className="primary" data-app-id={pick.item.appId} onClick={() => handlers.onOpen(pick.item.appId)}>{t('Ansehen', 'View')}</button>
              <RecActions item={pick.item} handlers={handlers} />
            </div>
          </div>
          {picks.length > 1 && (
            <div className="foryou-picker" role="group" aria-label={t('Deine Empfehlungen', 'Your recommendations')}>
              {picks.map((entry, position) => (
                <button key={entry.item.appId} type="button" aria-pressed={entry === pick}
                  aria-label={t(`${position + 1} von ${picks.length}: ${entry.item.name}`, `${position + 1} of ${picks.length}: ${entry.item.name}`)}
                  onClick={() => setIndex(position)}>
                  <Capsule item={entry.item} />
                  <span className="foryou-pick-copy" aria-hidden="true"><strong>{entry.item.name}</strong><span>{reasonOf(entry, t)}</span></span>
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

// ---------- Dein Geschmack ----------

/**
 * The taste, made visible and adjustable: the genres weighted by playtime, favourites and recent sessions, the games
 * they come from, and what the profile does not know.
 */
function TastePanel({ profile, seeds, games, sessions, collections, feedback, tv, onMore, onLess, onRestore, onOpenGame }: {
  profile: TasteProfile;
  seeds: TasteSeed[];
  games: GameDto[];
  sessions: number;
  collections: Collection[];
  feedback: DiscoverFeedback;
  tv: boolean;
  onMore: (genre: string) => void;
  onLess: (genre: string) => void;
  onRestore: () => void;
  onOpenGame: (gameId: string) => void;
}) {
  const t = useTranslation();
  const genres = [...profile.genres.filter(genre => genre.weight > 0).slice(0, tv ? 5 : 6), ...profile.genres.filter(genre => genre.adjusted === 'less')];
  const top = genres[0]?.share || 1;
  const real = games.filter(game => !game.isTechnical);
  const minutes = real.reduce((sum, game) => sum + (game.playtimeMinutes ?? 0), 0);
  const favorites = real.filter(game => game.favorite).length;
  const facts = [
    { label: t('Gespielt', 'Played'), value: minutes ? formatDuration(minutes) : '–' },
    { label: t('Sessions, 4 Wochen', 'Sessions, 4 weeks'), value: String(sessions) },
    { label: t('Favoriten', 'Favourites'), value: String(favorites) },
    { label: t('Sammlungen', 'Collections'), value: collections.length ? collections.slice(0, 3).map(collection => collection.name).join(', ') + (collections.length > 3 ? ` +${collections.length - 3}` : '') : '–' },
  ];
  const unknown = profile.unknown.slice(0, 3).map(seed => seed.game.displayTitle).join(', ') + (profile.unknown.length > 3 ? ' …' : '');
  const dismissed = feedback.dismissed.length;

  return (
    <section id="discover-taste" className="taste-panel" aria-labelledby="taste-title">
      <div className="taste-head">
        <p className="pick-label"><span className="signet" aria-hidden="true" />{t('Aus deiner Bibliothek', 'From your library')}</p>
        <h2 id="taste-title">{t('Dein Geschmack', 'Your taste')}</h2>
        <p className="section-note">{t(
          `Aus ${seeds.length} ${seeds.length === 1 ? 'Spiel' : 'Spielen'}, gewichtet nach Spielzeit, Favoriten, Sessions der letzten 4 Wochen und Sammlungen. Genres von ihren Steam-Store-Seiten.`,
          `From ${seeds.length} ${seeds.length === 1 ? 'game' : 'games'}, weighted by playtime, favourites, sessions of the last 4 weeks and collections. Genres from their Steam Store pages.`,
        )}</p>
      </div>

      {genres.length > 0 ? (
        <ol className="taste-genres" aria-label={t('Deine Genres', 'Your genres')}>
          {genres.map(genre => (
            <li key={genre.name} data-adjusted={genre.adjusted}>
              <span className="taste-genre-name">{genre.name}</span>
              <span className="taste-bar" aria-hidden="true"><span style={{ width: `${genre.weight > 0 ? Math.max(4, Math.round(genre.share / top * 100)) : 0}%` }} /></span>
              <span className="taste-share">{genre.weight > 0 ? `${Math.round(genre.share * 100)} %` : t('weniger', 'less')}</span>
              {!tv && <span className="taste-genre-games">{genre.games.slice(0, 2).join(', ')}</span>}
              <span className="taste-adjust" role="group" aria-label={t(`${genre.name} anpassen`, `Adjust ${genre.name}`)}>
                <button type="button" aria-pressed={genre.adjusted === 'more'} onClick={() => onMore(genre.name)}>{t('Mehr davon', 'More')}</button>
                <button type="button" aria-pressed={genre.adjusted === 'less'} onClick={() => onLess(genre.name)}>{t('Weniger', 'Less')}</button>
              </span>
            </li>
          ))}
        </ol>
      ) : (
        <p className="taste-empty">{t('Für diese Spiele hat Steam keine Genres. Ohne Genres kann ICHI noch keine Empfehlungen begründen.', 'Steam has no genres for these games. Without genres ICHI cannot give reasons for recommendations yet.')}</p>
      )}

      <div className="taste-side">
        <ul className="taste-seeds" aria-label={t('Grundlage', 'Based on')}>
          {seeds.slice(0, tv ? 4 : 6).map(seed => (
            <li key={seed.game.gameId}>
              <button type="button" className="taste-seed" data-game-id={seed.game.gameId} onClick={() => onOpenGame(seed.game.gameId)}
                aria-label={`${seed.game.displayTitle}: ${seedFact(seed, t) || t('in deiner Bibliothek', 'in your library')}`}>
                <span className="taste-cover"><CoverArt coverId={seed.game.coverId} title={seed.game.displayTitle} /></span>
                <span className="taste-seed-copy" aria-hidden="true"><strong>{seed.game.displayTitle}</strong><span>{seedFact(seed, t)}</span></span>
              </button>
            </li>
          ))}
        </ul>
        <dl className="taste-facts">
          {facts.map(fact => <div key={fact.label}><dt>{fact.label}</dt><dd>{fact.value}</dd></div>)}
        </dl>
      </div>

      {(profile.unknown.length > 0 || dismissed > 0) && (
        <p className="taste-note">
          {profile.unknown.length > 0 && t(`Ohne Steam-Seite, daher ohne Genres: ${unknown}.`, `No Steam page, so no genres: ${unknown}.`)}
          {dismissed > 0 && (
            <>
              {' '}{t(`${dismissed} ${dismissed === 1 ? 'Spiel' : 'Spiele'} als nicht interessant ausgeblendet.`, `${dismissed} ${dismissed === 1 ? 'game' : 'games'} hidden as not interesting.`)}
              {' '}<button type="button" className="shelf-link" onClick={onRestore}>{t('Wieder zeigen', 'Show again')}</button>
            </>
          )}
        </p>
      )}
    </section>
  );
}

// ---------- Weil du … spielst ----------

function AnchorSection({ shelf, tv, handlers, onOpenGame }: { shelf: AnchorShelf; tv: boolean; handlers: CardHandlers; onOpenGame: (gameId: string) => void }) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  const game = shelf.seed.game;
  const fact = seedFact(shelf.seed, t);
  const [first, ...rest] = shelf.items;
  return (
    <DiscoverSection id={`discover-because-${game.gameId}`} title={t(`Weil du ${game.displayTitle} spielst`, `Because you play ${game.displayTitle}`)} className="discover-anchor"
      note={t('Gemeinsame Genres oder dasselbe Studio, aus Steams aktuellen Spielen', 'Shared genres or the same studio, from Steam\'s current games')}>
      <div className={tv ? 'anchor-row anchor-row-tv' : 'anchor-row'}>
        <button type="button" className="anchor-game" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)} aria-label={t(`${game.displayTitle}: Spielseite`, `${game.displayTitle}: game page`)}>
          <HeroArt heroId={game.heroId} coverId={game.coverId} />
          <span className="anchor-copy" aria-hidden="true">
            <span className="pick-label"><span className="signet" />{t('Aus deiner Bibliothek', 'From your library')}</span>
            <strong>{game.displayTitle}</strong>
            <span className="anchor-meta"><PlatformLogo platform={game.platform} size={14} />{sourceName[game.platform]}{fact && ` · ${fact}`}</span>
          </span>
        </button>
        {first && (tv ? <CompactCard rec={first} handlers={handlers} /> : <FeatureCard rec={first} handlers={handlers} />)}
        {rest.length > 0 && <div className="anchor-more">{rest.map(rec => <CompactCard key={rec.item.appId} rec={rec} handlers={handlers} />)}</div>}
      </div>
    </DiscoverSection>
  );
}

// ---------- Steam-Charts ----------

/** Steam's chart, plainly general: every place, marked where it is the user's own or already recommended above. */
function Charts({ chart, owned, tv, onOpen }: { chart: PersonalPlan['chart']; owned: Map<string, GameDto>; tv: boolean; onOpen: (appId: number) => void }) {
  const t = useTranslation();
  return (
    <DiscoverSection id="discover-topSellers" title={t('Steam-Charts', 'Steam charts')} className="discover-charts"
      note={t('Allgemein: meistverkauft bei Steam, nicht persönlich', 'General: best-selling on Steam, not personal')}>
      <ol className={tv ? 'discover-chart discover-chart-tv' : 'discover-chart'}>
        {chart.map(({ item, rank, forYou }) => {
          const mine = owned.get(titleKey(item.name));
          return (
            <li key={item.appId}>
              <button type="button" className="chart-row" data-app-id={item.appId} data-owned={mine ? true : undefined} onClick={() => onOpen(item.appId)}>
                <span className="chart-rank" aria-label={t(`Platz ${rank}`, `Rank ${rank}`)}>{rank}</span>
                <span className="store-capsule">{item.image && <Img src={item.image} />}</span>
                <span className="chart-copy">
                  <strong>{item.name}</strong>
                  {mine ? <OwnedMark game={mine} /> : forYou ? <span className="foryou-mark"><Icon name="sparkle" />{t('Oben für dich empfohlen', 'Recommended for you above')}</span> : <StorePrice item={item} />}
                </span>
              </button>
            </li>
          );
        })}
      </ol>
    </DiscoverSection>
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

// ---------- Überrasch mich ----------

/**
 * "Überrasch mich" on Discover: one game from the user's own library, picked by the suggestion mode from Settings,
 * shown in place. It looks like the library, never like a store item.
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

  const why = mode === 'backlog' ? t('aus deinem Backlog, kaum oder nie gespielt', 'from your backlog, barely or never played')
    : mode === 'forgotten' ? t('seit mindestens 30 Tagen nicht gespielt', 'not played for 30 days or more')
      : mode === 'random' ? t('reiner Zufall aus deinen installierten Spielen', 'pure chance among your installed games')
        : t('länger nicht gespielte Spiele kommen öfter dran', 'games you have not played for a while come up more often');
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
        <p className="pick-why">{t(`Schon in deiner Bibliothek: ${why}.`, `Already in your library: ${why}.`)}</p>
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
