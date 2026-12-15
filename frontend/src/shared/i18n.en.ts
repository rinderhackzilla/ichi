import type { ui, sources, onboarding, status } from './i18n';
import type { AppStatusDto } from './ipc/api';

const count = (n: number, singular: string, plural: string) => `${n} ${n === 1 ? singular : plural}`;
const games = (n: number) => count(n, 'game', 'games');

export const english = {
  ui: {
    home: 'Home', favorites: 'Favorites', favorite: 'Favorite', favoriteSaveFailed: 'Could not save your favorite.',
    sortBy: 'Sort by', sortName: 'Name', platforms: 'Platforms', fullscreen: 'Fullscreen', toDesktop: 'Back to desktop',
    allGames: 'All games', continuePlaying: 'Continue playing', recentlyPlayed: 'Recently played', homeEmpty: 'No games', homeSetup: 'Set up your games on the desktop.',
    play: 'Play', launching: 'Starting …', switchToGame: 'Switch to game', retry: 'Try again', running: 'Running',
    unavailable: 'Unavailable', launchFailed: 'Could not start', details: 'Details',
    waitingFor: (launcher) => launcher ? `Waiting for ${launcher} …` : 'Waiting for the game …',
    launcherMissing: (launcher) => `${launcher} was not found.`,
    installIn: (launcher) => `Install in ${launcher}`,
    installHint: (launcher) => `Not installed. ICHI opens the game's page in ${launcher}, where you install it.`,
    installPageMissing: (launcher) => `ICHI doesn't know a page for this game in ${launcher}. You'll find it in your library there.`,
    installPageFailed: (launcher) => `Could not open ${launcher}.`,
    technicalHint: (source) => `This is a technical component managed by ${source}. It cannot be launched as a game.`,
    selectGame: 'Select a game.', playtime: 'Playtime', noPlaytime: 'No playtime yet', lastPlayed: 'Last played',
    played: (duration) => `Played: ${duration}`, playedTitled: (title, duration) => `${title}: played ${duration}`,
    moreGames: (n) => `and ${n} more`, errorCode: (code) => `Error code: ${code}`, timeLimit: (seconds) => `Time limit: ${seconds} s`,
    close: 'Close', announceStarting: (title) => `${title} is starting.`, announceRunning: (title) => `${title} is running.`,
    announceFailed: (title) => `Could not launch ${title}.`, announceEnded: (title, duration) => `${title} closed. Played: ${duration}.`,
  } satisfies typeof ui,
  sources: {
    title: 'Sources', navBadge: 'A source needs attention', load: 'Could not load sources.', groupAdded: 'Added', groupFound: 'Found on this PC',
    groupOthers: 'Other platforms', groupManual: 'Manual', add: 'Add', addOther: 'Add …', notNow: 'Not now', detect: 'Detect installed games',
    folder: (path, manual) => `Folder: ${path} · ${manual ? 'chosen by you' : 'detected automatically'}`,
    scanning: 'Scanning …', lastScan: (ago) => `Last scanned ${ago}`, off: 'Off', rescan: 'Scan again', changeFolder: 'Change folder …',
    useDetected: 'Use detected folder', remove: 'Remove …', removeConfirm: 'Remove', more: (name) => `More actions for ${name}`, games,
    technical: (n) => `+ ${count(n, 'technical component', 'technical components')} (hidden)`, showManual: 'Show in library',
    notFound: (name) => `${name} was not found in the selected folder.`,
    invalidFolder: (name) => `${name} was not found here. Choose the folder where ${name} is installed.`,
    addFailed: (name) => `Could not add ${name}.`, actionFailed: (name) => `Something went wrong with ${name}.`,
    notConfigured: (name) => `Add or enable ${name} as a source first.`,
    added: (name: string, n?: number) => `${name} added${n === undefined ? '' : ` · ${games(n)}`}`,
    hiding: (name) => `${name} games are hidden. Your data was kept.`, undo: 'Undo',
    removed: (name) => `${name} was removed. Your data was kept.`, removeTitle: (name) => `Remove ${name}?`,
    removeText: (name, n) => `ICHI will stop scanning ${name} and hide ${n === 0 ? 'its games' : games(n)}. Your installed games, playtime and artwork will be there when you add ${name} again.`,
    cancel: 'Cancel', openSources: 'Open sources', retry: 'Try again',
  } satisfies typeof sources,
  onboarding: {
    title: 'Welcome to ICHI', text: 'Add the platforms whose games you want in ICHI. Your data stays on this PC.', found: 'Found on this PC',
    added: (n) => n === null ? 'Added' : `Added · ${games(n)}`,
    other: 'Add another platform …', next: 'Continue to library', saveFailed: 'Could not complete setup. Try again.',
  } satisfies typeof onboarding,
  status: {
    installed: 'Installed', filterEmpty: 'No games match these filters.', clearFilters: 'Clear filters', notInstalled: 'Not installed',
    notInstalledHint: (source) => `Install this game through ${source}.`,
  } satisfies typeof status,
  missingText: 'Installation not found', readOnlyTitle: 'Read-only mode',
  adapterErrorText(source: string, code: string | null) {
    switch (code) {
      case 'LIBRARYFOLDERS_MISSING': return 'The Steam library list is missing. Open Steam to recreate it, then restart ICHI.';
      case 'LIBRARYFOLDERS_INVALID': return 'The Steam library list is unreadable. Open Steam to recreate it, then restart ICHI.';
      case 'ADAPTER_UNAVAILABLE': return `${source} is unavailable.`;
      case 'SCAN_TIMEOUT': return `${source} did not respond in time.`;
      case 'INTERNAL': return `${source}: an internal error occurred while scanning.`;
      default: return `${source}: unknown error (${code ?? 'no error code'}).`;
    }
  },
  readOnlyText(reason: AppStatusDto['dbReadOnlyReason']) {
    switch (reason) {
      case 'BACKUP_FAILED': return 'ICHI could not back up the database before updating it. Changes and playtime cannot be saved until the next successful start. Check your free disk space and restart ICHI.';
      case 'DB_NEWER_VERSION': return 'This database belongs to a newer version of ICHI. Changes and playtime cannot be saved. Install the newer version to resume.';
      default: return `ICHI can only read the database. Changes will not be saved (${reason ?? 'no error code'}).`;
    }
  },
};
