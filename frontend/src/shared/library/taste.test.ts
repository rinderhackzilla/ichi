import { describe, expect, it } from 'vitest';
import type { StoreDetails, StoreFeatured, StoreItem } from '../ipc/api';
import { mockGame } from '../ipc/mock';
import { buildProfile, emptyFeedback, judge, planPersonal, tasteSeeds, type DiscoverFeedback } from './taste';

const item = (appId: number, name: string, over: Partial<StoreItem> = {}): StoreItem => ({
  appId, name, discountPercent: 0, originalPrice: 2000, finalPrice: 2000, currency: 'EUR', image: `https://example.invalid/${appId}.jpg`, ...over,
});
const details = (appId: number, name: string, genres: string[], over: Partial<StoreDetails> = {}): StoreDetails => ({
  appId, name, shortDescription: null, developers: ['Studio'], publishers: [], genres, features: [], releaseDate: null, comingSoon: false,
  metacritic: null, recommendations: null, headerImage: null, background: null, screenshots: [`https://example.invalid/${appId}-shot.jpg`],
  isFree: false, price: null, discountPercent: 0, originalPrice: null, finalPrice: null, currency: null, website: null, ...over,
});
const session = (gameId: string) => ({ gameId, startedAt: '2026-12-10T18:00:00Z', endedAt: '2026-12-10T19:00:00Z', durationMinutes: 60 }) as never;

describe('tasteSeeds', () => {
  it('weighs playtime, favourites, recent sessions and collections, and skips games without any signal', () => {
    const games = [
      mockGame({ gameId: 'long', displayTitle: 'Lang', playtimeMinutes: 60 * 63 }),
      mockGame({ gameId: 'fav', displayTitle: 'Liebling', favorite: true }),
      mockGame({ gameId: 'recent', displayTitle: 'Neulich', playtimeMinutes: 30 }),
      mockGame({ gameId: 'owned', displayTitle: 'Nur gekauft', playtimeMinutes: 10 }),
      mockGame({ gameId: 'hidden', displayTitle: 'Versteckt', playtimeMinutes: 6000, hidden: true }),
      mockGame({ gameId: 'tool', displayTitle: 'Werkzeug', playtimeMinutes: 6000, isTechnical: true }),
    ];
    const seeds = tasteSeeds(games, [session('recent'), session('recent'), session('fav')], [{ id: 'c', name: 'Mag ich', gameIds: ['fav'] }]);
    expect(seeds.map(seed => seed.game.gameId)).toEqual(['long', 'fav', 'recent']);
    expect(seeds[0].weight).toBeCloseTo(6);
    expect(seeds[1].reasons).toEqual(['favorite', 'recent', 'collection']);
    expect(seeds[2].sessions).toBe(2);
  });

  it('counts a title once when it is in the library on two platforms', () => {
    const seeds = tasteSeeds([
      mockGame({ gameId: 'a', displayTitle: 'Hades', playtimeMinutes: 600 }),
      mockGame({ gameId: 'b', displayTitle: 'HADES', platform: 'epic', playtimeMinutes: 6000 }),
    ], [], []);
    expect(seeds.map(seed => seed.game.gameId)).toEqual(['b']);
  });
});

