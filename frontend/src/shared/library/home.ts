// "Stille Bühne" Home (docs/design/concepts/home, 2026-12-20): what the desktop Start and the Big Picture Home show
// below the stage. Pure functions over data ICHI already has: the library (GameDto), ICHI's own sessions
// (play_history), the Steam Store pages of library games (steam_store_details) and the wishlists. Nothing here
// invents a fact; a block without data is left out by the page.
import type { GameDto, PlaySession, StoreDetails } from '../ipc/api';
import { dailyMinutes } from './history';
import { isInstalled, isUnplayed, titleKey } from './select';
import type { TasteSeed } from './taste';

const DAY_MS = 86_400_000;
const time = (iso: string | null | undefined) => {
  const value = iso ? Date.parse(iso) : NaN;
  return Number.isFinite(value) ? value : -Infinity;
};
const real = (game: GameDto) => !game.isTechnical && !game.hidden;

/**
 * "Bereit zum Spielen": only installed games, the last played first, then the rest by name; the stage's game is
 * not repeated. `total` counts every installed game for the link to the library.
 */
export function readyToPlay(games: GameDto[], excludeId: string | null | undefined, limit: number, language = 'de') {
  const { compare } = new Intl.Collator(language);
  const installed = games.filter(game => real(game) && isInstalled(game));
  const list = installed
    .filter(game => game.gameId !== excludeId)
    .sort((a, b) => time(b.lastPlayedAt) - time(a.lastPlayedAt) || compare(a.sortTitle, b.sortTitle));
  return { games: list.slice(0, limit), total: installed.length };
}

/**
 * Candidates for "Für dich": games the user owns but never started (no playtime, no session). Installed ones come
 * first (one click to play), then the newest in the library. Games whose files are missing are left out.
 */
export function unplayedGames(games: GameDto[], excludeId: string | null | undefined, limit: number): GameDto[] {
  const seen = new Set<string>();
  return games
    .filter(game => real(game) && isUnplayed(game) && game.gameId !== excludeId && game.status !== 'missing' && game.installState !== 'missing')
    .sort((a, b) => Number(isInstalled(b)) - Number(isInstalled(a)) || time(b.addedAt) - time(a.addedAt) || a.gameId.localeCompare(b.gameId))
    // The same title on two platforms is one suggestion.
    .filter(game => {
      const key = titleKey(game.displayTitle);
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    })
    .slice(0, limit);
}

export interface ForYouReason {
  /** The played game it resembles, with what they share; absent when there is no such game. */
  anchor?: { seed: TasteSeed; genres: string[]; developer: string | null };
}
export interface ForYouPick { game: GameDto; details: StoreDetails | null; reason: ForYouReason; score: number }

/**
 * Orders the unplayed games by how much they resemble the games the user plays (shared Steam genres weighted by how
 * much those games are played, the same studio counts more). Without Store pages the order stays as given and no
 * pick claims a resemblance.
 */
export function rankForYou(candidates: GameDto[], seeds: TasteSeed[], detailsOf: (gameId: string) => StoreDetails | null | undefined): ForYouPick[] {
  const known = seeds.flatMap(seed => {
    const details = detailsOf(seed.game.gameId);
    return details ? [{ seed, details }] : [];
  });
  const picks = candidates.map((game, index): ForYouPick => {
    const details = detailsOf(game.gameId) ?? null;
    let best: ForYouReason['anchor'];
    let bestValue = 0;
    if (details) {
      for (const { seed, details: own } of known) {
        if (titleKey(seed.game.displayTitle) === titleKey(game.displayTitle)) continue;
        const genres = details.genres.filter(genre => own.genres.includes(genre));
        const developer = details.developers.find(name => own.developers.includes(name)) ?? null;
        // Same studio, or at least two genres in common (one if the game names only one).
        if (!developer && genres.length < Math.min(2, Math.max(details.genres.length, 1))) continue;
        const value = (developer ? 3 : 0) + genres.length * seed.weight;
        if (value > bestValue) { bestValue = value; best = { seed, genres, developer }; }
      }
    }
    // Ties keep the given order (installed first, newest).
    return { game, details, reason: best ? { anchor: best } : {}, score: bestValue - index * 1e-6 };
  });
  return picks.sort((a, b) => b.score - a.score);
}

export interface WeekSummary {
  /** Minutes on each of the last 7 local days, oldest first, today last. */
  days: { day: string; minutes: number }[];
  minutes: number;
  games: number;
  /** Minutes in the 7 days before. */
  previous: number;
}

/** ICHI's sessions of the last 14 days as "Letzte 7 Tage"; `null` when there is no session at all in that time. */
export function weekSummary(sessions: PlaySession[], now: Date): WeekSummary | null {
  const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 6).getTime();
  const before = start - 7 * DAY_MS;
  const recent = sessions.filter(session => time(session.startedAt) >= start);
  const older = sessions.filter(session => time(session.startedAt) >= before && time(session.startedAt) < start);
  if (!recent.length && !older.length) return null;
  return {
    days: dailyMinutes(recent, 7, now),
    minutes: recent.reduce((sum, session) => sum + session.minutes, 0),
    games: new Set(recent.map(session => session.gameId)).size,
    previous: older.reduce((sum, session) => sum + session.minutes, 0),
  };
}

/**
 * Games ICHI stored in the last `days` days. On a fresh library every game is new, which says nothing; so the note
 * only counts when the new games are less than half of the library.
 */
export function newGames(games: GameDto[], now = Date.now(), days = 7): GameDto[] {
  const visible = games.filter(real);
  const fresh = visible.filter(game => now - time(game.addedAt) <= days * DAY_MS).sort((a, b) => time(b.addedAt) - time(a.addedAt));
  return fresh.length > 0 && fresh.length * 2 < visible.length ? fresh : [];
}

/** Installed games whose files ICHI no longer finds. */
export const missingGames = (games: GameDto[]) => games.filter(game => real(game) && (game.installState === 'missing' || game.status === 'missing'));
