// Discover iteration 2 (2026-12-15): a taste profile from what ICHI already knows and recommendations from Steam's
// current lists, each with the reason it is shown. Pure functions; the page loads the data and renders the result.
//
// What feeds the profile (nothing else, nothing invented):
// - the library: playtime, favourites, collections (GameDto, collections),
// - ICHI's own sessions of the last 28 days (play_history),
// - the genres and developers on the Steam Store page of those games (steam_store_details; non-Steam games are
//   matched by exact title, as the game page does), and
// - what the user said on Discover: interested, not interested, more or less of a genre.
// Candidates are only the apps in Steam's featured lists (specials, top sellers, new releases, coming soon): there is
// no Steam API for similar games, so "similar" here means shared genres or the same studio, and the page says so.
import type { Collection, GameDto, PlaySession, StoreDetails, StoreFeatured, StoreItem } from '../ipc/api';
import { titleKey } from './select';

/** Games of the library that carry the profile at most. */
export const SEED_LIMIT = 8;
/** Days of ICHI sessions that count as "recently played". */
export const RECENT_DAYS = 28;

export type SeedReason = 'favorite' | 'playtime' | 'recent' | 'collection';
export interface TasteSeed {
  game: GameDto;
  weight: number;
  reasons: SeedReason[];
  /** ICHI sessions in the last `RECENT_DAYS` days. */
  sessions: number;
}

/** What the user told Discover; kept in this app (see `useDiscoverFeedback`). */
export interface WishItem { appId: number; name: string; image: string | null }
export interface DiscoverFeedback {
  interested: number[];
  dismissed: number[];
  wishlist: WishItem[];
  /** Genres the user asked for more or less of. */
  more: string[];
  less: string[];
}
export const emptyFeedback: DiscoverFeedback = { interested: [], dismissed: [], wishlist: [], more: [], less: [] };

/**
 * The games that say most about the user's taste: long played, favourites, played lately, kept in a collection.
 * A game with none of these signals does not count; owning a game alone says little.
 */
export function tasteSeeds(games: GameDto[], sessions: PlaySession[], collections: readonly Collection[], limit = SEED_LIMIT): TasteSeed[] {
  const counts = new Map<string, number>();
  for (const session of sessions) counts.set(session.gameId, (counts.get(session.gameId) ?? 0) + 1);
  const collected = new Set(collections.flatMap(collection => collection.gameIds));
  const seeds: TasteSeed[] = [];
  for (const game of games) {
    if (game.isTechnical || game.hidden) continue;
    const hours = (game.playtimeMinutes ?? 0) / 60;
    const recent = counts.get(game.gameId) ?? 0;
    const reasons: SeedReason[] = [];
    let weight = 0;
    if (hours >= 1) { weight += Math.log2(1 + hours); reasons.push('playtime'); }
    if (game.favorite) { weight += 3; reasons.push('favorite'); }
    if (recent > 0) { weight += Math.min(recent, 10) * 0.4; reasons.push('recent'); }
    if (weight > 0 && collected.has(game.gameId)) { weight += 0.5; reasons.push('collection'); }
    if (weight > 0) seeds.push({ game, weight, reasons, sessions: recent });
  }
  // One entry per title: the same game on two platforms is one taste.
  const byTitle = new Map<string, TasteSeed>();
  for (const seed of seeds.sort((a, b) => b.weight - a.weight)) {
    const key = titleKey(seed.game.displayTitle);
    if (!byTitle.has(key)) byTitle.set(key, seed);
  }
  return [...byTitle.values()].slice(0, limit);
}

export interface GenreWeight {
  name: string;
  weight: number;
  /** Part of all weight, 0–1. */
  share: number;
  /** Library games that carry this genre, heaviest first. */
  games: string[];
  adjusted?: 'more' | 'less';
}

export interface TasteProfile {
  genres: GenreWeight[];
  /** Seeds with a Steam page, each with its genres and developers. */
  known: { seed: TasteSeed; details: StoreDetails }[];
  /** Seeds without a Steam page (no genres from them). */
  unknown: TasteSeed[];
  /** Steam apps that are the user's own (never recommended). */
  ownApps: Set<number>;
}

const MORE = 1.6;

