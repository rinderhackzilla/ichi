// Discover ("Entdecken"), round 3 (2026-12-16, after Joe's renders): compact and calm. Every list is one scrolling
// row (drag or arrows), every card has the same size and its buttons in the same place, texts are one line each,
// and the page fills in while Steam answers instead of waiting for all of it.
//
// Honest by construction (see shared/library/taste.ts): the taste comes from the library, ICHI's sessions,
// favourites, collections and the genres on the games' Steam pages; candidates are only the apps Steam currently
// features, and "similar" means shared genres or the same studio. Steam's own "Empfohlen für dich" needs a signed-in
// Steam Store session, which ICHI does not have, so the page does not claim to show it. The wishlist joins the
// Steam wishlist (read with the Steam connection, when public) and what was marked in ICHI.
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { formatDuration, useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, Giveaway, SteamWishEntry, StoreDetails, StoreItem, UserPreferences } from '../shared/ipc/api';
import { pickRandomGame } from '../shared/library/insights';
import { selectVisibleGames, titleKey } from '../shared/library/select';
import {
  RECENT_DAYS, buildProfile, candidateItems, planPersonal, tasteSeeds,
  type AnchorShelf, type DiscoverFeedback, type GenreWeight, type PersonalPlan, type Recommendation, type TasteProfile, type TasteSeed,
} from '../shared/library/taste';
import { useLanguage, useTranslation } from '../shared/locale';
import { CoverArt, HeroArt } from './CoverArt';
import { toggle, useDiscoverFeedback, useStoreDetailsBatch, type DetailRequest } from './discoverData';
import { Icon } from './Icons';
import { FreeGameList } from './Modules';
import { PlatformLogo } from './PlatformLogo';
import { formatMoney } from './Market';
import { Rail } from './Rail';
import { StorePrice, useFeatured, useStoreValue, type StoreCategory } from './Store';
import { primaryAction, type useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;
type T = ReturnType<typeof useTranslation>;

const NO_GIVEAWAYS: Giveaway[] = [];
const NO_COLLECTIONS: Collection[] = [];
/** Steam wishlist entries whose page Discover loads for name and price (in Steam's order). */
const STEAM_WISH_LIMIT = 30;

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

/** What the page does with a card; one set of handlers for every card. */
interface CardHandlers {
  feedback: DiscoverFeedback;
  steamWished: Set<number>;
  onOpen: (appId: number) => void;
  onSteam: (appId: number) => void;
  onInterested: (item: StoreItem) => void;
  onDismiss: (item: StoreItem) => void;
  onWish: (item: StoreItem) => void;
}

/** The Steam wishlist as Discover knows it: not asked yet, not connected, unreadable (private), or the entries. */
export type SteamWish = { state: 'loading' } | { state: 'off' } | { state: 'failed'; private: boolean } | { state: 'ready'; entries: SteamWishEntry[] };

export function useSteamWishlist(api: Api, enabled: boolean): SteamWish {
  const [wish, setWish] = useState<SteamWish>({ state: 'loading' });
  useEffect(() => {
    if (!enabled) { setWish({ state: 'off' }); return; }
    let live = true;
    api.store.wishlist().then(
      entries => live && setWish(entries === null ? { state: 'off' } : { state: 'ready', entries }),
      (error: unknown) => {
        console.error(error);
        if (live) setWish({ state: 'failed', private: (error as { code?: string } | null)?.code === 'ACCOUNT_PROFILE_PRIVATE' });
      },
    );
    return () => { live = false; };
  }, [api, enabled]);
  return wish;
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
  const steamWish = useSteamWishlist(api, store);
  const steamEntries = useMemo(() => steamWish.state === 'ready' ? steamWish.entries.slice(0, STEAM_WISH_LIMIT) : [], [steamWish]);
  const steamWished = useMemo(() => new Set(steamEntries.map(entry => entry.appId)), [steamEntries]);

  // What Discover needs from Steam's app pages, most useful first: the library games that carry the taste, the
  // wishlists, then every app in Steam's lists that is not the user's own.
  const isOwned = (item: StoreItem) => owned.has(titleKey(item.name));
  const requests = useMemo((): DetailRequest[] => {
    if (!store || sessions === undefined) return [];
    const list: DetailRequest[] = seeds.map(seed => ({ key: `game:${seed.game.gameId}`, target: { gameId: seed.game.gameId } }));
    const apps = new Set<number>();
    for (const entry of feedback.wishlist) apps.add(entry.appId);
    for (const entry of steamEntries) apps.add(entry.appId);
    for (const appId of feedback.interested) apps.add(appId);
    for (const item of featured ? candidateItems(featured) : []) {
      if (!owned.has(titleKey(item.name)) && !feedback.dismissed.includes(item.appId)) apps.add(item.appId);
    }
    for (const appId of apps) list.push({ key: `app:${appId}`, target: { appId } });
    return list;
  }, [store, sessions, seeds, featured, owned, feedback, steamEntries]);
  const batch = useStoreDetailsBatch(api, requests, language);
  const app = (appId: number) => batch.get(`app:${appId}`);
  const seedsDone = seeds.every(seed => batch.get(`game:${seed.game.gameId}`) !== undefined);
  const loading = batch.done < batch.total;
  // The page fills in while Steam answers; it re-plans in steps of ten pages, so cards do not shuffle on every answer.
  const step = loading ? Math.floor(batch.done / 10) : -1;
  const profile = useMemo(() => buildProfile(seeds, seed => batch.get(`game:${seed.game.gameId}`), feedback,
    feedback.interested.map(app).filter((entry): entry is StoreDetails => !!entry)),
  [seeds, feedback, seedsDone, step]);
  // Planned with both wishlists, so a wished game is not recommended again.
  const planFeedback = useMemo(() => steamEntries.length
    ? { ...feedback, wishlist: [...feedback.wishlist, ...steamEntries.map(entry => ({ appId: entry.appId, name: '', image: null }))] } : feedback,
  [feedback, steamEntries]);
  const plan = useMemo(() => featured && seedsDone ? planPersonal(featured, app, profile, planFeedback, isOwned, item => giveawayMatches(item, giveaways)) : null,
    [featured, seedsDone, step, profile, planFeedback, owned, giveaways]);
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
    steamWished,
    onOpen: onOpenApp,
    onSteam: openSteam,
    onInterested: item => setFeedback(current => toggle(current, 'interested', item.appId, 'dismissed')),
    onDismiss: item => setFeedback(current => ({ ...toggle(current, 'dismissed', item.appId, 'interested'), wishlist: current.wishlist.filter(entry => entry.appId !== item.appId) })),
    onWish: item => setFeedback(current => current.wishlist.some(entry => entry.appId === item.appId)
      ? { ...current, wishlist: current.wishlist.filter(entry => entry.appId !== item.appId) }
      : { ...current, wishlist: [{ appId: item.appId, name: item.name, image: item.image }, ...current.wishlist], dismissed: current.dismissed.filter(id => id !== item.appId) }),
  };

  // Big Picture: the first card takes the focus once, so the controller starts in the deals.
  const focused = useRef(false);
  const firstPick = plan ? true : undefined;
  useEffect(() => {
    if (!fullscreen || hidden || focused.current || firstPick === undefined) return;
    focused.current = true;
    if (!document.activeElement || document.activeElement === document.body) {
      document.querySelector<HTMLElement>('.discover-page:not([hidden]) .shop-open')?.focus({ preventScroll: true });
    }
  }, [fullscreen, hidden, firstPick]);

  const anchor = (id: StoreCategory) => `discover-${id}`;
  // Weight (Joe, 2026-12-16: "viel Weißraum … nicht alles hat den gleichen visuellen Wert"): open are only "Für dich"
  // (large), one "Weil du … spielst", the wishlist (small), the deals and the free games. Everything else waits under
  // "Mehr entdecken" and is not even rendered until asked for, which also keeps the first load light.
  const folded = new Set<StoreCategory>(['newReleases', 'comingSoon', 'topSellers']);
  const [more, setMore] = useState(() => !!section && folded.has(section));
  const [tasteOpen, setTasteOpen] = useState(false);
  const [stageId, setStageId] = useState<number | null>(null);
  const [allOffers, setAllOffers] = useState(false);

  // Start's "Alle anzeigen" names a section: open the fold it lives in and bring it into view as soon as it exists.
  const jumped = useRef<StoreCategory | null>(null);
  useEffect(() => {
    if (section && folded.has(section)) setMore(true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [section]);
  useLayoutEffect(() => {
    if (!section || jumped.current === section || hidden) return;
    const target = document.getElementById(anchor(section));
    if (!target) return;
    jumped.current = section;
    target.scrollIntoView?.({ block: 'start' });
  }, [section, plan, giveaways.length, hidden, more]);

  const pick = <LibraryPick games={visible} mode={preferences.suggestMode} pickedId={pickId} onPick={onPick} actions={actions} onOpenGame={onOpenGame} />;
  const freeSection = giveaways.length > 0 && (
    <DiscoverSection id="discover-free" title={t('Gerade gratis', 'Free right now')} note={t('Daten von GamerPower.com', 'Data from GamerPower.com')}>
      <FreeGameList items={giveaways} onOpen={openGiveaway} />
    </DiscoverSection>
  );

  if (!store) {
    return (
      <div className="discover-page" data-layout={tv ? 'tv' : 'monitor'} hidden={hidden}>
        <header className="discover-header">
          <div className="discover-title"><h1>{t('Shop', 'Shop')}</h1></div>
        </header>
        <p className="discover-off">{t('Persönliche Empfehlungen brauchen den Steam Store. Er ist in den Einstellungen ausgeschaltet.', 'Personal recommendations need the Steam Store. It is switched off in Settings.')}</p>
        <div className="discover-split">
          {freeSection}
          {pick}
        </div>
      </div>
    );
  }

  const state = featured === undefined ? 'loading' : featured === null ? 'failed' : 'ready';
  const placeholders = state === 'loading' || (state === 'ready' && !plan);
  const showTaste = seeds.length > 0 && seedsDone;
  // Shop (owner 2026-12-20: "wenige Infos und Angebote"): every deal there is, best for the user first. Wished games
  // on sale lead, then discounted recommendations in the order of fit, then the rest of Steam's specials. No game twice.
  const pickOf = (rec: Recommendation): ShopPick => ({ item: rec.item, details: rec.details, why: reasonOf(rec, t) || rec.details.genres.slice(0, 3).join(' · ') });
  const localWish = new Set(feedback.wishlist.map(entry => entry.appId));
  const wishWhy = (appId: number) => steamWished.has(appId)
    ? localWish.has(appId) ? t('Wunschliste · Steam und ICHI', 'Wishlist · Steam and ICHI') : t('Steam-Wunschliste', 'Steam wishlist')
    : t('In ICHI gemerkt', 'Kept in ICHI');
  const special = new Map((featured?.specials ?? []).map(item => [item.appId, item]));
  const wishPicks: ShopPick[] = [...steamEntries.map(entry => entry.appId), ...feedback.wishlist.map(entry => entry.appId).filter(appId => !steamWished.has(appId))]
    .map(appId => {
      const details = app(appId);
      const local = feedback.wishlist.find(entry => entry.appId === appId);
      const item = special.get(appId) ?? (details ? detailsItem(details)
        : { appId, name: local?.name || t('Steam-Spiel', 'Steam game'), image: local?.image ?? null, discountPercent: 0, originalPrice: null, finalPrice: null, currency: null });
      return { item, details, why: wishWhy(appId), wish: true };
    });
  const onSale = (entry: ShopPick) => entry.item.discountPercent > 0 && entry.item.finalPrice != null;
  const seen = new Set<number>();
  const once = (entry: ShopPick) => !seen.has(entry.item.appId) && !!seen.add(entry.item.appId);
  const offers: ShopPick[] = plan ? [
    ...wishPicks.filter(onSale).sort((a, b) => b.item.discountPercent - a.item.discountPercent),
    ...[...plan.top, ...plan.anchors.flatMap(shelf => shelf.items), ...plan.genre, ...plan.deals, ...plan.outside, ...plan.newReleases].map(pickOf).filter(onSale),
    ...(featured?.specials ?? []).filter(item => !isOwned(item) && !feedback.dismissed.includes(item.appId) && !giveawayMatches(item, giveaways))
      .flatMap(item => { const details = app(item.appId); return details ? [{ item, details, why: details.genres.slice(0, 3).join(' · ') }] : []; }).filter(onSale),
  ].filter(once) : [];
  const offerIds = new Set(offers.map(entry => entry.item.appId));
  const wishOnSale = offers.filter(entry => entry.wish).length;
  const wishRest = wishPicks.filter(entry => !offerIds.has(entry.item.appId));
  const top = plan ? [...plan.top, ...plan.genre].filter(rec => !offerIds.has(rec.item.appId)).slice(0, 6) : [];
  const shownIds = new Set([...offerIds, ...top.map(rec => rec.item.appId)]);
  const fresh = (recs: Recommendation[]) => recs.filter(rec => !shownIds.has(rec.item.appId));
  const shelves = (plan?.anchors ?? []).map(shelf => ({ ...shelf, items: fresh(shelf.items) })).filter(shelf => shelf.items.length > 0);
  const [firstAnchor, ...otherAnchors] = shelves;
  const genreRecs = plan ? fresh(plan.genre) : [];
  const stagePick = [...offers, ...top.map(pickOf), ...wishRest].find(entry => entry.item.appId === stageId) ?? offers[0] ?? (top[0] && pickOf(top[0]));
  const offerCard = (entry: ShopPick, index: number) => (
    <li key={entry.item.appId}>
      <ShopCard pick={entry} handlers={handlers} api={api} react={!entry.wish} size={tv ? undefined : index === 0 ? 'feature' : index < 3 ? 'side' : undefined} onFocus={() => setStageId(entry.item.appId)} />
    </li>
  );
  const folds = plan ? otherAnchors.length + (genreRecs.length > 0 ? 1 : 0) + (plan.outside.length > 0 ? 1 : 0)
    + (plan.newReleases.length > 0 ? 1 : 0) + (plan.comingSoon.length > 0 ? 1 : 0) + (plan.chart.length > 0 ? 1 : 0) : 0;
  return (
    <div className="discover-page" data-layout={tv ? 'tv' : 'monitor'} hidden={hidden}>
      <header className="discover-header">
        <h1>{t('Shop', 'Shop')}</h1>
        {offers.length > 0 && (
          <p className="shop-summary">{t(`${offers.length} Angebote`, `${offers.length} deals`)}{wishOnSale > 0 && t(` · ${wishOnSale} von deiner Wunschliste`, ` · ${wishOnSale} from your wishlist`)}</p>
        )}
        <LoadState state={state} done={batch.done} total={batch.total} onRetry={() => setAttempt(attempt + 1)} />
      </header>
      {tv && stagePick && <ShopStage pick={stagePick} api={api} />}

      {offers.length > 0 && (
        <DiscoverSection id={anchor('specials')} title={t('Angebote für dich', 'Deals for you')} className="shop-deals"
          note={wishOnSale > 0 ? t('Deine Wunschliste zuerst, dann nach deinem Geschmack', 'Your wishlist first, then by your taste') : hasTaste ? t('Nach deinem Geschmack sortiert', 'Sorted by your taste') : undefined}>
          {tv ? (
            <Rail className="rec-rail shop-rail" label={t('Steam-Angebote', 'Steam deals')}>{offers.slice(0, 30).map(offerCard)}</Rail>
          ) : (
            <>
              <ul className="shop-offers" aria-label={t('Steam-Angebote', 'Steam deals')}>{(allOffers ? offers : offers.slice(0, 11)).map(offerCard)}</ul>
              {offers.length > 11 && (
                <button type="button" className="shelf-link shop-all" aria-expanded={allOffers} onClick={() => setAllOffers(!allOffers)}>
                  {allOffers ? t('Angebote einklappen', 'Collapse deals') : t(`Alle ${offers.length} Angebote zeigen`, `Show all ${offers.length} deals`)}
                </button>
              )}
            </>
          )}
        </DiscoverSection>
      )}

      <DiscoverSection id="discover-for-you" title={t('Für dich', 'For you')} className="discover-lead"
        note={top.length ? t('Ähnlich wie das, was du spielst', 'Similar to what you play') : undefined}
        action={showTaste && (
          <button type="button" className="shelf-link taste-toggle" aria-expanded={tasteOpen} aria-controls="discover-taste" onClick={() => setTasteOpen(!tasteOpen)}>
            <Icon name="sliders" />{t('Geschmack anpassen', 'Adjust taste')}
          </button>
        )}>
        {showTaste && tasteOpen && (
          <TasteStrip profile={profile} seeds={seeds} feedback={feedback}
            onCycle={genre => setFeedback(current => current.more.includes(genre.name) ? toggle(current, 'less', genre.name, 'more')
              : current.less.includes(genre.name) ? toggle(current, 'less', genre.name) : toggle(current, 'more', genre.name, 'less'))}
            onRestore={() => setFeedback(current => ({ ...current, dismissed: [] }))} />
        )}
        {placeholders ? <SkeletonRail label={t('Für dich', 'For you')} size="large" />
          : plan && top.length > 0 ? (
            tv ? (
              <Rail className="rec-rail shop-rail" label={t('Für dich', 'For you')}>
                {top.map(rec => <li key={rec.item.appId}><ShopCard pick={pickOf(rec)} handlers={handlers} onFocus={() => setStageId(rec.item.appId)} /></li>)}
              </Rail>
            ) : (
              <ul className="shop-picks" aria-label={t('Für dich', 'For you')}>
                {top.map(rec => <li key={rec.item.appId}><ShopCard pick={pickOf(rec)} handlers={handlers} size="row" /></li>)}
              </ul>
            )
          ) : state === 'ready' && !loading ? <ColdNote hasTaste={hasTaste} seeds={seeds} />
            : state === 'ready' ? <SkeletonRail label={t('Für dich', 'For you')} size="large" /> : null}
        {feedback.dismissed.length > 0 && !tasteOpen && (
          <button type="button" className="shelf-link taste-restore" onClick={() => setFeedback(current => ({ ...current, dismissed: [] }))}>
            {t(`${feedback.dismissed.length} ausgeblendet · wieder zeigen`, `${feedback.dismissed.length} hidden · show again`)}
          </button>
        )}
      </DiscoverSection>

      <Wishlist picks={wishRest} onSale={wishOnSale} steam={steamWish} tv={tv} handlers={handlers} onFocus={setStageId} />

      {firstAnchor && <AnchorSection shelf={firstAnchor} handlers={handlers} />}

      {freeSection}

      {folds > 0 && (
        <div className="discover-more">
          <button type="button" className="discover-more-toggle" aria-expanded={more} onClick={() => setMore(!more)}>
            <span>{more ? t('Weniger zeigen', 'Show less') : t('Mehr entdecken', 'Discover more')}</span>
            {!more && <span className="discover-more-hint">{t('Genres, Neu, Bald, Charts', 'Genres, new, soon, charts')}</span>}
            <Icon name="chevron" />
          </button>
        </div>
      )}

      {more && plan && (
        <>
          {otherAnchors.map(shelf => <AnchorSection key={shelf.seed.game.gameId} shelf={shelf} handlers={handlers} />)}
          {genreRecs.length > 0 && (
            <DiscoverSection id="discover-genres" title={t('Aus deinen Genres', 'From your genres')} note={topGenres(profile).join(' · ')}>
              <Rail className="rec-rail" label={t('Aus deinen Genres', 'From your genres')}>
                {genreRecs.map(rec => <li key={rec.item.appId}><RecCard rec={rec} handlers={handlers} /></li>)}
              </Rail>
            </DiscoverSection>
          )}
          {plan.outside.length > 0 && (
            <DiscoverSection id="discover-outside" title={t('Mal was anderes', 'Something different')} note={t('Gut bewertet, nicht dein übliches Genre', 'Well rated, not your usual genre')}>
              <Rail className="rec-rail" label={t('Mal was anderes', 'Something different')}>
                {plan.outside.map(rec => <li key={rec.item.appId}><RecCard rec={rec} handlers={handlers} fresh /></li>)}
              </Rail>
            </DiscoverSection>
          )}
          {plan.newReleases.length > 0 && (
            <DiscoverSection id={anchor('newReleases')} title={t('Neu bei Steam', 'New on Steam')}>
              <Rail className="rec-rail" label={t('Neu bei Steam', 'New on Steam')}>
                {plan.newReleases.map(rec => <li key={rec.item.appId}><RecCard rec={rec} handlers={handlers} /></li>)}
              </Rail>
            </DiscoverSection>
          )}
          {plan.comingSoon.length > 0 && (
            <DiscoverSection id={anchor('comingSoon')} title={t('Erscheint bald', 'Coming soon')}>
              <Rail className="rec-rail" label={t('Erscheint bald', 'Coming soon')}>
                {plan.comingSoon.map(rec => <li key={rec.item.appId}><RecCard rec={rec} handlers={handlers} upcoming /></li>)}
              </Rail>
            </DiscoverSection>
          )}
          {plan.chart.length > 0 && <Charts chart={plan.chart} owned={owned} tv={tv} onOpen={onOpenApp} />}
          <p className="discover-credit">{t(
            'Empfehlungen von ICHI aus deiner Bibliothek und Steams aktuellen Listen. Steams eigene „Empfohlen für dich“-Liste braucht eine Anmeldung im Steam Store, die ICHI nicht hat. Preise und Charts: Steam Store. Gekauft wird im Steam-Client; ICHI verkauft nichts.',
            'Recommendations by ICHI from your library and Steam\'s current lists. Steam\'s own "Recommended for you" needs a Steam Store sign-in, which ICHI does not have. Prices and charts: Steam Store. Purchases happen in the Steam client; ICHI sells nothing.',
          )}</p>
        </>
      )}
    </div>
  );
}

const topGenres = (profile: TasteProfile) => profile.genres.filter(genre => genre.weight > 0).slice(0, 3).map(genre => genre.name);

function DiscoverSection({ id, title, heading, note, action, children, className }: { id: string; title: string; heading?: ReactNode; note?: string; action?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <section id={id} className={className ? `discover-section ${className}` : 'discover-section'} aria-label={title}>
      <div className="section-head"><h2>{heading ?? title}</h2>{note && <span className="section-note">{note}</span>}{action}</div>
      {children}
    </section>
  );
}

/** One quiet line in the header: loading, the progress while Steam answers, or what failed. */
function LoadState({ state, done, total, onRetry }: { state: 'loading' | 'failed' | 'ready'; done: number; total: number; onRetry: () => void }) {
  const t = useTranslation();
  if (state === 'failed') {
    return (
      <p className="discover-status" role="status" data-state="failed">
        {t('Steam Store nicht erreichbar. Deine Bibliothek ist davon nicht betroffen.', 'Steam Store not reachable. Your library is not affected.')}
        <button type="button" className="shelf-link" onClick={onRetry}><Icon name="refresh" />{t('Erneut versuchen', 'Try again')}</button>
      </p>
    );
  }
  if (state === 'ready' && done >= total) return null;
  return (
    <p className="discover-status" role="status">
      {state === 'loading' ? t('Steam Store wird geladen …', 'Loading Steam Store…') : t(`Lade Steam-Seiten · ${done} von ${total}`, `Loading Steam pages · ${done} of ${total}`)}
      {state === 'ready' && total > 0 && <span className="discover-progress" aria-hidden="true"><span style={{ width: `${Math.round(done / total * 100)}%` }} /></span>}
    </p>
  );
}

/** Empty cards of the final size while Steam answers, so nothing moves when the real ones arrive. */
function SkeletonRail({ label, size }: { label: string; size?: 'large' }) {
  return (
    <ul className="rec-rail rec-skeletons" aria-label={label} aria-busy="true">
      {Array.from({ length: 6 }, (_, index) => <li key={index}><span className="rec-card rec-skeleton" data-size={size} aria-hidden="true"><span className="rec-art" /><span className="rec-line" /><span className="rec-line short" /></span></li>)}
    </ul>
  );
}

function ColdNote({ hasTaste, seeds }: { hasTaste: boolean; seeds: TasteSeed[] }) {
  const t = useTranslation();
  return (
    <div className="discover-cold">
      <h3>{hasTaste ? t('Heute passt nichts Neues', 'Nothing new fits today') : t('Noch kein Geschmacksprofil', 'No taste profile yet')}</h3>
      <p>{hasTaste ? t('Unter Steams aktuellen Spielen ähnelt keins deinen Lieblingsspielen.', 'None of Steam\'s current games resembles your favourites.')
        : seeds.length ? t('Für deine meistgespielten Spiele hat Steam keine Genres.', 'Steam has no genres for your most played games.')
          : t('Spiel ein paar Spiele über ICHI oder markiere Favoriten, dann stellt ICHI hier Spiele für dich zusammen.', 'Play a few games through ICHI or mark favourites, then ICHI puts games together for you here.')}</p>
    </div>
  );
}

// ---------- Reasons ----------

/** "Weil du Hades spielst", "Vom Studio hinter Hades", "Passt zu Action und RPG": one line, the strongest reason. */
function reasonOf(rec: Recommendation, t: T): string {
  const anchor = rec.anchor;
  if (anchor?.developer) return t(`Vom Studio hinter ${anchor.seed.game.displayTitle}`, `From the studio behind ${anchor.seed.game.displayTitle}`);
  if (anchor) return t(`Weil du ${anchor.seed.game.displayTitle} spielst`, `Because you play ${anchor.seed.game.displayTitle}`);
  if (rec.shared.length) return t(`Passt zu ${joinWords(rec.shared.slice(0, 2), 'und')}`, `Fits ${joinWords(rec.shared.slice(0, 2), 'and')}`);
  return '';
}

function seedFact(seed: TasteSeed, t: T): string {
  const parts: string[] = [];
  if (seed.game.playtimeMinutes && seed.game.playtimeMinutes >= 60) parts.push(t(`${formatDuration(seed.game.playtimeMinutes)} gespielt`, `${formatDuration(seed.game.playtimeMinutes)} played`));
  if (seed.game.favorite) parts.push(t('Favorit', 'Favourite'));
  if (seed.sessions > 0) parts.push(t(`${seed.sessions} ${seed.sessions === 1 ? 'Session' : 'Sessions'} in 4 Wochen`, `${seed.sessions} ${seed.sessions === 1 ? 'session' : 'sessions'} in 4 weeks`));
  return parts.join(' · ');
}

const joinWords = (words: string[], and: string) => words.length < 2 ? words.join('') : `${words.slice(0, -1).join(', ')} ${and} ${words.at(-1)}`;

// ---------- Cards ----------

const Img = ({ src }: { src: string }) => <img src={src} alt="" loading="lazy" decoding="async" draggable={false} />;

/**
 * The four answers to a game, icons only, always in the same place on the artwork (top right). Their names are the
 * buttons' labels and tooltips; a pressed answer only changes colour, so nothing moves.
 */
function CardActions({ item, handlers, wish = true, react = true }: { item: StoreItem; handlers: CardHandlers; wish?: boolean; react?: boolean }) {
  const t = useTranslation();
  const { feedback, steamWished } = handlers;
  const interested = feedback.interested.includes(item.appId);
  const wished = feedback.wishlist.some(entry => entry.appId === item.appId);
  const onSteam = steamWished.has(item.appId);
  const label = (text: string) => ({ 'aria-label': `${text}: ${item.name}`, title: text });
  return (
    <span className="card-actions">
      {react && <button type="button" className="card-action" aria-pressed={interested} {...label(t('Interessiert mich', 'Interested'))} onClick={() => handlers.onInterested(item)}><Icon name="thumb" /></button>}
      {wish && (
        <button type="button" className="card-action" aria-pressed={wished || onSteam} disabled={onSteam && !wished}
          {...label(onSteam && !wished ? t('Auf deiner Steam-Wunschliste', 'On your Steam wishlist') : t('Wunschliste', 'Wishlist'))} onClick={() => handlers.onWish(item)}>
          <Icon name="heart" />
        </button>
      )}
      {react && <button type="button" className="card-action" {...label(t('Nicht interessiert', 'Not interested'))} onClick={() => handlers.onDismiss(item)}><Icon name="close" /></button>}
      <button type="button" className="card-action" {...label(t('Im Steam Store', 'In the Steam Store'))} onClick={() => handlers.onSteam(item.appId)}><Icon name="external" /></button>
    </span>
  );
}

/**
 * The one card format: Steam's header artwork, the name, one line why, the price. Fixed size, every line clipped to
 * one, so a rail stays even whatever Steam sends.
 */
function RecCard({ rec, handlers, size, upcoming = false, fresh = false, deal = false }: { rec: Recommendation; handlers: CardHandlers; size?: 'large'; upcoming?: boolean; fresh?: boolean; deal?: boolean }) {
  const t = useTranslation();
  const art = rec.details.headerImage ?? rec.item.image;
  const why = fresh ? t(`Neu für dich: ${joinWords(rec.fresh.slice(0, 2), 'und')}`, `New to you: ${joinWords(rec.fresh.slice(0, 2), 'and')}`)
    : deal && !(rec.shared.length > 0 && rec.score > 0.12) ? rec.details.genres.slice(0, 3).join(', ')
      : reasonOf(rec, t) || rec.details.genres.slice(0, 3).join(', ');
  return (
    <article className="rec-card" data-size={size} data-app-id={rec.item.appId} aria-label={rec.item.name}>
      <button type="button" className="rec-open" onClick={() => handlers.onOpen(rec.item.appId)} aria-label={t(`${rec.item.name}: Details`, `${rec.item.name}: details`)}>
        <span className="rec-art">
          {art ? <Img src={art} /> : <span className="capsule-name">{rec.item.name}</span>}
          {rec.item.discountPercent > 0 && <span className="deal-flag">−{rec.item.discountPercent} %</span>}
        </span>
        <span className="rec-copy">
          <strong className="rec-name">{rec.item.name}</strong>
          {why && <span className="rec-why" data-fresh={fresh || undefined}>{!fresh && !deal && rec.anchor && <Icon name="sparkle" />}{why}</span>}
          <span className="rec-price">{upcoming ? <span className="rec-date">{rec.details.releaseDate ?? t('Termin offen', 'Date to be announced')}</span> : <StorePrice item={rec.item} />}</span>
        </span>
      </button>
      <CardActions item={rec.item} handlers={handlers} />
    </article>
  );
}

/** What a shop card shows: Steam's list entry (prices in cents), its app page once loaded, and one line why. */
interface ShopPick { item: StoreItem; details: StoreDetails | null | undefined; why: string; wish?: boolean }

const CDN = 'https://shared.akamai.steamstatic.com/store_item_assets/steam/apps';
// Steam's key art without text (3840 px) and the game's logo, as on Home. Not every app has them, so each falls back.
const heroOf = (appId: number) => `${CDN}/${appId}/library_hero.jpg`;
const logoOf = (appId: number) => `${CDN}/${appId}/logo.png`;

/** The first source that loads; a broken one hands over to the next, none leaves the card's fallback gradient. */
function Art({ sources }: { sources: (string | null | undefined)[] }) {
  const list = sources.filter((src): src is string => !!src);
  const key = list.join('|');
  const [failed, setFailed] = useState({ key, count: 0 });
  const count = failed.key === key ? failed.count : 0;
  const src = list[count];
  return src ? <img src={src} alt="" decoding="async" draggable={false} onError={() => setFailed({ key, count: count + 1 })} /> : null;
}

/** The game's logo, or its name set in type where Steam has none. */
function Logo({ appId, name, className }: { appId: number; name: string; className: string }) {
  const [broken, setBroken] = useState<number | null>(null);
  return broken === appId ? <span className={`${className} as-text`}>{name}</span>
    : <img className={className} src={logoOf(appId)} alt={name} decoding="async" draggable={false} onError={() => setBroken(appId)} />;
}

/** A store app as a list entry, from its app page (wishlist games are not in Steam's lists). */
const detailsItem = (details: StoreDetails): StoreItem => ({
  appId: details.appId, name: details.name, discountPercent: details.discountPercent, image: details.headerImage,
  originalPrice: details.originalPrice ?? null, finalPrice: details.finalPrice ?? null, currency: details.currency ?? null,
});

const PLAY_MODES = /koop|co-op|mehrspieler|multi-?player|pvp|controller/i;

/** What the game is in a few words: ratings, studio, year; for the stage also how it is played. */
function factsOf(details: StoreDetails | null | undefined, t: T, language: string, modes = false): string[] {
  if (!details) return [];
  const year = details.comingSoon ? null : details.releaseDate?.match(/\d{4}/)?.[0];
  return [
    details.metacritic ? `Metacritic ${details.metacritic}` : null,
    details.recommendations ? t(`${details.recommendations.toLocaleString(language)} Bewertungen`, `${details.recommendations.toLocaleString(language)} reviews`) : null,
    details.developers[0] ?? null,
    year ?? null,
    ...(modes ? details.features.filter(feature => PLAY_MODES.test(feature)).slice(0, 2) : []),
  ].filter((fact): fact is string => !!fact);
}

/** The price reads first: final price large, the original crossed out, the saving in words. */
function Price({ pick }: { pick: ShopPick }) {
  const t = useTranslation();
  const language = useLanguage();
  const { item, details } = pick;
  const { finalPrice, originalPrice, currency, discountPercent } = item;
  if (finalPrice == null || !currency) {
    const text = details === undefined ? t('Preis wird geladen …', 'Loading price…') : !details ? t('Preis gerade nicht abrufbar', 'Price not available right now')
      : details.comingSoon ? details.releaseDate ?? t('Erscheint bald', 'Coming soon') : details.isFree ? t('Kostenlos', 'Free') : details.price;
    return text ? <span className="shop-price"><b className="shop-price-text">{text}</b></span> : null;
  }
  const money = (cents: number) => formatMoney(cents, currency, language);
  const saving = discountPercent > 0 && originalPrice != null ? originalPrice - finalPrice : 0;
  return (
    <span className="shop-price">
      {discountPercent > 0 && <span className="shop-cut">−{discountPercent} %</span>}
      <b>{finalPrice === 0 ? t('Kostenlos', 'Free') : money(finalPrice)}</b>
      {discountPercent > 0 && originalPrice != null && <s>{money(originalPrice)}</s>}
      {saving > 0 && <span className="shop-save">{t(`Du sparst ${money(saving)}`, `You save ${money(saving)}`)}</span>}
    </span>
  );
}

/** A value that follows `value` once it has stood still for `ms` (the stage asks CheapShark only where focus rests). */
function useSettled<V>(value: V, ms: number): V {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), ms);
    return () => clearTimeout(timer);
  }, [value, ms]);
  return settled;
}

