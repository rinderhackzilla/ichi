import { useMemo } from 'react';
import type { AppStatusDto, GameDto, Platform, SourcePlatform } from './ipc/api';
import { useLanguage, type Language } from './locale';
import { english } from './i18n.en';

// sources-and-manual-games.md §1: "Manuell" (not "Lokal") for platform = 'local'; no vendor logos (O-SM3).
export const platformName: Record<SourcePlatform, string> = { steam: 'Steam', epic: 'Epic Games', gog: 'GOG', ubisoft: 'Ubisoft Connect', battlenet: 'Battle.net', ea: 'EA app' };
export const sourceName: Record<Platform | SourcePlatform, string> = { ...platformName, local: 'Manuell' };

/** Complete message for an adapter error; the only place with these texts. */
export function adapterErrorText(source: string, code: string | null, lang: Lang = 'de'): string {
  if (lang === 'en') return english.adapterErrorText(source, code);
  switch (code) {
    // The second sentence of both is an unverified CD assumption and may be dropped.
    case 'LIBRARYFOLDERS_MISSING':
      return 'Die Steam-Bibliotheksliste fehlt. Starte Steam einmal, damit sie neu angelegt wird, und danach ICHI.';
    case 'LIBRARYFOLDERS_INVALID':
      return 'Die Steam-Bibliotheksliste ist beschädigt oder nicht lesbar. Starte Steam einmal, damit sie neu geschrieben wird, und danach ICHI.';
    case 'ADAPTER_UNAVAILABLE':
      return `${source} ist nicht verfügbar.`;
    case 'SCAN_TIMEOUT':
      return `${source} hat nicht rechtzeitig geantwortet.`;
    case 'INTERNAL':
      return `${source}: Interner Fehler beim Einlesen.`;
    default:
      return `${source}: Unbekannter Fehler (${code ?? 'ohne Code'}).`;
  }
}

// The DTO carries no install path, so creative-foundation.md §7.1 applies without ": {Pfad}".
export const missingText = 'Installation nicht gefunden';

// ES-10 (empty-states.md §3.7). The disk space advice is a CD assumption.
export const readOnlyTitle = 'Nur-Lese-Modus';

export function readOnlyText(reason: AppStatusDto['dbReadOnlyReason'], lang: Lang = 'de'): string {
  if (lang === 'en') return english.readOnlyText(reason);
  switch (reason) {
    case 'BACKUP_FAILED':
      return 'ICHI konnte vor einem Update der Datenbank keine Sicherung anlegen und hat deshalb nichts verändert. Bis zum nächsten erfolgreichen Start werden keine Änderungen gespeichert, auch keine Spielzeit. Prüfe, ob auf dem Laufwerk genug Speicherplatz frei ist, und starte ICHI neu.';
    case 'DB_NEWER_VERSION':
      return 'Deine Daten stammen von einer neueren ICHI-Version. Damit sie nicht beschädigt werden, öffnet diese Version sie nur zum Lesen und speichert keine Änderungen, auch keine Spielzeit. Installiere die neuere Version, um normal weiterzuarbeiten.';
    default:
      return `ICHI kann die Datenbank nur lesen. Änderungen werden nicht gespeichert (${reason ?? 'ohne Code'}).`;
  }
}

// Launch and sessions (launch-states.md, creative-foundation.md §7.1). DE is CD wording, EN is a plain translation.
export type Lang = Language;