export function buildProfile(seeds: TasteSeed[], detailsOf: (seed: TasteSeed) => StoreDetails | null | undefined, feedback: DiscoverFeedback,
  interested: readonly StoreDetails[] = []): TasteProfile {
  const known: TasteProfile['known'] = [];
  const unknown: TasteSeed[] = [];
  const weights = new Map<string, { weight: number; games: string[] }>();
  const add = (genre: string, weight: number, title?: string) => {
    const entry = weights.get(genre) ?? { weight: 0, games: [] };
    entry.weight += weight;
    if (title && !entry.games.includes(title)) entry.games.push(title);
    weights.set(genre, entry);
  };
  for (const seed of seeds) {
    const details = detailsOf(seed);
    if (!details) { unknown.push(seed); continue; }
    known.push({ seed, details });
    for (const genre of details.genres) add(genre, seed.weight, seed.game.displayTitle);
  }
  // A game marked as interesting counts like an hour-long game; it shifts, it does not lead.
  for (const details of interested) for (const genre of details.genres) add(genre, 1);
  for (const genre of feedback.more) if (weights.has(genre)) weights.get(genre)!.weight *= MORE;
  const effective = (name: string, weight: number) => feedback.less.includes(name) ? 0 : weight;
  const total = [...weights].reduce((sum, [name, entry]) => sum + effective(name, entry.weight), 0) || 1;
  const genres = [...weights]
    .map(([name, entry]): GenreWeight => ({
      name, weight: effective(name, entry.weight), share: effective(name, entry.weight) / total, games: entry.games,
      adjusted: feedback.less.includes(name) ? 'less' : feedback.more.includes(name) ? 'more' : undefined,
    }))
    .sort((a, b) => b.weight - a.weight || a.name.localeCompare(b.name));
  return { genres, known, unknown, ownApps: new Set(known.map(entry => entry.details.appId)) };
}

export type RecKind = 'top' | 'similar' | 'genre' | 'outside' | 'new' | 'soon' | 'deal';
export interface Recommendation {
  item: StoreItem;
  details: StoreDetails;
  score: number;
  /** Genres the app shares with the profile, strongest first. */
  shared: string[];
  /** The library game it resembles most, with what they share. */
  anchor?: { seed: TasteSeed; genres: string[]; developer: string | null };
  /** For "outside": its genres that do not occur in the profile. */
  fresh: string[];
}

export interface AnchorShelf { seed: TasteSeed; items: Recommendation[] }

export interface PersonalPlan {
  top: Recommendation[];
  anchors: AnchorShelf[];
  genre: Recommendation[];
  outside: Recommendation[];
  newReleases: Recommendation[];
  comingSoon: Recommendation[];
  /** Steam deals in the order of fit (the reason is shown where there is one). */
  deals: Recommendation[];
  /** Steam's chart, every place; `forYou` marks places already recommended above. */
  chart: { item: StoreItem; rank: number; forYou: boolean }[];
  /** Apps of the chart without details are kept, every other app needs details to be judged. */
  pending: number;
}

/** Every app of Steam's lists once, in a stable order. */
export function candidateItems(featured: StoreFeatured): StoreItem[] {
  const seen = new Map<number, StoreItem>();
  for (const list of [featured.newReleases, featured.specials, featured.topSellers, featured.comingSoon]) {
    for (const item of list) {
      // Keep the entry with a price cut; the deal list carries it, the other lists may not.
      const known = seen.get(item.appId);
      if (!known || (item.discountPercent > known.discountPercent)) seen.set(item.appId, { ...known, ...item, image: item.image ?? known?.image ?? null });
    }
  }
  return [...seen.values()];
}

const STRONG = 2;

/** How well an app fits the profile, and the library game it resembles most. */
export function judge(item: StoreItem, details: StoreDetails, profile: TasteProfile): Recommendation {
  const weight = new Map(profile.genres.map(genre => [genre.name, genre.weight]));
  const total = profile.genres.reduce((sum, genre) => sum + genre.weight, 0) || 1;
  const shared = details.genres.filter(genre => (weight.get(genre) ?? 0) > 0).sort((a, b) => (weight.get(b) ?? 0) - (weight.get(a) ?? 0));
  const muted = details.genres.some(genre => profile.genres.find(entry => entry.name === genre)?.adjusted === 'less');
  let score = shared.reduce((sum, genre) => sum + (weight.get(genre) ?? 0), 0) / total;
  let anchor: Recommendation['anchor'];
  let best = 0;
  for (const { seed, details: own } of profile.known) {
    const genres = details.genres.filter(genre => own.genres.includes(genre) && (weight.get(genre) ?? 0) > 0);
    const developer = details.developers.find(name => own.developers.includes(name)) ?? null;
    // Same studio, or at least two genres in common (one if the app names only one).
    const close = developer !== null || genres.length >= Math.min(STRONG, details.genres.length);
    const value = (developer ? 3 : 0) + genres.length * seed.weight;
    if (close && genres.length + (developer ? 1 : 0) > 0 && value > best) { best = value; anchor = { seed, genres, developer }; }
  }
  if (anchor) score += 0.15 + (anchor.developer ? 0.1 : 0);
  // Many Steam recommendations break ties; they never make a game fit.
  if (score > 0 && details.recommendations) score += Math.min(Math.log10(details.recommendations) / 100, 0.06);
  if (muted) score *= 0.3;
  const known = new Set(profile.genres.filter(genre => genre.weight > 0).map(genre => genre.name));
  return { item, details, score, shared, anchor, fresh: details.genres.filter(genre => !known.has(genre)) };
}