/**
 * What CheapShark adds to a Steam price, without mixing currencies (its prices are in dollars): whether Steam's price
 * is the lowest yet, and a store that takes more off.
 */
function MarketLine({ api, item }: { api: Api; item: StoreItem }) {
  const t = useTranslation();
  const appId = useSettled(item.appId, 450);
  const info = useStoreValue(() => api.store.market({ appId }), `market:app:${appId}`);
  const prices = appId === item.appId && info?.enabled ? info.prices : null;
  if (!prices) return null;
  const steam = prices.deals.find(deal => deal.store === 'Steam');
  const record = !!steam && item.discountPercent > 0 && prices.historicLowCents != null && steam.priceCents <= prices.historicLowCents;
  const other = prices.deals.filter(deal => deal.store !== 'Steam' && Math.round(deal.savingsPercent) > item.discountPercent)
    .sort((a, b) => b.savingsPercent - a.savingsPercent)[0];
  if (!record && !other) return null;
  return (
    <span className="shop-market" title={t('Laut CheapShark, ohne Gewähr', 'According to CheapShark, without guarantee')}>
      {record && <span className="shop-low">{t('Tiefster Preis bisher', 'Lowest price yet')}</span>}
      {other && <span>{t(`Bei ${other.store} −${Math.round(other.savingsPercent)} %`, `At ${other.store} −${Math.round(other.savingsPercent)} %`)}</span>}
    </span>
  );
}