const messages = {
  de: {
    LAUNCH_TIMEOUT: (launcher: string | null) => `Kein Spielprozess gefunden.${launcher ? ` ${launcher} arbeitet eventuell noch.` : ''}`,
    LAUNCHER_NOT_FOUND: (launcher: string | null) => `${launcher ?? 'Der Launcher'} wurde nicht gefunden. Ist er installiert?`,
    URI_HANDLER_FAILED: (launcher: string | null) => `${launcher ?? 'Der Launcher'} konnte nicht geöffnet werden.`,
    INTERNAL: () => 'Beim Start ist ein interner Fehler aufgetreten.',
    FALLBACK: () => 'Das Spiel konnte nicht gestartet werden.',
    FOCUS_WINDOW_FAILED: 'Das Spielfenster konnte nicht nach vorn geholt werden. Wechsle über die Taskleiste oder mit Alt+Tab zum Spiel.',
    GAME_BUSY: 'Nicht möglich, solange das Spiel startet oder läuft.',
    SOURCE_NOT_CONFIGURED: (launcher: string | null) => launcher ? `Füge ${launcher} unter Quellen hinzu oder aktiviere die Quelle.` : 'Füge die Quelle hinzu oder aktiviere sie.',
    // EXE_NOT_FOUND without ": {path}": the error carries no path (like missingText).
    EXE_NOT_FOUND: () => 'Die Spieldatei wurde nicht gefunden.',
    SPAWN_FAILED: () => 'Das Spiel konnte nicht gestartet werden.',
    NOT_FOUND: () => 'Installation nicht gefunden.',
    NOT_INSTALLED: () => 'Das Spiel ist nicht installiert.',
  },
  en: {
    LAUNCH_TIMEOUT: (launcher: string | null) => `No game process found.${launcher ? ` ${launcher} may still be working.` : ''}`,
    LAUNCHER_NOT_FOUND: (launcher: string | null) => `${launcher ?? 'The launcher'} was not found. Is it installed?`,
    URI_HANDLER_FAILED: (launcher: string | null) => `${launcher ?? 'The launcher'} could not be opened.`,
    INTERNAL: () => 'An internal error occurred while starting.',
    FALLBACK: () => 'The game could not be started.',
    FOCUS_WINDOW_FAILED: 'The game window could not be brought to the front. Switch to the game via the taskbar or with Alt+Tab.',
    GAME_BUSY: 'Not possible while the game is starting or running.',
    SOURCE_NOT_CONFIGURED: (launcher: string | null) => launcher ? `Add or enable ${launcher} under Sources.` : 'Add or enable the source.',
    EXE_NOT_FOUND: () => 'The game file was not found.',
    SPAWN_FAILED: () => 'The game could not be started.',
    NOT_FOUND: () => 'Installation not found.',
    NOT_INSTALLED: () => 'The game is not installed.',
  },
};

/** Text for a start error; `launcher` is null for local games. LAUNCH_NOT_SUPPORTED has no text (never offered, only logged). */
export function launchErrorText(code: string | null, launcher: string | null, lang: Lang = 'de'): string {
  const m = messages[lang];
  switch (code) {
    case 'LAUNCH_TIMEOUT':
    case 'LAUNCHER_NOT_FOUND':
    case 'URI_HANDLER_FAILED':
    case 'SOURCE_NOT_CONFIGURED':
      return m[code](launcher);
    case 'INTERNAL':
    case 'EXE_NOT_FOUND':
    case 'SPAWN_FAILED':
    case 'NOT_FOUND':
    case 'NOT_INSTALLED':
      return m[code]();
    default:
      return m.FALLBACK();
  }
}

export const focusFailedText = (lang: Lang = 'de') => messages[lang].FOCUS_WINDOW_FAILED;
export const busyText = (lang: Lang = 'de') => messages[lang].GAME_BUSY;

export const ui = {
  home: 'Home',
  favorites: 'Favoriten',
  favorite: 'Favorit',
  favoriteSaveFailed: 'Favorit konnte nicht gespeichert werden.',
  sortBy: 'Sortieren nach',
  sortName: 'Name',
  platforms: 'Plattformen',
  fullscreen: 'Fullscreen',
  toDesktop: 'Zum Desktop',
  allGames: 'Alle Spiele',
  continuePlaying: 'Weiterspielen',
  recentlyPlayed: 'Zuletzt gespielt',
  homeEmpty: 'Keine Spiele',
  homeSetup: 'Richte deine Spiele am Desktop ein.',
  play: 'Spielen',
  launching: 'Startet …',
  switchToGame: 'Zum Spiel wechseln',
  retry: 'Erneut versuchen',
  running: 'Läuft',
  unavailable: 'Nicht verfügbar',
  launchFailed: 'Start fehlgeschlagen',
  details: 'Details',
  waitingFor: (launcher: string | null) => (launcher ? `Warte auf ${launcher} …` : 'Warte auf das Spiel …'),
  launcherMissing: (launcher: string) => `${launcher} wurde nicht gefunden.`,
  installIn: (launcher: string) => `In ${launcher} installieren`,
  installHint: (launcher: string) => `Nicht installiert. ICHI öffnet die Seite des Spiels in ${launcher}, dort installierst du es.`,
  installPageMissing: (launcher: string) => `ICHI kennt für dieses Spiel keine Seite in ${launcher}. Du findest es dort in deiner Bibliothek.`,
  installPageFailed: (launcher: string) => `${launcher} konnte nicht geöffnet werden.`,
  technicalHint: (source: string) => `Technische Komponente von ${source}. Sie wird von ${source} verwaltet und nicht als Spiel gestartet.`,
  selectGame: 'Wähle ein Spiel aus.',
  playtime: 'Spielzeit',
  noPlaytime: 'Noch keine erfasst',
  lastPlayed: 'Zuletzt gespielt',
  played: (duration: string) => `Gespielt: ${duration}`,
  playedTitled: (title: string, duration: string) => `${title}: Gespielt: ${duration}`,
  moreGames: (n: number) => `und ${n} weitere`,
  errorCode: (code: string) => `Fehlercode: ${code}`,
  timeLimit: (seconds: number) => `Zeitlimit: ${seconds} s`,
  close: 'Schließen',
  // status region for screen readers
  announceStarting: (title: string) => `${title} startet.`,
  announceRunning: (title: string) => `${title} läuft.`,
  announceFailed: (title: string) => `${title} konnte nicht gestartet werden.`,
  announceEnded: (title: string, duration: string) => `${title} wurde beendet. Gespielt: ${duration}.`,
};

