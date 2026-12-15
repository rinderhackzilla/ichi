// Library statistics, the random pick and friend changes (pure functions; the views live in desktop/).
import type { GameDto, Platform } from '../ipc/api';
import type { Friend } from '../ipc/api';

const DAY_MS = 86_400_000;

export interface PlatformShare {
  platform: Platform;
  games: number;
  installed: number;
  minutes: number;
}

export interface LibraryStats {
  games: number;
  installed: number;
  favorites: number;
  totalMinutes: number;
  /** Owned games without any recorded playtime ("Pile of Shame"). */
  neverPlayed: number;
  platforms: PlatformShare[];
  mostPlayed: GameDto[];
  /** Installed, played before, but not in the last `forgottenDays`. */
  forgotten: GameDto[];
  recentlyAdded: GameDto[];
}

const real = (games: GameDto[]) => games.filter(game => !game.isTechnical && !game.hidden);
const playedAt = (game: GameDto) => (game.lastPlayedAt ? Date.parse(game.lastPlayedAt) : 0);

export function libraryStats(all: GameDto[], now = Date.now(), forgottenDays = 90, addedDays = 30): LibraryStats {
  const games = real(all);
  const byPlatform = new Map<Platform, PlatformShare>();
  for (const game of games) {
    const share = byPlatform.get(game.platform) ?? { platform: game.platform, games: 0, installed: 0, minutes: 0 };
    share.games += 1;
    if (game.installState === 'installed') share.installed += 1;
    share.minutes += game.playtimeMinutes ?? 0;
    byPlatform.set(game.platform, share);
  }
  return {
    games: games.length,
    installed: games.filter(game => game.installState === 'installed').length,
    favorites: games.filter(game => game.favorite).length,
    totalMinutes: games.reduce((sum, game) => sum + (game.playtimeMinutes ?? 0), 0),
    neverPlayed: games.filter(game => !game.playtimeMinutes && !game.lastPlayedAt).length,
    platforms: [...byPlatform.values()].sort((a, b) => b.minutes - a.minutes || b.games - a.games),
    mostPlayed: games.filter(game => (game.playtimeMinutes ?? 0) > 0)
      .sort((a, b) => (b.playtimeMinutes ?? 0) - (a.playtimeMinutes ?? 0)).slice(0, 10),
    forgotten: games.filter(game => game.installState === 'installed' && game.lastPlayedAt && now - playedAt(game) > forgottenDays * DAY_MS)
      .sort((a, b) => playedAt(a) - playedAt(b)).slice(0, 8),
    recentlyAdded: games.filter(game => now - Date.parse(game.addedAt) <= addedDays * DAY_MS)
      .sort((a, b) => Date.parse(b.addedAt) - Date.parse(a.addedAt)).slice(0, 8),
  };
}

/** How "Überrasch mich" picks (inspired by the SuggestMe Decky plugin, BSD-3; idea only, no code). */
export type SuggestMode = 'mixed' | 'backlog' | 'forgotten' | 'random';

/**
 * "Überrasch mich": one game of the whole library, installed or not (Joe, 2026-12-16), that is not running, hidden or
 * missing its files. `random` returns [0, 1).
 * - mixed: every candidate, games not played for a while weigh more, so the pick does not keep landing on yesterday's game
 * - backlog: games never started or played for under an hour
 * - forgotten: games not played for 30 days or more
 * - random: every candidate with the same chance
 * When a mode finds nothing it falls back to mixed, so the button never comes back empty while games exist.
 */
export function pickRandomGame(all: GameDto[], random: () => number = Math.random, now = Date.now(), exclude?: string, mode: SuggestMode = 'mixed'): GameDto | null {
  const candidates = real(all).filter(game => !game.hidden && (game.status === 'ready' || game.status === 'notInstalled') && game.gameId !== exclude);
  if (candidates.length === 0) return null;
  const days = (game: GameDto) => game.lastPlayedAt ? (now - playedAt(game)) / DAY_MS : 365;
  const narrowed = mode === 'backlog' ? candidates.filter(game => !game.lastPlayedAt && (game.playtimeMinutes ?? 0) < 60)
    : mode === 'forgotten' ? candidates.filter(game => game.lastPlayedAt && days(game) >= FORGOTTEN_DAYS)
      : candidates;
  const pool = narrowed.length > 0 ? narrowed : candidates;
  const uniform = mode === 'random' || (mode === 'backlog' && narrowed.length > 0);
  const weights = pool.map(game => uniform ? 1 : 1 + Math.min(Math.max(days(game), 0), 365) / 30);
  let roll = random() * weights.reduce((sum, weight) => sum + weight, 0);
  for (let i = 0; i < pool.length; i += 1) {
    roll -= weights[i];
    if (roll < 0) return pool[i];
  }
  return pool[pool.length - 1];
}

const FORGOTTEN_DAYS = 30;

export interface FriendChange {
  friend: Friend;
  kind: 'online' | 'startedGame';
}

const friendKey = (friend: Friend) => `${friend.platform}:${friend.id}`;
const isOn = (friend: Friend) => friend.presence !== 'offline';

/** What changed between two refreshes worth a quiet note: someone came online or started a game. */
export function friendChanges(before: Friend[], after: Friend[]): FriendChange[] {
  const previous = new Map(before.map(friend => [friendKey(friend), friend]));
  const changes: FriendChange[] = [];
  for (const friend of after) {
    const old = previous.get(friendKey(friend));
    if (!old) continue; // new in the list: no news, e.g. after connecting an account
    if (friend.presence === 'inGame' && friend.game && (old.presence !== 'inGame' || old.game !== friend.game)) changes.push({ friend, kind: 'startedGame' });
    else if (isOn(friend) && !isOn(old)) changes.push({ friend, kind: 'online' });
  }
  return changes;
}