/**
 * Shop card (owner 2026-12-20: "schlechte Bilder, wenige Infos"). Feature and side cards carry Steam's key art and
 * logo; grid cards Steam's header at its own proportions (no crop, no blur); row cards add genres and facts.
 */
function ShopCard({ pick, handlers, size, react = true, api, onFocus }: {
  pick: ShopPick; handlers: CardHandlers; size?: 'feature' | 'side' | 'row'; react?: boolean; api?: Api; onFocus?: () => void;
}) {
  const t = useTranslation();
  const language = useLanguage();
  const { item, details } = pick;
  const name = item.name || details?.name || "";
  const header = details?.headerImage ?? item.image;
  const big = size === 'feature' || size === 'side';
  const facts = factsOf(details, t, language);
  return (
    <article className="shop-card" data-size={size} data-app-id={item.appId} aria-label={name}>
      <button type="button" className="shop-open" onClick={() => handlers.onOpen(item.appId)} onFocus={onFocus} onMouseEnter={onFocus} aria-label={t(`${name}: Details`, `${name}: details`)}>
        <span className="shop-art">
          {big ? <Art sources={[heroOf(item.appId), details?.screenshots[0], header]} /> : header ? <Img src={header} /> : <span className="capsule-name">{name}</span>}
          {!big && item.discountPercent > 0 && <span className="shop-flag">−{item.discountPercent} %</span>}
        </span>
        <span className="shop-copy">
          {big && pick.why && <span className="shop-tag">{pick.wish && <span aria-hidden="true">◇ </span>}{pick.why}</span>}
          {big ? <Logo appId={item.appId} name={name} className="shop-logo" /> : <strong className="shop-name">{name}</strong>}
          {!big && pick.why && <span className="shop-why">{pick.wish && <span aria-hidden="true">◇ </span>}{pick.why}</span>}
          {size === 'row' && details && details.genres.length > 0 && <span className="shop-genres">{details.genres.slice(0, 3).join(' · ')}</span>}
          <Price pick={pick} />
          {size === 'feature' && api && <MarketLine api={api} item={item} />}
          {size !== 'side' && facts.length > 0 && <span className="shop-facts">{facts.join(' · ')}</span>}
        </span>
      </button>
      <CardActions item={{ ...item, name }} handlers={handlers} react={react} />
    </article>
  );
}