/** "43 min", "1 h 12 min", "2 h" for whole hours; "< 1 min" for a rounded-down 0 (empty-states.md §4.2). */
export function formatDuration(minutes: number): string {
  if (minutes < 1) return '< 1 min';
  if (minutes < 60) return `${minutes} min`;
  const rest = minutes % 60;
  return rest === 0 ? `${minutes / 60} h` : `${Math.floor(minutes / 60)} h ${rest} min`;
}

export const formatClock = (iso: string, lang: Lang = 'de') => new Date(iso).toLocaleTimeString(lang, { hour: '2-digit', minute: '2-digit' });
export const formatDateTime = (iso: string, lang: Lang = 'de') =>
  new Date(iso).toLocaleString(lang, { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' });

/** "vor 2 Tagen" (empty-states.md §3.4: "zuletzt eingelesen vor 2 Tagen"). */
export function formatAgo(iso: string, now = Date.now(), lang: Lang = 'de'): string {
  const seconds = Math.max(0, (now - Date.parse(iso)) / 1000);
  const rtf = new Intl.RelativeTimeFormat(lang, { numeric: 'auto' });
  if (seconds < 60) return lang === 'de' ? 'gerade eben' : 'just now';
  if (seconds < 3600) return rtf.format(-Math.floor(seconds / 60), 'minute');
  if (seconds < 86_400) return rtf.format(-Math.floor(seconds / 3600), 'hour');
  return rtf.format(-Math.floor(seconds / 86_400), 'day');
}

/** Playtime with its source (empty-states.md §4.2, ADR-0016). A platform value of 0 is a real value: "0 Min". */
export function playtimeText(game: Pick<GameDto, 'playtimeMinutes' | 'playtimeSource' | 'playtimePlatform'>, lang: Lang = 'de'): string | null {
  if (game.playtimeMinutes === null) return null;
  if (game.playtimeSource === 'platform') {
    const value = game.playtimeMinutes === 0 ? (lang === 'de' ? '0 Min' : '0 min') : formatDuration(game.playtimeMinutes);
    return game.playtimePlatform === null ? value : `${value} · ${lang === 'de' ? 'laut' : 'from'} ${sourceName[game.playtimePlatform]}`;
  }
  return game.playtimeSource === 'ichi' ? `${formatDuration(game.playtimeMinutes)} · ${lang === 'de' ? 'in ICHI erfasst' : 'tracked by ICHI'}` : formatDuration(game.playtimeMinutes);
}

const n = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

// Onboarding and source management (sources-and-manual-games.md, empty-states.md ES-1/ES-3). CD wording.
export const sources = {
  title: 'Quellen',
  navBadge: 'Achtung: eine Quelle hat ein Problem',
  load: 'Die Quellen konnten nicht geladen werden.',
  groupAdded: 'Hinzugefügt',
  groupFound: 'Auf diesem PC gefunden',
  groupOthers: 'Weitere Plattformen',
  groupManual: 'Manuell',
  add: 'Hinzufügen',
  addOther: 'Hinzufügen …',
  notNow: 'Nicht jetzt',
  detect: 'Installierte Spiele erkennen',
  folder: (path: string, manual: boolean) => `Ordner: ${path} · ${manual ? 'von dir gewählt' : 'automatisch erkannt'}`,
  scanning: 'wird eingelesen …',
  lastScan: (ago: string) => `zuletzt eingelesen ${ago}`,
  off: 'Ausgeschaltet',
  rescan: 'Erneut einlesen',
  changeFolder: 'Ordner ändern …',
  useDetected: 'Erkannten Ordner verwenden',
  remove: 'Entfernen …',
  removeConfirm: 'Entfernen',
  more: (name: string) => `Weitere Aktionen für ${name}`,
  games: (count: number) => n(count, 'Spiel', 'Spiele'),
  technical: (count: number) => `+ ${n(count, 'technische Komponente', 'technische Komponenten')} (ausgeblendet)`,
  showManual: 'In der Bibliothek zeigen',
  notFound: (name: string) => `${name} wurde im gewählten Ordner nicht mehr gefunden.`,
  invalidFolder: (name: string) => `In diesem Ordner wurde ${name} nicht gefunden. Wähle den Ordner, in dem ${name} installiert ist.`,
  addFailed: (name: string) => `${name} konnte nicht hinzugefügt werden.`,
  actionFailed: (name: string) => `Bei ${name} ist ein Fehler aufgetreten.`,
  notConfigured: (name: string) => `${name} ist nicht als aktive Quelle eingerichtet. Füge die Quelle hinzu oder aktiviere sie.`,
  added: (name: string, count?: number) => `${name} hinzugefügt${count === undefined ? '' : ` · ${n(count, 'Spiel', 'Spiele')}`}`,
  hiding: (name: string) => `Spiele von ${name} werden ausgeblendet. Es wurde nichts gelöscht.`,
  undo: 'Rückgängig',
  removed: (name: string) => `${name} entfernt. Es wurde nichts gelöscht.`,
  removeTitle: (name: string) => `${name} entfernen?`,
  removeText: (name: string, count: number) =>
    `ICHI liest ${name} nicht mehr ein und blendet ${count === 0 ? 'die Spiele' : count === 1 ? 'das Spiel' : `die ${count} Spiele`} aus. Installierte Spiele, Spielzeit und Artwork bleiben erhalten. Fügst du ${name} später wieder hinzu, ist alles wieder da.`,
  cancel: 'Abbrechen',
  openSources: 'Quellen öffnen',
  retry: 'Erneut versuchen',
};

export const onboarding = {
  title: 'Willkommen bei ICHI',
  text: 'Füge die Plattformen hinzu, deren Spiele ICHI zeigen soll. Alles bleibt auf diesem PC.',
  found: 'Auf diesem PC gefunden',
  added: (count: number | null) => (count === null ? 'hinzugefügt' : `hinzugefügt · ${n(count, 'Spiel', 'Spiele')}`),
  other: 'Andere Plattform hinzufügen …',
  next: 'Weiter zur Bibliothek',
  saveFailed: 'Das Onboarding konnte nicht abgeschlossen werden. Versuche es erneut.',
};

export const status = {
  installed: 'Installiert',
  filterEmpty: 'Keine Spiele mit diesen Filtern.',
  clearFilters: 'Filter zurücksetzen',
  notInstalled: 'Nicht installiert',
  notInstalledHint: (source: string) => `Nicht installiert. Installiere es über ${source}.`,
};

const catalogs = {
  de: { ui, sources, onboarding, status, sourceName, platformName, missingText, readOnlyTitle },
  en: { ...english, sourceName: { ...sourceName, local: 'Manual' }, platformName },
} satisfies Record<Language, unknown>;

export function useI18n() {
  const lang = useLanguage();
  return useMemo(() => ({
    ...catalogs[lang],
    adapterErrorText: (source: string, code: string | null) => adapterErrorText(source, code, lang),
    readOnlyText: (reason: AppStatusDto['dbReadOnlyReason']) => readOnlyText(reason, lang),
    formatDateTime: (iso: string) => formatDateTime(iso, lang),
    formatClock: (iso: string) => formatClock(iso, lang),
    formatAgo: (iso: string, now?: number) => formatAgo(iso, now, lang),
    playtimeText: (game: Parameters<typeof playtimeText>[0]) => playtimeText(game, lang),
    launchErrorText: (code: string | null, launcher: string | null) => launchErrorText(code, launcher, lang),
    focusFailedText: () => focusFailedText(lang),
    busyText: () => busyText(lang),
  }), [lang]);
}