describe('buildProfile and planPersonal', () => {
  const games = [
    mockGame({ gameId: 'hades', displayTitle: 'Hades', playtimeMinutes: 60 * 50, favorite: true }),
    mockGame({ gameId: 'farm', displayTitle: 'Hofleben', playtimeMinutes: 60 * 7 }),
    mockGame({ gameId: 'mystery', displayTitle: 'Ohne Store', playtimeMinutes: 60 * 3 }),
  ];
  const own: Record<string, StoreDetails | null> = {
    hades: details(1145360, 'Hades', ['Action', 'Indie', 'RPG'], { developers: ['Supergiant Games'] }),
    farm: details(413150, 'Hofleben', ['Simulation', 'Indie'], { developers: ['Kleinstudio'] }),
    mystery: null,
  };
  const seeds = tasteSeeds(games, [], []);
  const profileOf = (feedback: DiscoverFeedback = emptyFeedback) => buildProfile(seeds, seed => own[seed.game.gameId], feedback);

  const catalog: Record<number, StoreDetails> = {
    10: details(10, 'Zellen', ['Action', 'Indie']),
    11: details(11, 'Pyre', ['Adventure'], { developers: ['Supergiant Games'] }),
    12: details(12, 'Gartenjahr', ['Simulation', 'Indie']),
    13: details(13, 'Rennfieber', ['Racing', 'Sports'], { metacritic: 88 }),
    14: details(14, 'Langweilig', ['Racing']),
    15: details(15, 'Klingen', ['Action', 'RPG']),
    16: details(16, 'Bald Action', ['Action', 'Indie'], { comingSoon: true, screenshots: [] }),
    17: details(17, 'Gratis Indie', ['Indie', 'Action']),
  };
  const featured: StoreFeatured = {
    newReleases: [item(10, 'Zellen'), item(12, 'Gartenjahr'), item(15, 'Klingen')],
    specials: [item(17, 'Gratis Indie', { discountPercent: 100, finalPrice: 0 }), item(1145360, 'Hades', { discountPercent: 50 })],
    topSellers: [item(13, 'Rennfieber'), item(14, 'Langweilig'), item(11, 'Pyre')],
    comingSoon: [item(16, 'Bald Action')],
  };
  const plan = (feedback: DiscoverFeedback = emptyFeedback) =>
    planPersonal(featured, appId => catalog[appId] ?? null, profileOf(feedback), feedback, entry => entry.name === 'Hades', entry => entry.name === 'Gratis Indie');

  it('derives the genres from the Steam pages of the seed games and names the games without one', () => {
    const profile = profileOf();
    expect(profile.genres.map(genre => genre.name)).toEqual(['Indie', 'Action', 'RPG', 'Simulation']);
    expect(profile.genres[0].games).toEqual(['Hades', 'Hofleben']);
    expect(profile.genres.reduce((sum, genre) => sum + genre.share, 0)).toBeCloseTo(1);
    expect(profile.unknown.map(seed => seed.game.displayTitle)).toEqual(['Ohne Store']);
    expect(profile.ownApps.has(1145360)).toBe(true);
  });

  it('gives each recommendation a reason: a library game with shared genres or the same studio', () => {
    const profile = profileOf();
    expect(judge(item(11, 'Pyre'), catalog[11], profile).anchor).toMatchObject({ developer: 'Supergiant Games', seed: { game: { gameId: 'hades' } } });
    expect(judge(item(12, 'Gartenjahr'), catalog[12], profile).anchor?.seed.game.gameId).toBe('farm');
    expect(judge(item(14, 'Langweilig'), catalog[14], profile).shared).toEqual([]);
  });

  it('leaves out owned games, giveaways and what is coming soon from the stage, and keeps every app once', () => {
    const result = plan();
    const cards = [...result.top, ...result.anchors.flatMap(shelf => shelf.items), ...result.genre, ...result.outside, ...result.newReleases, ...result.comingSoon, ...result.deals];
    expect(new Set(cards.map(rec => rec.item.appId)).size).toBe(cards.length);
    expect(cards.map(rec => rec.item.name)).not.toContain('Hades');
    expect(cards.map(rec => rec.item.name)).not.toContain('Gratis Indie');
    expect(result.top.map(rec => rec.item.name)).not.toContain('Bald Action');
    expect(result.top.length).toBeGreaterThan(0);
    // Outside the usual genres only what Steam's own numbers rate well; the chart stays Steam's and marks what is recommended.
    expect(result.outside.map(rec => rec.item.name)).toEqual(['Rennfieber']);
    expect(result.chart.map(entry => [entry.rank, entry.item.name, entry.forYou])).toEqual([[1, 'Rennfieber', true], [2, 'Langweilig', false], [3, 'Pyre', true]]);
    expect(result.pending).toBe(0);
  });

  it('follows the answers: dismissed and wishlisted apps leave the cards, a muted genre leaves the taste', () => {
    const dismissed = plan({ ...emptyFeedback, dismissed: [10], wishlist: [{ appId: 12, name: 'Gartenjahr', image: null }] });
    const names = [...dismissed.top, ...dismissed.anchors.flatMap(shelf => shelf.items), ...dismissed.genre, ...dismissed.newReleases].map(rec => rec.item.name);
    expect(names).not.toContain('Zellen');
    expect(names).not.toContain('Gartenjahr');
    const muted = profileOf({ ...emptyFeedback, less: ['Simulation'] });
    expect(muted.genres.find(genre => genre.name === 'Simulation')).toMatchObject({ weight: 0, share: 0, adjusted: 'less' });
    const more = profileOf({ ...emptyFeedback, more: ['RPG'] });
    expect(more.genres.find(genre => genre.name === 'RPG')?.adjusted).toBe('more');
    expect(more.genres.find(genre => genre.name === 'RPG')!.weight).toBeGreaterThan(profileOf().genres.find(genre => genre.name === 'RPG')!.weight);
  });

  it('counts apps still waiting for their Steam page and recommends nothing without a taste', () => {
    const waiting = planPersonal(featured, appId => appId === 10 ? undefined : catalog[appId] ?? null, profileOf(), emptyFeedback, () => false);
    expect(waiting.pending).toBe(1);
    const cold = planPersonal(featured, appId => catalog[appId] ?? null, buildProfile([], () => null, emptyFeedback), emptyFeedback, () => false);
    expect([...cold.top, ...cold.genre, ...cold.outside]).toEqual([]);
    expect(cold.anchors).toEqual([]);
    expect(cold.newReleases.length).toBeGreaterThan(0);
  });
});