/**
 * Big Picture shop stage (owner 2026-12-20: the TV needs its own shop): the focused game fills the screen like on the
 * TV Home, with its key art and logo; the rails below only choose. Price, saving and what the game is, from the couch.
 */
function ShopStage({ pick, api }: { pick: ShopPick; api: Api }) {
  const t = useTranslation();
  const language = useLanguage();
  const { item, details } = pick;
  const name = item.name || details?.name || "";
  const facts = [...factsOf(details, t, language, true), ...(details?.genres.slice(0, 3) ?? [])];
  return (
    <section className="tv-shop-stage" aria-label={name} aria-live="polite">
      <span className="tv-shop-art" key={item.appId}><Art sources={[heroOf(item.appId), details?.screenshots[0], details?.background, details?.headerImage ?? item.image]} /></span>
      <div className="tv-shop-copy">
        {pick.why && <p className="tv-shop-why">{pick.wish && <span aria-hidden="true">◇ </span>}{pick.why}</p>}
        <h2 className="tv-shop-name"><Logo key={item.appId} appId={item.appId} name={name} className="tv-shop-logo" /></h2>
        {details?.shortDescription && <p className="tv-shop-lead">{details.shortDescription}</p>}
        <Price pick={pick} />
        <MarketLine api={api} item={item} />
        {facts.length > 0 && <p className="tv-shop-facts">{facts.join(' · ')}</p>}
      </div>
    </section>
  );
}

