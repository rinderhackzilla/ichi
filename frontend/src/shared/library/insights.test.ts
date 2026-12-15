import { describe, expect, it } from 'vitest';
import type { Friend } from '../ipc/api';
import { mockGame } from '../ipc/mock';
import { backlogEstimate, friendChanges, libraryStats, pickRandomGame } from './insights';

const NOW = Date.parse('2026-12-15T12:00:00Z');
const daysAgo = (days: number) => new Date(NOW - days * 86_400_000).toISOString();

describe('libraryStats', () => {
  const old = { addedAt: daysAgo(100) };
  const games = [
    mockGame({ ...old, gameId: 'a', platform: 'steam', playtimeMinutes: 600, lastPlayedAt: daysAgo(200), favorite: true }),
    mockGame({ gameId: 'b', platform: 'steam', playtimeMinutes: 60, lastPlayedAt: daysAgo(2), addedAt: daysAgo(5) }),
    mockGame({ ...old, gameId: 'c', platform: 'gog', installState: 'notInstalled', status: 'notInstalled' }),
    mockGame({ gameId: 't', isTechnical: true, playtimeMinutes: 999 }),
    mockGame({ gameId: 'h', hidden: true, playtimeMinutes: 999 }),
  ];
  const stats = libraryStats(games, NOW);

  it('counts only visible games', () => {
    expect(stats).toMatchObject({ games: 3, installed: 2, favorites: 1, totalMinutes: 660, neverPlayed: 1 });
  });
  it('groups playtime by platform, most played first', () => {
    expect(stats.platforms.map(p => [p.platform, p.games, p.minutes])).toEqual([['steam', 2, 660], ['gog', 1, 0]]);
  });
  it('ranks most played and finds forgotten and new games', () => {
    expect(stats.mostPlayed.map(g => g.gameId)).toEqual(['a', 'b']);
    expect(stats.forgotten.map(g => g.gameId)).toEqual(['a']);
    expect(stats.recentlyAdded.map(g => g.gameId)).toEqual(['b']);
  });
});

describe('pickRandomGame', () => {
  const games = [
    mockGame({ gameId: 'recent', lastPlayedAt: daysAgo(0) }),
    mockGame({ gameId: 'old', lastPlayedAt: daysAgo(365) }),
    mockGame({ gameId: 'running', status: 'running' }),
    mockGame({ gameId: 'missing', installState: 'notInstalled', status: 'notInstalled' }),
  ];
  it('picks only installed, ready games', () => {
    for (const roll of [0, 0.3, 0.6, 0.99]) expect(['recent', 'old']).toContain(pickRandomGame(games, () => roll, NOW)?.gameId);
  });
  it('weighs games not played for a while higher', () => {
    // weights: recent 1, old 1 + 365/30 ≈ 13.2; most rolls land on "old"
    expect(pickRandomGame(games, () => 0.5, NOW)?.gameId).toBe('old');
    expect(pickRandomGame(games, () => 0.01, NOW)?.gameId).toBe('recent');
  });
  it('can exclude the current game and returns null without candidates', () => {
    expect(pickRandomGame(games, () => 0.5, NOW, 'old')?.gameId).toBe('recent');
    expect(pickRandomGame([games[2], games[3]], () => 0.5, NOW)).toBeNull();
  });
  it('narrows the pick by suggestion mode and falls back to mixed', () => {
    const pool = [
      mockGame({ gameId: 'fresh', lastPlayedAt: null, playtimeMinutes: 0 }),
      mockGame({ gameId: 'yesterday', lastPlayedAt: daysAgo(1) }),
      mockGame({ gameId: 'dusty', lastPlayedAt: daysAgo(90) }),
    ];
    for (const roll of [0, 0.5, 0.99]) {
      expect(pickRandomGame(pool, () => roll, NOW, undefined, 'backlog')?.gameId).toBe('fresh');
      expect(pickRandomGame(pool, () => roll, NOW, undefined, 'forgotten')?.gameId).toBe('dusty');
    }
    // random: equal weights, so a roll in the middle third lands on the second game
    expect(pickRandomGame(pool, () => 0.5, NOW, undefined, 'random')?.gameId).toBe('yesterday');
    // no backlog left: falls back to every candidate
    expect(pickRandomGame(pool.slice(1), () => 0.01, NOW, undefined, 'backlog')?.gameId).toBe('yesterday');
  });
});

describe('friendChanges', () => {
  const friend = (id: string, presence: Friend['presence'], game: string | null = null): Friend =>
    ({ platform: 'steam', id, name: id, avatar: null, presence, game, libraryGameId: null, lastOnlineAt: null });

  it('reports friends who came online or started a game', () => {
    const before = [friend('a', 'offline'), friend('b', 'online'), friend('c', 'inGame', 'X'), friend('d', 'online')];
    const after = [friend('a', 'online'), friend('b', 'inGame', 'Y'), friend('c', 'inGame', 'X'), friend('d', 'offline'), friend('new', 'online')];
    expect(friendChanges(before, after).map(c => [c.friend.id, c.kind])).toEqual([['a', 'online'], ['b', 'startedGame']]);
  });
});

describe('HowLongToBeat times (ADR-0022)', () => {
  const games = [
    mockGame({ gameId: 'short', playtimeMinutes: 60 }),
    mockGame({ gameId: 'long', playtimeMinutes: 0 }),
    mockGame({ gameId: 'done', playtimeMinutes: 500 }),
    mockGame({ gameId: 'none' }),
  ];
  const lengths = new Map([['short', 300], ['long', 3000], ['done', 480]]);

  it('picks only short, unfinished games in the short mode and falls back without times', () => {
    for (const roll of [0, 0.5, 0.99]) expect(pickRandomGame(games, () => roll, NOW, undefined, 'short', lengths)?.gameId).toBe('short');
    expect(pickRandomGame(games, () => 0, NOW, 'short', 'short', lengths)).not.toBeNull();
  });

  it('adds up what is left of the noted main stories', () => {
    expect(backlogEstimate(games, lengths)).toEqual({ games: 2, minutes: 240 + 3000 });
    expect(backlogEstimate(games, new Map())).toEqual({ games: 0, minutes: 0 });
  });
});
