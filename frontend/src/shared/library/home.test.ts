import { expect, it } from 'vitest';
import type { StoreDetails } from '../ipc/api';
import { mockGame } from '../ipc/mock';
import { missingGames, newGames, rankForYou, readyToPlay, unplayedGames, weekSummary } from './home';
import type { TasteSeed } from './taste';

const details = (genres: string[], developers: string[] = []): StoreDetails => ({
  appId: 1, name: '', shortDescription: null, developers, publishers: [], genres, features: [], releaseDate: null, comingSoon: false,
  metacritic: null, recommendations: null, headerImage: null, background: null, screenshots: [], isFree: false, price: null, discountPercent: 0, originalPrice: null, finalPrice: null, currency: null, website: null,
});

it('lists only installed games as ready to play, the last played first, without the stage game', () => {
  const games = [
    mockGame({ gameId: 'a', displayTitle: 'Alpha', sortTitle: 'alpha' }),
    mockGame({ gameId: 'b', displayTitle: 'Beta', sortTitle: 'beta', lastPlayedAt: '2026-12-01T10:00:00Z' }),
    mockGame({ gameId: 'c', displayTitle: 'Gamma', sortTitle: 'gamma', lastPlayedAt: '2026-12-09T10:00:00Z' }),
    mockGame({ gameId: 'd', displayTitle: 'Delta', status: 'notInstalled' }),
    mockGame({ gameId: 'e', displayTitle: 'Redist', isTechnical: true }),
  ];
  const ready = readyToPlay(games, 'c', 8);
  expect(ready.games.map(game => game.gameId)).toEqual(['b', 'a']);
  expect(ready.total).toBe(3);
});

it('suggests owned games never started, installed first, one per title, never missing ones', () => {
  const games = [
    mockGame({ gameId: 'played', playtimeMinutes: 30 }),
    mockGame({ gameId: 'owned', displayTitle: 'Owned', status: 'notInstalled', addedAt: '2026-12-12T10:00:00Z' }),
    mockGame({ gameId: 'ready', displayTitle: 'Ready', addedAt: '2026-12-01T10:00:00Z' }),
    mockGame({ gameId: 'twin', displayTitle: 'Ready', platform: 'epic', addedAt: '2026-11-01T10:00:00Z' }),
    mockGame({ gameId: 'gone', displayTitle: 'Gone', installState: 'missing', status: 'missing' }),
  ];
  expect(unplayedGames(games, null, 10).map(game => game.gameId)).toEqual(['ready', 'owned']);
});

it('ranks a suggestion by what it shares with the games the user plays, and claims nothing without store pages', () => {
  const played = mockGame({ gameId: 'played', displayTitle: 'Lorelei', playtimeMinutes: 1080 });
  const seed: TasteSeed = { game: played, weight: 4, reasons: ['playtime'], sessions: 0 };
  const plain = mockGame({ gameId: 'plain', displayTitle: 'Plain' });
  const alike = mockGame({ gameId: 'alike', displayTitle: 'Alike' });
  const pages: Record<string, StoreDetails> = {
    played: details(['Adventure', 'Indie']), plain: details(['Sports']), alike: details(['Adventure', 'Indie', 'Puzzle']),
  };
  const ranked = rankForYou([plain, alike], [seed], id => pages[id]);
  expect(ranked.map(pick => pick.game.gameId)).toEqual(['alike', 'plain']);
  expect(ranked[0].reason.anchor?.genres).toEqual(['Adventure', 'Indie']);
  expect(ranked[1].reason.anchor).toBeUndefined();
  const blind = rankForYou([plain, alike], [seed], () => null);
  expect(blind.map(pick => pick.game.gameId)).toEqual(['plain', 'alike']);
  expect(blind.every(pick => !pick.reason.anchor)).toBe(true);
});

it('sums the last 7 days of ICHI sessions and compares them with the 7 days before', () => {
  const now = new Date(2026, 11, 20, 18, 0);
  const at = (daysAgo: number) => new Date(2026, 11, 20 - daysAgo, 20, 0).toISOString();
  const week = weekSummary([
    { gameId: 'a', startedAt: at(0), endedAt: null, minutes: 90 },
    { gameId: 'b', startedAt: at(3), endedAt: null, minutes: 30 },
    { gameId: 'a', startedAt: at(9), endedAt: null, minutes: 60 },
  ], now)!;
  expect(week.minutes).toBe(120);
  expect(week.games).toBe(2);
  expect(week.previous).toBe(60);
  expect(week.days).toHaveLength(7);
  expect(week.days.at(-1)?.minutes).toBe(90);
  expect(weekSummary([], now)).toBeNull();
});

it('only calls games new when they are a part of the library, and finds missing installations', () => {
  const now = Date.parse('2026-12-20T12:00:00Z');
  const old = Array.from({ length: 4 }, (_, i) => mockGame({ gameId: `old-${i}`, addedAt: '2026-10-01T10:00:00Z' }));
  const fresh = mockGame({ gameId: 'fresh', addedAt: '2026-12-18T10:00:00Z' });
  expect(newGames([...old, fresh], now).map(game => game.gameId)).toEqual(['fresh']);
  // A library synced today is all new, which says nothing.
  expect(newGames([fresh, mockGame({ gameId: 'fresh-2', addedAt: '2026-12-19T10:00:00Z' })], now)).toEqual([]);
  expect(missingGames([mockGame({ gameId: 'm', installState: 'missing' }), fresh]).map(game => game.gameId)).toEqual(['m']);
});