// ---------- Dein Geschmack ----------

/**
 * The taste in one line: the genres it is made of, each a chip that cycles neutral → mehr → weniger, and what it
 * rests on. The details sit in the chips' tooltips, not in paragraphs.
 */
function TasteStrip({ profile, seeds, feedback, onCycle, onRestore }: {
  profile: TasteProfile;
  seeds: TasteSeed[];
  feedback: DiscoverFeedback;
  onCycle: (genre: GenreWeight) => void;
  onRestore: () => void;
}) {
  const t = useTranslation();
  const genres = [...profile.genres.filter(genre => genre.weight > 0).slice(0, 7), ...profile.genres.filter(genre => genre.adjusted === 'less')];
  const dismissed = feedback.dismissed.length;
  const names = seeds.map(seed => seed.game.displayTitle);
  const basis = t(`Aus ${seeds.length} ${seeds.length === 1 ? 'Spiel' : 'Spielen'}`, `From ${seeds.length} ${seeds.length === 1 ? 'game' : 'games'}`);
  const unknown = profile.unknown.map(seed => seed.game.displayTitle);
  const state = (genre: GenreWeight) => genre.adjusted === 'more' ? t('mehr davon', 'more of it') : genre.adjusted === 'less' ? t('weniger', 'less') : t('normal', 'normal');
  return (
    <section id="discover-taste" className="taste-strip" aria-label={t('Dein Geschmack', 'Your taste')}>
      <h2 className="taste-label">{t('Dein Geschmack', 'Your taste')}</h2>
      {genres.length > 0 ? (
        <ul className="taste-chips">
          {genres.map(genre => (
            <li key={genre.name}>
              <button type="button" className="taste-chip" data-adjusted={genre.adjusted}
                aria-label={t(`${genre.name}: ${state(genre)}. Klicken ändert`, `${genre.name}: ${state(genre)}. Click to change`)}
                title={t(`Aus ${genre.games.slice(0, 3).join(', ')} · Klick: mehr, weniger, normal`, `From ${genre.games.slice(0, 3).join(', ')} · Click: more, less, normal`)}
                onClick={() => onCycle(genre)}>
                <span className="taste-genre-name">{genre.name}</span>
                {genre.weight > 0 && <span className="taste-share">{Math.round(genre.share * 100)} %</span>}
                {genre.adjusted && <span className="taste-mark" data-adjusted={genre.adjusted} aria-hidden="true" />}
              </button>
            </li>
          ))}
        </ul>
      ) : <span className="taste-basis">{t('Steam nennt für deine Spiele keine Genres.', 'Steam names no genres for your games.')}</span>}
      <span className="taste-basis" title={[names.join(', '), unknown.length ? t(`Ohne Steam-Seite: ${unknown.join(', ')}`, `No Steam page: ${unknown.join(', ')}`) : ''].filter(Boolean).join('\n')}>
        {basis}{unknown.length > 0 && t(`, ${unknown.length} ohne Steam-Seite`, `, ${unknown.length} without a Steam page`)}
      </span>
      {dismissed > 0 && (
        <button type="button" className="shelf-link taste-restore" onClick={onRestore}>
          {t(`${dismissed} ausgeblendet · wieder zeigen`, `${dismissed} hidden · show again`)}
        </button>
      )}
    </section>
  );
}