const isQuality = (details: StoreDetails) => (details.metacritic ?? 0) >= 75 || (details.recommendations ?? 0) >= 2000;

/**
 * The personal page from Steam's lists. Each app appears once in the cards; the chart is a ranked list and marks the
 * places recommended above instead of showing them again.
 */
export function planPersonal(featured: StoreFeatured, detailsOf: (appId: number) => StoreDetails | null | undefined, profile: TasteProfile,
  feedback: DiscoverFeedback, isOwned: (item: StoreItem) => boolean, isGiveaway: (item: StoreItem) => boolean = () => false): PersonalPlan {
  const hasTaste = profile.genres.some(genre => genre.weight > 0);
  const wished = new Set(feedback.wishlist.map(entry => entry.appId));
  const dismissed = new Set(feedback.dismissed);
  const interested = new Set(feedback.interested);
  const inList = (list: StoreItem[]) => new Set(list.map(item => item.appId));
  const releases = inList(featured.newReleases);
  const soon = inList(featured.comingSoon);
  const deals = inList(featured.specials);
  let pending = 0;
  const pool: Recommendation[] = [];
  for (const item of candidateItems(featured)) {
    if (dismissed.has(item.appId) || wished.has(item.appId) || profile.ownApps.has(item.appId) || isOwned(item)) continue;
    if (deals.has(item.appId) && isGiveaway(item)) continue;
    const details = detailsOf(item.appId);
    if (details === undefined) { pending += 1; continue; }
    if (!details) continue;
    const rec = judge(item, details, profile);
    // What the user marked as interesting comes first among equals.
    if (interested.has(item.appId)) rec.score += 0.2;
    pool.push(rec);
  }
  const used = new Set<number>();
  const take = (rec: Recommendation) => !used.has(rec.item.appId) && !!used.add(rec.item.appId);
  const byScore = (a: Recommendation, b: Recommendation) => b.score - a.score || a.item.name.localeCompare(b.item.name);
  // A fit shares a genre the user plays, or comes from the studio of one of their games.
  const fits = pool.filter(rec => hasTaste && rec.score > 0.12 && (rec.shared.length > 0 || !!rec.anchor?.developer)).sort(byScore);

  const top = fits.filter(rec => rec.anchor && !soon.has(rec.item.appId) && (rec.details.screenshots.length || rec.details.background)).slice(0, 4).filter(take);

  const groups = new Map<string, Recommendation[]>();
  for (const rec of fits) {
    // What is not out yet waits in "Erscheint bald", where its date is shown.
    if (used.has(rec.item.appId) || !rec.anchor || soon.has(rec.item.appId)) continue;
    const id = rec.anchor.seed.game.gameId;
    groups.set(id, [...groups.get(id) ?? [], rec]);
  }
  const anchors: AnchorShelf[] = [...groups.values()]
    .filter(items => items.length >= 2)
    .sort((a, b) => b[0].anchor!.seed.weight - a[0].anchor!.seed.weight)
    .slice(0, 3)
    .map(items => ({ seed: items[0].anchor!.seed, items: items.slice(0, 3).filter(take) }));

  const genre = fits.filter(rec => !used.has(rec.item.appId) && !soon.has(rec.item.appId)).slice(0, 8).filter(take);

  const topGenres = new Set(profile.genres.filter(entry => entry.share >= 0.06).map(entry => entry.name));
  const outside = !hasTaste ? [] : pool
    .filter(rec => !used.has(rec.item.appId) && rec.details.genres.length > 0 && !rec.details.genres.some(name => topGenres.has(name)) && isQuality(rec.details)
      && !rec.details.genres.some(name => feedback.less.includes(name)))
    .sort((a, b) => (b.details.recommendations ?? 0) - (a.details.recommendations ?? 0))
    .slice(0, 4).filter(take);

  // A chart place that is not recommended stays in the chart only; the chart is Steam's, not a second offer.
  const charted = inList(featured.topSellers.slice(0, 10));
  const rest = (ids: Set<number>) => pool.filter(rec => ids.has(rec.item.appId) && !used.has(rec.item.appId) && !charted.has(rec.item.appId)).sort(hasTaste ? byScore : () => 0).filter(take);
  const newReleases = rest(releases);
  const comingSoon = rest(soon);
  const dealRecs = rest(deals);
  const recommended = new Set([...top, ...anchors.flatMap(shelf => shelf.items), ...genre, ...outside].map(rec => rec.item.appId));
  return {
    top, anchors, genre, outside, newReleases, comingSoon, deals: dealRecs, pending,
    chart: featured.topSellers.slice(0, 10).map((item, index) => ({ item, rank: index + 1, forYou: recommended.has(item.appId) })),
  };
}
