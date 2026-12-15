// The only place that filters by isTechnical / hidden (ADR-0004).
import type { GameDto, UserPreferences } from '../ipc/api';

export type Mode = 'desktop' | 'fullscreen';

export interface VisibilitySettings {
  showTechnicalComponents: boolean;
  showHidden: boolean;
}

export const defaultVisibility: VisibilitySettings = { showTechnicalComponents: false, showHidden: false };

export function selectVisibleGames(games: GameDto[], settings: VisibilitySettings, mode: Mode, language = 'de'): GameDto[] {
  const technical = mode === 'desktop' && settings.showTechnicalComponents; // never in fullscreen (O-TC1)
  return games
    .filter((game) => (technical || !game.isTechnical) && (settings.showHidden || !game.hidden))
    .sort(byName(language));
}

/** Numbers for the "everything is filtered out" empty states (ES-3). */
export function countInvisible(games: GameDto[]) {
  return {
    technical: games.filter((game) => game.isTechnical).length,
    hidden: games.filter((game) => game.hidden && !game.isTechnical).length,
  };
}

export interface LibraryQuery {
  platforms: readonly GameDto['platform'][];
  installedOnly: boolean;
  favoritesOnly: boolean;
  sort: 'name' | 'lastPlayed';
  /** Only games of this collection (its ID); not part of the saved defaults. */
  collection?: string | null;
}

export const defaultLibraryQuery: LibraryQuery = { platforms: [], installedOnly: false, favoritesOnly: false, sort: 'name' };

export const preferredQuery = (preferences: UserPreferences): LibraryQuery => ({
  platforms: preferences.defaultPlatforms,
  installedOnly: preferences.installedOnly,
  favoritesOnly: preferences.favoritesOnly,
  sort: preferences.librarySort,
});

const byName = (language: string) => {
  const { compare } = new Intl.Collator(language);
  return (a: GameDto, b: GameDto) => compare(a.sortTitle, b.sortTitle) || a.gameId.localeCompare(b.gameId);
};
const lastPlayed = (game: GameDto) => {
  const stamp = game.lastPlayedAt === null ? NaN : Date.parse(game.lastPlayedAt);
  return Number.isFinite(stamp) ? stamp : -Infinity;
};
const byLastPlayed = (language: string) => {
  const compareTitle = byName(language);
  return (a: GameDto, b: GameDto) => lastPlayed(b) - lastPlayed(a) || compareTitle(a, b);
};

export const isInstalled = (game: GameDto) =>
  game.installState === 'installed' && game.status !== 'notInstalled' && game.status !== 'missing';

export function queryLibrary(games: GameDto[], query: LibraryQuery, language = 'de', collections: readonly { id: string; gameIds: readonly string[] }[] = []): GameDto[] {
  const members = query.collection ? new Set(collections.find(collection => collection.id === query.collection)?.gameIds ?? []) : null;
  return games.filter(game =>
    (!members || members.has(game.gameId)) &&
    (!query.platforms.length || query.platforms.includes(game.platform)) &&
    (!query.installedOnly || isInstalled(game)) &&
    (!query.favoritesOnly || game.favorite),
  ).sort(query.sort === 'lastPlayed' ? byLastPlayed(language) : byName(language));
}

// The library DTO exposes a local UUID, so Steam software is identified by its title.
const canFeature = (game: GameDto) =>
  !game.isTechnical && !(game.platform === 'steam' && game.displayTitle.trim().toLowerCase() === 'wallpaper engine');

export function featuredGame(games: GameDto[], language = 'de'): GameDto | undefined {
  const candidates = games.filter(canFeature).sort(byLastPlayed(language));
  const installed = candidates.filter(isInstalled);
  return installed.find(game => Number.isFinite(lastPlayed(game)))
    ?? installed.find(game => game.heroId)
    ?? installed.find(game => game.coverId)
    ?? installed[0]
    ?? candidates.find(game => game.heroId)
    ?? candidates.find(game => game.coverId)
    ?? candidates[0];
}

export function recentGames(games: GameDto[], limit = 12, language = 'de'): GameDto[] {
  return games.filter(game => canFeature(game) && isInstalled(game) && Number.isFinite(lastPlayed(game))).sort(byLastPlayed(language)).slice(0, limit);
}

/** "Weiterspielen" and the Home shelf "Alle Spiele" never list games that are not installed (O-NI1, O-NI2). The library itself does. */
export const isNotInstalled = (game: GameDto) => game.status === 'notInstalled';

export function homeGames(games: GameDto[], settings: VisibilitySettings = defaultVisibility, continuePlayingLimit = 12, language = 'de') {
  const compareTitle = byName(language);
  const allGames = selectVisibleGames(games, settings, 'fullscreen', language)
    .filter((game) => !isNotInstalled(game))
    .sort((a, b) => Date.parse(b.addedAt) - Date.parse(a.addedAt) || compareTitle(a, b));

  return { allGames, continuePlaying: recentGames(allGames, continuePlayingLimit, language), favorites: allGames.filter(game => game.favorite).sort(compareTitle) };
}

/** A title reduced for matching the same game across platforms: case, accents, ™/®, punctuation and spacing ignored. */
export function titleKey(title: string): string {
  return title.replace(/[™®©]/g, '').normalize('NFKD').replace(/[\u0300-\u036f]/g, '').toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
}

/** The same game from other platforms in the library (same title after `titleKey`), installed ones first. */
export function otherVersions(game: GameDto, games: GameDto[]): GameDto[] {
  if (game.isTechnical) return [];
  const key = titleKey(game.displayTitle);
  if (!key) return [];
  return games
    .filter(other => other.gameId !== game.gameId && other.platform !== game.platform && !other.isTechnical && titleKey(other.displayTitle) === key)
    .sort((a, b) => Number(b.installState === 'installed') - Number(a.installState === 'installed') || a.platform.localeCompare(b.platform));
}