// ---------- Wunschliste ----------

/**
 * "Deine Wunschliste": the Steam wishlist (read through the Steam connection) and what was marked in ICHI, each card
 * saying where it is kept. Wished games on sale already lead the Shop, so they are not shown twice. ICHI cannot add
 * to the Steam wishlist; the Steam button opens the store page.
 */
function Wishlist({ picks, onSale, steam, tv, handlers, onFocus }: {
  picks: ShopPick[];
  onSale: number;
  steam: SteamWish;
  tv: boolean;
  handlers: CardHandlers;
  onFocus: (appId: number) => void;
}) {
  const t = useTranslation();
  const [all, setAll] = useState(false);
  const steamNote = steam.state === 'failed'
    ? steam.private ? t('Steam-Wunschliste privat, daher nicht lesbar', 'Steam wishlist private, so not readable') : t('Steam-Wunschliste gerade nicht lesbar', 'Steam wishlist not readable right now')
    : steam.state === 'off' ? t('Steam-Konto nicht verbunden, nur ICHI', 'Steam account not connected, ICHI only')
      : steam.state === 'ready' ? t('Steam und in ICHI gemerkt', 'Steam and kept in ICHI') : undefined;
  const note = [steamNote, onSale > 0 ? t(`${onSale} im Angebot, oben`, `${onSale} on sale, above`) : null].filter(Boolean).join(' · ');
  // Inside the wishlist "Steam-Wunschliste" on every card says nothing; only ICHI-kept games say where they are kept.
  const steamOnly = t('Steam-Wunschliste', 'Steam wishlist');
  const card = (pick: ShopPick) => <li key={pick.item.appId}><ShopCard pick={pick.why === steamOnly ? { ...pick, why: '' } : pick} handlers={handlers} react={false} onFocus={() => onFocus(pick.item.appId)} /></li>;
  const shown = all || tv ? picks : picks.slice(0, 8);
  return (
    <DiscoverSection id="discover-wishlist" title={t('Deine Wunschliste', 'Your wishlist')} note={note || undefined}>
      {picks.length === 0 ? (
        <p className="discover-empty">{steam.state === 'loading' ? t('Wird geladen …', 'Loading…')
          : onSale > 0 ? t('Alles darauf ist gerade im Angebot, siehe oben.', 'Everything on it is on sale right now, see above.')
            : t('Noch leer. Merk dir Spiele mit dem Herz auf einer Karte.', 'Empty so far. Keep games with the heart on a card.')}</p>
      ) : tv ? (
        <Rail className="rec-rail shop-rail" label={t('Deine Wunschliste', 'Your wishlist')}>{shown.map(card)}</Rail>
      ) : (
        <>
          <ul className="shop-grid" aria-label={t('Deine Wunschliste', 'Your wishlist')}>{shown.map(card)}</ul>
          {picks.length > 8 && (
            <button type="button" className="shelf-link shop-all" aria-expanded={all} onClick={() => setAll(!all)}>
              {all ? t('Wunschliste einklappen', 'Collapse wishlist') : t(`Alle ${picks.length} zeigen`, `Show all ${picks.length}`)}
            </button>
          )}
        </>
      )}
    </DiscoverSection>
  );
}

// ---------- Weil du … spielst ----------

/** One row per library game the recommendations resemble; the game itself is only named in the heading, never offered. */
function AnchorSection({ shelf, handlers }: { shelf: AnchorShelf; handlers: CardHandlers }) {
  const t = useTranslation();
  const game = shelf.seed.game;
  const title = t(`Weil du ${game.displayTitle} spielst`, `Because you play ${game.displayTitle}`);
  return (
    <DiscoverSection id={`discover-because-${game.gameId}`} title={title} className="discover-anchor" note={seedFact(shelf.seed, t) || undefined}
      heading={<>{t('Weil du', 'Because you play')} <span className="anchor-thumb" aria-hidden="true"><CoverArt coverId={game.coverId} title={game.displayTitle} /></span>{game.displayTitle}{t(' spielst', '')}</>}>
      <Rail className="rec-rail" label={title}>
        {shelf.items.map(rec => <li key={rec.item.appId}><RecCard rec={rec} handlers={handlers} /></li>)}
      </Rail>
    </DiscoverSection>
  );
}

// ---------- Steam-Charts ----------

/** Steam's chart, plainly general: every place, marked where it is the user's own or already recommended above. */
function Charts({ chart, owned, tv, onOpen }: { chart: PersonalPlan['chart']; owned: Map<string, GameDto>; tv: boolean; onOpen: (appId: number) => void }) {
  const t = useTranslation();
  return (
    <DiscoverSection id="discover-topSellers" title={t('Steam-Charts', 'Steam charts')} className="discover-charts" note={t('Allgemein, nicht persönlich', 'General, not personal')}>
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
                  {mine ? <OwnedMark game={mine} /> : forYou ? <span className="foryou-mark"><Icon name="sparkle" />{t('Für dich', 'For you')}</span> : <StorePrice item={item} />}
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
 * "Überrasch mich": one game from the whole library (installed or not), picked by the suggestion mode from
 * Settings, as one compact row. It looks like the library, never like a store item.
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
  // First visit, or the pick disappeared (hidden, removed): roll one instead of leaving an empty band.
  const missing = !game;
  useEffect(() => {
    if (missing) {
      const next = pick();
      if (next !== pickedId) onPick(next);
    }
  }, [missing, games]);
  if (!game) return null;

  const why = mode === 'backlog' ? t('kaum oder nie gespielt', 'barely or never played')
    : mode === 'forgotten' ? t('seit 30 Tagen nicht gespielt', 'not played for 30 days')
      : mode === 'random' ? t('reiner Zufall', 'pure chance')
        : t('länger nicht gespielt', 'not played for a while');
  const action = primaryAction(game);
  const launching = game.status === 'launching';
  const label = launching ? ui.launching : action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : ui.play;
  const meta = [
    sourceName[game.platform],
    game.installState === 'installed' ? null : t('nicht installiert', 'not installed'),
    game.lastPlayedAt ? t(`zuletzt ${formatAgo(game.lastPlayedAt)}`, `last played ${formatAgo(game.lastPlayedAt)}`) : t('noch nie gespielt', 'never played'),
    why,
  ].filter(Boolean).join(' · ');

  return (
    <section className="discover-pick" aria-label={t('Überrasch mich', 'Surprise me')}>
      <button type="button" className="pick-art" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)} aria-label={t(`${game.displayTitle}: Details`, `${game.displayTitle}: details`)}>
        <HeroArt heroId={game.heroId} coverId={game.coverId} />
      </button>
      <div className="pick-copy">
        <p className="pick-label"><span className="signet" aria-hidden="true" />{t('Überrasch mich · aus deiner Bibliothek', 'Surprise me · from your library')}</p>
        <h2>{game.displayTitle}</h2>
        <p className="pick-meta"><PlatformLogo platform={game.platform} size={14} />{meta}</p>
      </div>
      <div className="pick-actions">
        {(action || launching) && (
          <button type="button" className="primary" disabled={launching || actions.busy.has(game.gameId)} onClick={() => actions.run(game)}>
            {action === 'launch' && <Icon name="play" />}{label}
          </button>
        )}
        <button type="button" className="stage-button" onClick={() => onPick(pick(game.gameId))}><Icon name="dice" />{t('Anderes Spiel', 'Another game')}</button>
      </div>
    </section>
  );
}
