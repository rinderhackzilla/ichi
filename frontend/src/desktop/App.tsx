import { Icon } from './Icons';
import { Fragment, useCallback, useDeferredValue, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, UserPreferences } from '../shared/ipc/api';
import { countInvisible, defaultLibraryQuery, isFiltered, otherVersions, preferredQuery, queryLibrary, selectVisibleGames, type LibraryQuery } from '../shared/library/select';
import { useLibrary, type LibraryData } from '../shared/library/useLibrary';
import { LanguageProvider, useLanguage, useTranslation } from '../shared/locale';
import { useSettings } from '../shared/settings';
import { useAppearance } from '../shared/appearance';
import { Ambient, Clock, HintBar, useGamepadConnected } from './BigPicture';
import { MarketPanel } from './Market';
import { GameHistoryPanel } from './History';
import { CommandPalette, usePaletteShortcut, type PaletteCommand } from './Palette';
import { StatsPage } from './Stats';
import { pickRandomGame } from '../shared/library/insights';
import { sendKey, useGamepad, useSpatialNavigation, type PadAction } from './spatial';
import { GameGrid } from './GameGrid';
import { Start } from './Start';
import { artworkUrl } from '../shared/ipc/artwork';
import { GameMedia, GameStoreInfo, StoreAppPage, type StoreCategory } from './Store';
import { DiscoverPage, ownedByTitle } from './Discover';
import { titleKey } from '../shared/library/select';
import { GameAchievements } from './Achievements';
import { LibrarySidebar, LibraryToolbar, TvLibraryControls } from './LibraryControls';
import { isBuiltinPack, playUiSound, useMenuMusic, useUiSounds } from '../shared/sounds';
import { visibleSections, type SectionId } from '../shared/layout';
import { SoundSettings, useSoundPacks } from './SoundSettings';
import { CollectionManager, CollectionPicker, useCollections } from './Modules';
import { GameDetails } from './GameDetails';
import { ManualGameActions, ManualGameDialog } from './ManualGame';
import { SteamGridDbArtwork, SteamGridDbSettings } from './SteamGridDb';
import { Home } from './Home';
import { Toasts } from './Overlays';
import { Onboarding, SourcesPage } from './Sources';
import { Settings, type SettingsCategory } from './Settings';
import { useGameActions } from './useGameActions';
import { useSourceActions, type SourceActions } from './useSourceActions';

type Actions = ReturnType<typeof useGameActions>;
type View = 'library' | 'settings' | 'home' | 'store' | 'stats';
/** Fullscreen sections in shoulder-button order (LB/RB), the same order as the tabs on screen. */
const FULLSCREEN_TABS: View[] = ['home', 'library', 'store', 'stats', 'settings'];

/** Where the user is: everything the way back has to restore. */
interface Place {
  view: View; selectedId: string | null; storeApp: number | null; storeSection: StoreCategory | null;
  libraryLanding: boolean; manualOnly: boolean; category: SettingsCategory; queryOverride: LibraryQuery | null;
}
/** One step of the way back (breadcrumbs): the place plus scroll position and the focused tile. */
interface Crumb extends Place {
  top: number;
  focus: { attr: 'gameId' | 'appId'; id: string; index: number; railLeft: number } | null;
  /** Other focused controls ("Alle anzeigen" …): their position among the page's controls. */
  nth: number;
}
const FOCUSABLE = 'button, a[href], input, select, textarea, [tabindex]:not([tabindex="-1"])';
const TRAIL_LIMIT = 50;
/** Game page sections that wait behind "Mehr zum Spiel" (Joe, 2026-12-16: only what really matters stays open). */
const GAME_FOLD = new Set<SectionId<'game'>>(['storeInfo', 'market', 'tools']);
const RAIL = '.rail-track, .game-rail, .discover-rail';
const holders = (root: Element, attr: 'gameId' | 'appId', id: string) =>
  Array.from(root.querySelectorAll<HTMLElement>(attr === 'gameId' ? '[data-game-id]' : '[data-app-id]')).filter(element => element.dataset[attr] === id && !element.closest('[hidden]'));
const focusableIn = (element: HTMLElement) =>
  element.matches('button, a[href], input, [tabindex]:not([tabindex="-1"])') ? element : element.querySelector<HTMLElement>('button, a[href], [tabindex]:not([tabindex="-1"])');

/** Keys typed into a field never trigger app shortcuts. */
const typingTarget = (target: EventTarget | null) => target instanceof HTMLElement && (target.isContentEditable || !!target.closest('input, textarea, select'));

export function App({ api }: { api: Api }) {
  const settings = useSettings(api);
  return <LanguageProvider language={settings.preferences.language}><AppContent api={api} settings={settings} /></LanguageProvider>;
}

function AppContent({ api, settings }: { api: Api; settings: ReturnType<typeof useSettings> }) {
  const t = useTranslation();
  const language = useLanguage();
  const { onboarding: onboardingText, readOnlyText, readOnlyTitle, sources: sourceText, ui } = useI18n();
  const { data, failed, appStatus, onboardingDone, setOnboardingDone, reload } = useLibrary(api);
  const collections = useCollections(api, data);
  const { preferences } = settings;
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [view, setView] = useState<View>('library');
  // "store" is Discover ("Entdecken"); `storeSection` is the part Start's "Alle anzeigen" asked for.
  const [storeSection, setStoreSection] = useState<StoreCategory | null>(null);
  const [storeApp, setStoreApp] = useState<number | null>(null);
  const [discoverPick, setDiscoverPick] = useState<string | null>(null);
  const [libraryLanding, setLibraryLanding] = useState(true);
  const [category, setCategory] = useState<SettingsCategory>('general');
  const [fullscreen, setFullscreen] = useState(false);
  const [manualOnly, setManualOnly] = useState(false);
  const [queryOverride, setQueryOverride] = useState<LibraryQuery | null>(null);
  const defaultQuery = preferredQuery(preferences);
  const query = queryOverride ?? defaultQuery;
  const [manualOpen, setManualOpen] = useState(false);
  const [completionError, setCompletionError] = useState(false);
  const completing = useRef(false);
  const modeKnown = useRef(false);
  const changingMode = useRef(false);
  const main = useRef<HTMLElement>(null);
  const shell = useRef<HTMLDivElement>(null);
  const [ambientId, setAmbientId] = useState<string | null>(null);
  // M1: one way back for every drill-down (button, Escape, mouse back button, controller B), like breadcrumbs.
  const trail = useRef<Crumb[]>([]);
  const place = useRef<Place>(null!);
  place.current = { view, selectedId, storeApp, storeSection, libraryLanding, manualOnly, category, queryOverride };
  const restoring = useRef<Crumb | null>(null);
  const restoreFrame = useRef(0);
  const [restoreTick, setRestoreTick] = useState(0);
  const historyDepth = useRef(0);
  const lastBack = useRef(0);
  const selected = view !== 'settings' && selectedId && data
    ? selectVisibleGames(data.games, preferences, fullscreen ? 'fullscreen' : 'desktop', language).find(game => game.gameId === selectedId)
    : undefined;
  const detailId = selected?.gameId;
  const previousDetail = useRef<string | undefined>(undefined);
  /** The current place, with scroll position and the focused tile, as a step of the way back. */
  const capture = (): Crumb => {
    const content = main.current;
    const active = document.activeElement instanceof HTMLElement && content?.contains(document.activeElement) ? document.activeElement : null;
    const holder = active?.closest<HTMLElement>('[data-game-id], [data-app-id]') ?? null;
    let focus: Crumb['focus'] = null;
    if (holder && content) {
      const attr = holder.dataset.gameId !== undefined ? 'gameId' : 'appId';
      const id = holder.dataset[attr]!;
      focus = { attr, id, index: Math.max(0, holders(content, attr, id).indexOf(holder)), railLeft: holder.closest(RAIL)?.scrollLeft ?? 0 };
    }
    const nth = active && content && !focus ? Array.from(content.querySelectorAll<HTMLElement>(FOCUSABLE)).indexOf(active) : -1;
    return { ...place.current, top: content?.scrollTop ?? 0, focus, nth };
  };
  const stopRestore = () => {
    cancelAnimationFrame(restoreFrame.current);
    restoring.current = null;
  };
  /** Before a drill-down (game page, store page, "Alle anzeigen" …): remember where the user is. */
  const remember = () => {
    stopRestore();
    trail.current = [...trail.current, capture()].slice(-TRAIL_LIMIT);
    // The webview's own history gets an entry too, so a mouse back button that navigates instead of firing an event still lands here.
    try {
      window.history.pushState({ ichiDepth: trail.current.length }, '');
      historyDepth.current = trail.current.length;
    } catch { /* no history in this environment */ }
  };
  /** One step back along the trail; false when there is none (a top-level page). */
  const goBack = () => {
    const crumb = trail.current.pop();
    if (!crumb) return false;
    stopRestore();
    restoring.current = crumb;
    setView(crumb.view);
    setSelectedId(crumb.selectedId);
    setStoreApp(crumb.storeApp);
    setStoreSection(crumb.storeSection);
    setLibraryLanding(crumb.libraryLanding);
    setManualOnly(crumb.manualOnly);
    setCategory(crumb.category);
    setQueryOverride(crumb.queryOverride);
    setRestoreTick(tick => tick + 1);
    return true;
  };
  /** Puts scroll position and focus back; pages that load (Discover) get up to about two seconds. */
  const restore = (crumb: Crumb) => {
    const started = document.activeElement;
    let tries = 0;
    const attempt = () => {
      const content = main.current;
      if (!content) return;
      // The user moved on in the meantime: leave the focus alone.
      if (tries > 0 && document.activeElement !== started && document.activeElement !== document.body) return;
      content.scrollTop = crumb.top;
      let target: HTMLElement | null = null;
      if (crumb.focus) {
        const found = holders(content, crumb.focus.attr, crumb.focus.id);
        const holder = found[crumb.focus.index] ?? found[0];
        if (holder) {
          const rail = holder.closest(RAIL);
          if (rail) rail.scrollLeft = crumb.focus.railLeft;
          target = focusableIn(holder);
        }
      } else if (crumb.selectedId) target = content.querySelector<HTMLElement>('.detail-back');
      else if (crumb.nth >= 0) target = content.querySelectorAll<HTMLElement>(FOCUSABLE)[crumb.nth] ?? null;
      const reached = Math.abs(content.scrollTop - crumb.top) < 2;
      if (target) {
        target.focus({ preventScroll: true });
        content.scrollTop = crumb.top;
      }
      if ((target && reached) || ++tries > 120) {
        if (!target) content.previousElementSibling?.querySelector<HTMLButtonElement>('[aria-current="page"]')?.focus({ preventScroll: true });
        return;
      }
      restoreFrame.current = requestAnimationFrame(attempt);
    };
    attempt();
  };
  const openGame = (id: string) => {
    if (id !== selectedId) remember();
    setSelectedId(id);
    setStoreApp(null);
    if (view === 'settings' || view === 'stats' || view === 'store') setView('library');
  };
  const closeGame = () => {
    if (!goBack()) setSelectedId(null);
  };
  /** Top-level navigation (navigation bar, palette commands, LB/RB) starts a new trail; `keep` is for drill-downs. */
  const navigate = (next: View, keep = false) => {
    stopRestore();
    if (!keep) trail.current = [];
    setSelectedId(null);
    setStoreApp(null);
    setView(next);
    if (main.current) main.current.scrollTop = 0;
  };
  useLayoutEffect(() => {
    const content = main.current;
    const before = previousDetail.current;
    previousDetail.current = detailId;
    if (!content) return;
    // The open game disappeared (hidden, removed): step back.
    if (!detailId && before !== undefined && before === selectedId) {
      closeGame();
      return;
    }
    const crumb = restoring.current;
    if (crumb) {
      restoring.current = null;
      restore(crumb);
    } else if (detailId && detailId !== before) {
      content.scrollTop = 0;
      content.querySelector<HTMLElement>('.detail-back')?.focus({ preventScroll: true });
    }
  }, [detailId, selectedId, view, storeApp, storeSection, libraryLanding, manualOnly, category, restoreTick]);
  useEffect(() => () => cancelAnimationFrame(restoreFrame.current), []);
  const managingSources = view === 'settings' && category === 'sources';
  const actions = useGameActions(api, data?.games ?? [], reload, openGame, detailId ?? null);
  const canEditSources = appStatus?.dbReadOnly === false;
  const sourceActions = useSourceActions(api, actions, reload, canEditSources, data);
  const sourceProblem = data?.adapters.some((a) => a.state !== 'ok') ?? false; // ES-4: only added platforms have a status
  // ES-1: the core decides; never in read-only mode, because nothing could be saved.
  const onboardingSources = onboardingDone === false && canEditSources ? data?.sources : null;
  useAppearance(preferences, fullscreen);
  useSpatialNavigation(shell, fullscreen);
  // ADR-0022: sound packs and menu music in the fullscreen mode.
  const folderPack = !isBuiltinPack(preferences.soundPack);
  const { packs: soundPacks } = useSoundPacks(api, fullscreen && folderPack && (preferences.uiSounds || preferences.menuMusic));
  const soundMoments = soundPacks?.packs.find(pack => pack.id === preferences.soundPack)?.events ?? [];
  useUiSounds({ enabled: fullscreen && preferences.uiSounds, pack: preferences.soundPack, volume: preferences.uiVolume, available: soundMoments });
  const gameRunning = !!data?.games.some(game => game.status === 'running' || game.status === 'launching');
  useMenuMusic({ playing: fullscreen && preferences.menuMusic && !gameRunning, pack: preferences.soundPack, volume: preferences.musicVolume, hasMusic: soundMoments.includes('music') });
  useEffect(() => {
    if (selectedId) playUiSound('open');
  }, [selectedId]);
  const gamepad = useGamepadConnected();
  const openSettings = (next: SettingsCategory, keep = false) => {
    setCategory(next);
    navigate('settings', keep);
  };
  const openSources = () => openSettings('sources');
  /** "Konten verwalten", "Quellen öffnen" inside a page: a drill-down, so back returns to that page. */
  const visitSources = () => {
    remember();
    openSettings('sources', true);
  };
  const openStart = () => {
    setLibraryLanding(true);
    setManualOnly(false);
    navigate('library');
  };
  const openLibrary = (manual = false, keep = false) => {
    setLibraryLanding(false);
    setManualOnly(manual);
    if (manual) setQueryOverride({ ...defaultLibraryQuery, sort: query.sort });
    navigate('library', keep);
  };
  /** Home's links into the library ("23 installiert", "Ansehen"): a drill-down with these filters; back returns to Home. */
  const visitLibrary = (filters: Partial<LibraryQuery>) => {
    remember();
    openLibrary(false, true);
    setQueryOverride({ ...defaultLibraryQuery, sort: query.sort, ...filters });
  };
  const discoverEnabled = preferences.showStore || preferences.freeGames;
  const openStore = (section: StoreCategory | null = null, keep = false) => {
    navigate('store', keep);
    setStoreSection(section);
  };
  /** Start's "Alle anzeigen": back returns to Start, not to the store's main page. */
  const visitStore = (section: StoreCategory | null = null) => {
    remember();
    openStore(section, true);
  };
  const openStoreApp = (appId: number) => {
    if (appId === storeApp) return;
    remember();
    navigate('store', true);
    setStoreApp(appId);
  };
  const closeStoreApp = () => {
    if (!goBack()) setStoreApp(null);
  };
  const visitGame = (gameId: string) => {
    setManualOpen(false);
    if (!data?.games.some(game => game.gameId === gameId)) {
      actions.toast(t('Der vorhandene Eintrag ist ausgeblendet. Prüfe seine Quelle.', 'The existing entry is hidden. Check its source.'));
      return;
    }
    if (gameId !== selectedId) remember();
    setManualOnly(false);
    setQueryOverride({ ...defaultLibraryQuery, sort: query.sort });
    setView('library');
    setSelectedId(gameId);
  };
  // ADR-0022: the game page's sections in the order and visibility from Settings → Seiten.
  const gameSections = visibleSections('game', preferences) as SectionId<'game'>[];
  const renderSection = (game: GameDto, id: SectionId<'game'>): ReactNode => {
    if (id === 'tools') {
      return (!game.isTechnical || game.platform === 'local') && (
        <div className="game-tools">
          {!game.isTechnical && <SteamGridDbArtwork sgdb={api.sgdb} game={game} canEdit={canEditSources} />}
          {game.platform === 'local' && <ManualGameActions game={game} manual={api.manual} canEdit={canEditSources} onChange={reload} onVisit={visitGame} />}
        </div>
      );
    }
    if (game.isTechnical) return null;
    switch (id) {
      case 'collections': return <CollectionPicker api={api} game={game} collections={collections} canEdit={canEditSources} onError={text => actions.toast(text)} />;
      case 'history': return <GameHistoryPanel api={api} game={game} />;
      case 'achievements': return <GameAchievements api={api} game={game} />;
      case 'media': return <GameMedia api={api} gameId={game.gameId} />;
      case 'market': return <MarketPanel api={api} target={{ gameId: game.gameId }} />;
      case 'storeInfo': return <GameStoreInfo api={api} gameId={game.gameId} />;
    }
  };
  const renderDetails = (game: GameDto) => (
    <div key={game.gameId} className="game-page">
      <GameDetails game={game} actions={actions} onBack={closeGame} onFavorite={canEditSources ? async favorite => {
        try {
          await api.gameSetFavorite(game.gameId, favorite);
          await reload();
        } catch (error) {
          console.error(error);
          actions.toast(ui.favoriteSaveFailed);
        }
      } : undefined} onHidden={canEditSources ? async hidden => {
        try {
          await api.gameSetHidden(game.gameId, hidden);
          await reload();
          if (hidden) {
            closeGame();
            actions.toast(t(`${game.displayTitle} ist ausgeblendet.`, `${game.displayTitle} is hidden.`), 'info', undefined, {
              label: t('Rückgängig', 'Undo'),
              run: () => { void api.gameSetHidden(game.gameId, false).then(reload, () => actions.toast(t('Das Spiel konnte nicht wieder eingeblendet werden.', 'The game could not be shown again.'))); },
            });
          }
        } catch (error) {
          console.error(error);
          actions.toast(t('Die Sichtbarkeit konnte nicht gespeichert werden.', 'The visibility could not be saved.'));
        }
      } : undefined} otherVersions={data ? otherVersions(game, data.games) : []} onOpenVersion={openGame} />
      {gameSections.filter(id => !GAME_FOLD.has(id)).map(id => <Fragment key={id}>{renderSection(game, id)}</Fragment>)}
      {gameSections.some(id => GAME_FOLD.has(id)) && !game.isTechnical && (
        <details className="game-more">
          <summary><span>{t('Mehr zum Spiel', 'More about the game')}</span><span className="game-more-hint">{t('Steam-Infos, Preise, Artwork', 'Steam info, prices, artwork')}</span><Icon name="chevron" /></summary>
          {gameSections.filter(id => GAME_FOLD.has(id)).map(id => <Fragment key={id}>{renderSection(game, id)}</Fragment>)}
        </details>
      )}
      {game.isTechnical && gameSections.includes('tools') && renderSection(game, 'tools')}
    </div>
  );
  const changeMode = async (target: boolean) => {
    if (changingMode.current) return;
    changingMode.current = true;
    try {
      await api.windowSetFullscreen(target);
      modeKnown.current = true;
      setFullscreen(target);
      if (target) navigate('home');
      else openStart();
    } catch {
      actions.toast(t('Der Fenstermodus konnte nicht geändert werden.', 'The window mode could not be changed.'));
    } finally {
      changingMode.current = false;
    }
  };
  const exitFullscreen = () => void changeMode(false);
  const openHome = () => void changeMode(true);
  const openStats = () => navigate('stats');
  const [paletteOpen, setPaletteOpen] = useState(false);
  const openPalette = useCallback(() => setPaletteOpen(true), []);
  usePaletteShortcut(openPalette, onboardingDone === true && !!data && !manualOpen);
  const surprise = () => {
    const game = data ? pickRandomGame(data.games, Math.random, Date.now(), detailId, preferences.suggestMode) : null;
    if (game) openGame(game.gameId);
    else actions.toast(t('Kein Spiel zum Auslosen.', 'No game to pick from.'));
  };
  // Store apps already in the library, by title (Discover and the store app page share the rule).
  const storeOwned = useMemo(() => ownedByTitle(data ? selectVisibleGames(data.games, preferences, fullscreen ? 'fullscreen' : 'desktop', language) : []), [data, preferences, fullscreen, language]);
  const paletteGames = useMemo(() => data ? selectVisibleGames(data.games, preferences, fullscreen ? 'fullscreen' : 'desktop', language) : [], [data, preferences, fullscreen, language]);
  const paletteCommands: PaletteCommand[] = [
    ...(fullscreen ? [{ id: 'home', label: ui.home, run: () => navigate('home') }] : [{ id: 'start', label: 'Start', run: openStart }]),
    { id: 'library', label: t('Bibliothek', 'Library'), keywords: 'alle spiele all games', run: () => openLibrary() },
    { id: 'installed', label: t('Installierte Spiele', 'Installed games'), keywords: 'installiert installed bibliothek library', run: () => {
      openLibrary();
      setQueryOverride({ ...query, installedOnly: true, favoritesOnly: false, collection: null, unplayedOnly: false, platforms: [], search: '' });
    } },
    { id: 'stats', label: t('Statistik', 'Statistics'), keywords: 'spielzeit playtime', run: openStats },
    ...(discoverEnabled ? [{ id: 'store', label: t('Entdecken', 'Discover'), keywords: 'store steam angebote deals neuerscheinungen topseller gratis free', run: () => openStore() }] : []),
    { id: 'surprise', label: t('Überrasch mich (Zufallsspiel)', 'Surprise me (random game)'), keywords: 'zufall random', run: surprise },
    { id: 'settings', label: t('Einstellungen', 'Settings'), run: () => openSettings('general') },
    { id: 'appearance', label: t('Darstellung', 'Appearance'), keywords: 'theme design farbe', run: () => openSettings('appearance') },
    { id: 'shortcuts', label: t('Tastenkürzel und Controller', 'Shortcuts and controller'), keywords: 'tastatur keyboard hilfe help steuerung', run: () => openSettings('controls') },
    { id: 'sources', label: sourceText.title, keywords: 'plattformen konten accounts', run: openSources },
    ...(!fullscreen && canEditSources ? [{ id: 'manual', label: t('Manuelles Spiel hinzufügen', 'Add a game manually'), keywords: 'exe', run: () => setManualOpen(true) }] : []),
    fullscreen ? { id: 'mode', label: ui.toDesktop, run: () => exitFullscreen() } : { id: 'mode', label: ui.fullscreen, keywords: 'big picture vollbild', run: () => openHome() },
  ];
  /**
   * One step back from wherever it comes (Escape, controller B, mouse back button, Alt+←):
   * along the trail first; without one, close the open game or store page.
   */
  const back = (source: 'escape' | 'pad' | 'mouse') => {
    lastBack.current = Date.now();
    if (goBack()) return;
    if (detailId || selectedId) setSelectedId(null);
    else if (storeApp !== null) setStoreApp(null);
    // B (and the mouse in the fullscreen mode) never leaves the fullscreen mode; it steps back to the home page.
    else if (fullscreen && source !== 'escape' && view !== 'home') navigate('home');
    else if (fullscreen && source === 'escape') exitFullscreen();
  };
  const padAction = (action: PadAction) => {
    const keys: Partial<Record<PadAction, string>> = { up: 'ArrowUp', down: 'ArrowDown', left: 'ArrowLeft', right: 'ArrowRight' };
    const key = keys[action];
    if (key) sendKey(key);
    else if (action === 'confirm') (document.activeElement instanceof HTMLElement ? document.activeElement : null)?.click();
    else if (action === 'back') {
      if (document.querySelector('dialog[open], [role=dialog], [role=menu]')) sendKey('Escape');
      else back('pad');
    } else if (action === 'previousTab' || action === 'nextTab') {
      const tabs = FULLSCREEN_TABS.filter(tab => tab !== 'store' || discoverEnabled);
      const index = Math.max(0, tabs.indexOf(view));
      const next = tabs[(index + (action === 'nextTab' ? 1 : tabs.length - 1)) % tabs.length];
      if (next === 'settings') openSettings('general');
      else if (next === 'library') openLibrary();
      else navigate(next);
    } else if (action === 'details') {
      // X: the focused game's page (Home tiles, shelves, grids).
      const id = (document.activeElement instanceof HTMLElement ? document.activeElement : null)?.closest<HTMLElement>('[data-game-id]')?.dataset.gameId;
      if (id && id !== detailId) openGame(id);
    } else if (action === 'search') {
      if (onboardingDone === true && data && !document.querySelector('dialog[open], [role=dialog]')) openPalette();
    } else if (action === 'menu') exitFullscreen();
  };
  useGamepad(fullscreen, padAction);

  useEffect(() => {
    const subscription = api.onWindowModeChanged(next => {
      modeKnown.current = true;
      setFullscreen(next);
      trail.current = [];
      if (!next) setView(previous => previous === 'home' ? 'library' : previous);
    });
    return () => { void subscription.then(unlisten => unlisten(), () => {}); };
  }, [api]);

  useEffect(() => {
    if (!settings.settings || modeKnown.current) return;
    modeKnown.current = true;
    setFullscreen(settings.settings.fullscreen);
    if (settings.settings.fullscreen) setView('home');
    else if (settings.settings.preferences.startView === 'library') setLibraryLanding(false);
  }, [settings.settings]);

  // Discover lives on the Store and free games modules; with both off an open Discover page falls back to the library.
  useEffect(() => {
    if (!discoverEnabled && view === 'store') setView('library');
  }, [discoverEnabled, view]);

  // `?` opens the keyboard and controller overview (not while typing or with a dialog open).
  useEffect(() => {
    if (onboardingDone !== true) return;
    const help = (event: KeyboardEvent) => {
      if (event.key !== '?' || event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented || typingTarget(event.target)) return;
      if (document.querySelector('dialog[open], [role=dialog]')) return;
      event.preventDefault();
      setCategory('controls');
      navigate('settings');
    };
    window.addEventListener('keydown', help);
    return () => window.removeEventListener('keydown', help);
  });

  useEffect(() => { setQueryOverride(null); }, [preferences.defaultPlatforms, preferences.installedOnly, preferences.favoritesOnly, preferences.librarySort]);

  useEffect(() => {
    const escape = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !event.defaultPrevented && !(event.target instanceof Element && event.target.closest('select, dialog, [role="dialog"], [role="menu"]'))) {
        back('escape');
      }
    };
    window.addEventListener('keydown', escape);
    return () => window.removeEventListener('keydown', escape);
  });

  // The mouse's back button (and the keyboard's Browser Back, Alt+←) walk the same trail.
  useEffect(() => {
    const backButton = (event: MouseEvent) => event.button === 3;
    const stepBack = () => {
      if (document.querySelector('dialog[open], [role=dialog], [role=menu]')) sendKey('Escape');
      else back('mouse');
    };
    const press = (event: MouseEvent) => {
      if (backButton(event)) event.preventDefault();
    };
    const release = (event: MouseEvent) => {
      if (!backButton(event)) return;
      event.preventDefault();
      stepBack();
    };
    const key = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      if (event.key === 'BrowserBack' || (event.altKey && !event.ctrlKey && !event.metaKey && event.key === 'ArrowLeft' && !typingTarget(event.target))) {
        event.preventDefault();
        stepBack();
      }
    };
    // Fallback: the webview turned the button into a history step (only backwards; forward is ignored).
    const pop = (event: PopStateEvent) => {
      const depth = typeof event.state?.ichiDepth === 'number' ? event.state.ichiDepth : 0;
      const backwards = depth < historyDepth.current;
      historyDepth.current = depth;
      if (backwards && Date.now() - lastBack.current > 600) stepBack();
    };
    window.addEventListener('mousedown', press);
    window.addEventListener('mouseup', release);
    window.addEventListener('auxclick', press);
    window.addEventListener('keydown', key);
    window.addEventListener('popstate', pop);
    return () => {
      window.removeEventListener('mousedown', press);
      window.removeEventListener('mouseup', release);
      window.removeEventListener('auxclick', press);
      window.removeEventListener('keydown', key);
      window.removeEventListener('popstate', pop);
    };
  });
  const toast = actions.toast;
  useEffect(() => {
    const subscription = api.manual.onOverlap(({ manualGameId }) => {
      toast(t('Eine Plattform hat die EXE eines manuellen Spiels erkannt.', 'A platform detected a manually added game’s executable.'), 'info', undefined, {
        label: t('Zum manuellen Eintrag', 'Go to manual entry'),
        run: () => { remember(); setManualOnly(false); setView('library'); setSelectedId(manualGameId); },
      });
    });
    return () => { void subscription.then(unlisten => unlisten(), () => {}); };
  }, [api, t, toast]);
  const addManual = !fullscreen && canEditSources && (
    <button className="manual-add" type="button" onClick={() => setManualOpen(true)}>
      <Icon name="plus" />{t('Manuelles Spiel hinzufügen', 'Add a game manually')}
    </button>
  );
  const finishOnboarding = async () => {
    if (completing.current) return;
    completing.current = true;
    setCompletionError(false);
    try {
      await api.onboardingComplete();
      setOnboardingDone(true);
    } catch (error) {
      console.error(error);
      setCompletionError(true);
    } finally {
      completing.current = false;
    }
  };
  // Stille Bühne: pages without their own stage breathe the colour of the last played game (Home draws its own).
  const lastPlayed = !fullscreen && !selected && view !== 'home' && data
    ? data.games.reduce<GameDto | null>((best, game) => game.lastPlayedAt && (!best?.lastPlayedAt || game.lastPlayedAt > best.lastPlayedAt) ? game : best, null)
    : null;
  const pageAmbient = lastPlayed && (lastPlayed.heroId ?? lastPlayed.coverId);

  return (
    <div ref={shell} className={fullscreen ? 'shell fullscreen-shell' : 'shell desktop-shell'}
      onFocus={fullscreen ? event => {
        const id = (event.target as HTMLElement).closest<HTMLElement>('[data-game-id]')?.dataset.gameId;
        if (id) setAmbientId(id);
      } : undefined}>
      {fullscreen && (() => {
        const game = data?.games.find(item => item.gameId === (selected?.gameId ?? ambientId));
        return <Ambient heroId={game?.heroId ?? null} coverId={game?.coverId ?? null} />;
      })()}
      <nav aria-label={t('Hauptnavigation', 'Main navigation')}>
        <div className="brand">
          <span className="signet" aria-hidden="true" />
          <span className="label">ICHI</span>
        </div>
        <div className="nav-links">
          {fullscreen && gamepad && <span className="bp-bump" aria-hidden="true">LB</span>}
          {fullscreen && <button type="button" className="nav-item" aria-current={view === 'home' ? 'page' : undefined} title={ui.home} onClick={() => navigate('home')}><Icon name="home" /><span className="label">{ui.home}</span></button>}
          {!fullscreen && onboardingDone === true && (
            <button type="button" className="nav-item" aria-current={view === 'library' && libraryLanding ? 'page' : undefined}
              title="Start" onClick={openStart}>
              <Icon name="home" /><span className="label">Start</span>
            </button>
          )}
          <button type="button" className="nav-item" aria-current={view === 'library' && (fullscreen || !libraryLanding || onboardingDone !== true) ? 'page' : undefined} title={t('Bibliothek', 'Library')} onClick={() => openLibrary()}>
            <Icon name="library" />
            <span className="label">{t('Bibliothek', 'Library')}</span>
          </button>
          {onboardingDone === true && discoverEnabled && (
            <button type="button" className="nav-item" aria-current={view === 'store' ? 'page' : undefined} title={t('Entdecken', 'Discover')} onClick={() => openStore()}>
              <Icon name="store" /><span className="label">{t('Entdecken', 'Discover')}</span>
            </button>
          )}
          {fullscreen && onboardingDone === true && (
            <button type="button" className="nav-item" aria-current={view === 'stats' ? 'page' : undefined} title={t('Statistik', 'Statistics')} onClick={openStats}>
              <Icon name="stats" /><span className="label">{t('Statistik', 'Statistics')}</span>
            </button>
          )}
          {fullscreen && (
            <button type="button" className="nav-item" aria-current={view === 'settings' && !managingSources ? 'page' : undefined} title={t('Einstellungen', 'Settings')} onClick={() => openSettings('general')}>
              <Icon name="settings" /><span className="label">{t('Einstellungen', 'Settings')}</span>
            </button>
          )}
          {fullscreen && (
            <button type="button" className="nav-item" aria-current={managingSources ? 'page' : undefined} title={sourceText.title} onClick={openSources}>
              <Icon name="sources" /><span className="label">{sourceText.title}</span>
              {sourceProblem && <span className="badge" role="img" aria-label={sourceText.navBadge}>⚠</span>}
            </button>
          )}
          {fullscreen && gamepad && <span className="bp-bump" aria-hidden="true">RB</span>}
        </div>
        <div className="nav-end">
          {onboardingDone === true && data && (
            <button type="button" className="nav-item search-action" title={t('Suchen (Strg+K)', 'Search (Ctrl+K)')} onClick={openPalette}>
              <Icon name="search" /><span className="label">{t('Suchen', 'Search')}</span><kbd className="nav-kbd">Strg K</kbd>
            </button>
          )}
          {fullscreen && <Clock />}
          {/* Desktop (concept A): four sections in the middle, tools as round icons on the right; Quellen live in Settings. */}
          {!fullscreen && onboardingDone === true && (
            <button type="button" className="nav-item icon-action" aria-current={view === 'stats' ? 'page' : undefined} title={t('Statistik', 'Statistics')} onClick={openStats}>
              <Icon name="stats" /><span className="label">{t('Statistik', 'Statistics')}</span>
            </button>
          )}
          {fullscreen ? (
            <button type="button" className="nav-item mode-action" title={ui.toDesktop} onClick={exitFullscreen}><Icon name="desktop" /><span className="label">{ui.toDesktop}</span></button>
          ) : data && onboardingDone === true && (
            <button type="button" className="nav-item icon-action mode-action" title={ui.fullscreen} onClick={openHome}><Icon name="fullscreen" /><span className="label">{ui.fullscreen}</span></button>
          )}
          {!fullscreen && (
            <button type="button" className="nav-item icon-action" aria-current={view === 'settings' ? 'page' : undefined} title={t('Einstellungen', 'Settings')}
              onClick={() => openSettings(sourceProblem ? 'sources' : 'general')}>
              <Icon name="settings" /><span className="label">{t('Einstellungen', 'Settings')}</span>
              {sourceProblem && <span className="badge" role="img" aria-label={sourceText.navBadge}>⚠</span>}
            </button>
          )}
        </div>
      </nav>
      <main ref={main}>
        {pageAmbient && <div className="page-ambient" aria-hidden="true"><img key={pageAmbient} src={artworkUrl(pageAmbient, 'w300')} alt="" decoding="async" draggable={false} /></div>}
        {!selected && (view === 'settings' || view === 'home') && <div className={view === 'home' ? 'sr-only' : 'page-heading'}>
          <h1>{view === 'settings' ? t('Einstellungen', 'Settings') : ui.home}</h1>
        </div>}
        {/* ES-10: stays above every other banner and cannot be closed. */}
        {appStatus?.dbReadOnly && (
          <div className="banner" role="status">
            <span aria-hidden="true">⚠</span>
            <span>
              <strong>{readOnlyTitle}</strong>
              <br />
              {readOnlyText(appStatus.dbReadOnlyReason)}
            </span>
          </div>
        )}
        {failed && (
          <div className="banner" role="alert">
            <span aria-hidden="true">⚠</span>
            {t('Die Bibliothek konnte nicht geladen werden.', 'The library could not be loaded.')}
            <button type="button" onClick={() => void reload()}>
              {t('Erneut versuchen', 'Try again')}
            </button>
          </div>
        )}
        {view === 'settings' ? (
          <Settings category={category} onCategory={setCategory} model={settings} writable={canEditSources}
            sources={data ? <SourcesPage api={api} sources={data.sources} games={data.games} actions={sourceActions} onRetry={() => void reload()} onShowManual={() => { remember(); openLibrary(true, true); }} /> : <Loading text={t('Quellen werden geladen …', 'Loading sources…')} />}
            artwork={<SteamGridDbSettings sgdb={api.sgdb} canEdit={canEditSources} />}
            collections={<CollectionManager api={api} collections={collections} writable={canEditSources} />}
            sounds={<SoundSettings api={api} preferences={preferences} onChange={settings.update} />}
            onQuit={() => void api.appQuit().catch(() => actions.toast(t('ICHI konnte nicht beendet werden.', 'ICHI could not quit.')))}
          />
        ) : view === 'stats' ? (
          data ? <StatsPage api={api} games={data.games} onOpenGame={openGame} onRandom={surprise} /> : <Loading text={t('Bibliothek wird geladen …', 'Loading library…')} />
        ) : view === 'store' ? (
          <>
            {data && (
              <DiscoverPage api={api} games={data.games} collections={collections} preferences={preferences} actions={actions} fullscreen={fullscreen}
                section={storeSection} hidden={storeApp !== null} pickId={discoverPick} onPick={setDiscoverPick}
                onOpenApp={openStoreApp} onOpenGame={openGame} onError={text => actions.toast(text)} />
            )}
            {storeApp !== null && (
              <StoreAppPage key={storeApp} api={api} appId={storeApp} onBack={closeStoreApp} onError={text => actions.toast(text)}
                findOwned={name => storeOwned.get(titleKey(name))} onOpenGame={openGame} />
            )}
            {!data && storeApp === null && !failed && <Loading text={t('Bibliothek wird geladen …', 'Loading library…')} />}
          </>
        ) : selected ? renderDetails(selected) : data ? view === 'home' ? (
          <Home api={api} games={data.games} preferences={preferences} collections={collections} onSelect={openGame} onExit={exitFullscreen} actions={actions}
            gamepad={gamepad} returning={restoring.current?.view === 'home'} onLibrary={visitLibrary} />
        ) : !fullscreen && onboardingSources && !selectedId ? (
          <>
            <div className="page-heading"><h1>{t('Bibliothek', 'Library')}</h1>{addManual}</div>
            <Onboarding sources={onboardingSources} games={data.games} actions={sourceActions} onDone={() => void finishOnboarding()} onOpenSources={visitSources} completionError={completionError ? onboardingText.saveFailed : null} />
          </>
        ) : libraryLanding && !fullscreen && onboardingDone === true && selectVisibleGames(data.games, preferences, 'desktop', language).length > 0 ? (
          <Start api={api} games={data.games} preferences={preferences} collections={collections} actions={actions} onSelect={openGame} onStoreApp={openStoreApp} onStore={visitStore} onLibrary={visitLibrary} />
        ) : (
          <Library {...data} collections={collections} preferences={preferences} actions={actions} sourceActions={sourceActions} onSelect={openGame} onOpenSources={visitSources} fullscreen={fullscreen} manualOnly={manualOnly} onClearManual={() => setManualOnly(false)} onExit={exitFullscreen} query={query} onQueryChange={setQueryOverride}
            onSearch={openPalette} onSurprise={onboardingDone === true ? surprise : undefined}
            addManual={<>{onboardingDone === true && <button className="surprise" type="button" onClick={surprise}><Icon name="dice" />{t('Überrasch mich', 'Surprise me')}</button>}{addManual}</>} />
        ) : (
          <>
            {view === 'library' && <div className="page-heading"><h1>{t('Bibliothek', 'Library')}</h1>{addManual}</div>}
            {!failed && <Loading text={t('Bibliothek wird geladen …', 'Loading library…')} />}
          </>
        )}
      </main>
      {manualOpen && (
        <ManualGameDialog api={api} onCancel={() => setManualOpen(false)} onVisit={visitGame} onAdded={result => {
          setOnboardingDone(true);
          setManualOpen(false);
          openLibrary(true);
          setSelectedId(result.gameId);
          actions.toast(result.reactivated ? t('Manuelles Spiel reaktiviert.', 'Manual game reactivated.') : t('Manuelles Spiel hinzugefügt.', 'Manual game added.'));
          if (result.artworkLinkFailed) actions.toast(t('Die SteamGridDB-Zuordnung konnte nicht gespeichert werden.', 'The SteamGridDB match could not be saved.'));
          void reload();
        }} />
      )}
      {/* Home has its own legend that follows the focused game. */}
      {fullscreen && !(view === 'home' && !selected) && <HintBar gamepad={gamepad} />}
      {paletteOpen && data && (
        <CommandPalette games={paletteGames} commands={paletteCommands} onClose={() => setPaletteOpen(false)}
          onOpenGame={id => { setStoreApp(null); openGame(id); }} onPlayGame={game => actions.run(game)} />
      )}
      <div className="sr-only" role="status">
        {actions.announcement}
      </div>
      <Toasts toasts={actions.toasts} dismiss={actions.dismiss} onDetails={actions.showDetails} />
    </div>
  );
}

function Library({ games, adapters, sources, collections, preferences, actions, sourceActions, onSelect, onOpenSources, fullscreen, manualOnly, onClearManual, onExit, query, onQueryChange, onSearch, onSurprise, addManual }: LibraryData & {
  collections: Collection[];
  preferences: UserPreferences;
  actions: Actions;
  sourceActions: SourceActions;
  onSelect: (id: string) => void;
  onOpenSources: () => void;
  fullscreen: boolean;
  manualOnly: boolean;
  onClearManual: () => void;
  onExit: () => void;
  query: LibraryQuery;
  onQueryChange: (query: LibraryQuery) => void;
  /** TV only: search and "Überrasch mich" as pills (the monitor has the search field and the heading actions). */
  onSearch?: () => void;
  onSurprise?: () => void;
  addManual: ReactNode;
}) {
  const t = useTranslation();
  const language = useLanguage();
  const { adapterErrorText, sources: sourceText, sourceName, status: statusText, ui } = useI18n();
  const allVisible = useMemo(() => selectVisibleGames(games, preferences, fullscreen ? 'fullscreen' : 'desktop', language), [games, preferences, fullscreen, language]);
  const scoped = useMemo(() => manualOnly ? allVisible.filter(game => game.platform === 'local') : allVisible, [allVisible, manualOnly]);
  // Typing in the search stays responsive: the grid follows the deferred query.
  const deferredQuery = useDeferredValue(query);
  const visible = useMemo(() => queryLibrary(scoped, deferredQuery, language, collections), [scoped, deferredQuery, language, collections]);
  const filtered = manualOnly || isFiltered(query);
  const searchText = query.search?.trim();
  const gridProps = { onSelect, actions };
  const scanning = adapters.filter((a) => a.scanning).map((a) => sourceName[a.platform]);
  const scanningText = scanning.length ? t(`${scanning.join(', ')} wird eingelesen …`, `Scanning ${scanning.join(', ')}…`) : '';
  const errors = adapters.filter((a) => a.state === 'error');
  const missing = adapters.filter((a) => a.state === 'not_installed');

  return (
    <>
      {/* ES-4: only while there is a library to keep; otherwise the empty state explains the error. */}
      {!fullscreen && games.length > 0 && (
        <>
          {errors.map((a) => (
            <Banner key={`${a.platform}:${a.errorCode}`}>
              {adapterErrorText(sourceName[a.platform], a.errorCode)}
              <br />
              {t('Die zuletzt bekannten Spiele bleiben sichtbar.', 'Previously known games remain visible.')}
            </Banner>
          ))}
          {missing.map((a) => (
            <Banner key={`${a.platform}:missing`}>
              {t(`${sourceName[a.platform]} wurde im gewählten Ordner nicht mehr gefunden. Spiele aus ${sourceName[a.platform]} lassen sich nicht starten.`, `${sourceName[a.platform]} was not found in the selected folder. Its games cannot be launched.`)}
              <button type="button" onClick={onOpenSources}>
                {sourceText.openSources}
              </button>
            </Banner>
          ))}
        </>
      )}
      <div className="page-heading library-heading" data-layout={fullscreen ? 'tv' : 'monitor'}>
        <div className="library-title">
          <h1>{t('Bibliothek', 'Library')}</h1>
          {visible.length > 0 && <span className="count">{filtered ? t(`${visible.length} von ${allVisible.length}`, `${visible.length} of ${allVisible.length}`)
            : visible.length === 1 ? t('1 Spiel', '1 game') : t(`${visible.length} Spiele`, `${visible.length} games`)}</span>}
        </div>
        {!fullscreen && <div className="heading-actions">{addManual}</div>}
      </div>
      {manualOnly && <button className="library-scope" type="button" aria-pressed="true" onClick={onClearManual}>{sourceText.groupManual} ×</button>}
      {allVisible.length > 0 && fullscreen && <TvLibraryControls games={scoped} collections={collections} query={query} onChange={onQueryChange} onSearch={onSearch} onSurprise={onSurprise} />}
      {/* Monitor: filters in a side column, the grid on the right (Joe, 2026-12-16: "links-rechts teilen", "so wie bei Steam"). */}
      <LibraryLayout side={!fullscreen && allVisible.length > 0 && <LibrarySidebar games={scoped} collections={collections} query={query} onChange={onQueryChange} />}>
      {!fullscreen && allVisible.length > 0 && <LibraryToolbar query={query} onChange={onQueryChange} />}
      {visible.length > 0 ? (
        // Two layouts (Joe, 2026-12-15): the monitor keeps the chosen grid or list and the cover size; the TV always
        // shows large covers in a grid, the one layout the controller walks well.
        <div className={`library ${!fullscreen && preferences.coverSize === 'compact' ? 'compact-covers' : ''} ${fullscreen ? 'tv-library' : ''}`}>
          {scanningText && <Loading text={scanningText} />}
          <GameGrid games={visible} label={ui.allGames} layout={fullscreen ? 'grid' : preferences.libraryView} incremental={JSON.stringify(deferredQuery)} {...gridProps} />
        </div>
      ) : allVisible.length > 0 ? (
        <section className="empty" aria-live="polite">
          <h2>{searchText ? t(`Nichts gefunden für „${searchText}“`, `Nothing found for “${searchText}”`) : statusText.filterEmpty}</h2>
          {searchText && isFiltered({ ...query, search: '' }) && <p>{t('Die Suche gilt nur innerhalb der gewählten Ansicht und Filter.', 'The search only covers the chosen view and filters.')}</p>}
          <button type="button" onClick={() => { onQueryChange({ ...defaultLibraryQuery, sort: query.sort }); onClearManual(); }}>{statusText.clearFilters}</button>
        </section>
      ) : fullscreen ? (
        <section className="empty">
          <h2>{ui.homeEmpty}</h2>
          <p>{ui.homeSetup}</p>
          <button type="button" className="primary" onClick={onExit}>{ui.toDesktop}</button>
        </section>
      ) : (
        <Empty games={games} adapters={adapters} sources={sources} scanningText={scanningText} actions={sourceActions} onOpenSources={onOpenSources} />
      )}
      </LibraryLayout>
    </>
  );
}

/** Side column and main area when there is a side column; otherwise just the content. */
function LibraryLayout({ side, children }: { side: ReactNode; children: ReactNode }) {
  if (!side) return <>{children}</>;
  return (
    <div className="library-layout">
      {side}
      <div className="library-main">{children}</div>
    </div>
  );
}

/** ES-2 and ES-3 (empty-states.md). Actions that need a missing command ("Spiel hinzufügen …", "Details") are omitted. */
function Empty({ games, adapters, sources, scanningText, actions, onOpenSources }: LibraryData & { scanningText: string; actions: SourceActions; onOpenSources: () => void }) {
  const t = useTranslation();
  const language = useLanguage();
  const { adapterErrorText, sources: sourceText, sourceName } = useI18n();
  if (scanningText) {
    return (
      <>
        <Loading text={scanningText} />
        <div className="skeleton" aria-hidden="true">
          <div />
          <div />
          <div />
        </div>
      </>
    );
  }

  const { technical, hidden } = countInvisible(games);
  const added = sources?.filter((s) => s.configured) ?? [];
  const active = sources ? added.filter((s) => s.localEnabled).map((s) => s.platform) : adapters.map((a) => a.platform);
  // Only platforms the user added are ever named (A1).
  const names = active.map((platform) => sourceName[platform]);
  const list = names.length ? new Intl.ListFormat(language).format(names) : null;
  const stateOf = (platform: string) => adapters.find((a) => a.platform === platform); // the adapter status is the one source for scan results
  const missing = active.filter((platform) => stateOf(platform)?.state === 'not_installed');
  const rescan = () => added.filter((s) => s.localEnabled).forEach((s) => void actions.rescan(s.platform));
  let title = t('Keine Spiele gefunden', 'No games found');
  let text = '';
  let action: { label: string; run: () => void } | null = null;

  if (technical && hidden) {
    title = t('Alle Einträge sind ausgeblendet', 'All entries are hidden');
    text = t(`${hidden} ausgeblendete Spiele und ${technical} technische Komponenten.`, `${hidden} hidden games and ${technical} technical components.`);
  } else if (hidden) {
    title = t('Alle Spiele sind ausgeblendet', 'All games are hidden');
  } else if (technical) {
    text = t(`${list ?? 'Die Quelle'} hat nur technische Komponenten (${technical}), z. B. Steamworks Common Redistributables. Installiere ein Spiel, dann erscheint es hier.`, `${list ?? 'The source'} only has technical components (${technical}), such as Steamworks Common Redistributables. Install a game to see it here.`);
    action = { label: sourceText.rescan, run: rescan };
  } else if (sources && added.length === 0) {
    title = t('Noch keine Spiele', 'No games yet');
    text = t('Füge eine Plattform oder ein Spiel hinzu.', 'Add a platform or a game.');
    action = { label: t('Plattform hinzufügen …', 'Add a platform…'), run: onOpenSources };
  } else if (sources && active.length === 0) {
    title = t('Keine Quelle aktiv', 'No active source');
    text = t('Schalte eine Quelle ein oder füge ein Spiel hinzu.', 'Enable a source or add a game.');
    action = { label: sourceText.openSources, run: onOpenSources };
  } else if (missing.length > 0 && missing.length === active.length) {
    const name = sourceName[missing[0]];
    title = missing.length === 1 ? t(`${name} nicht gefunden`, `${name} not found`) : t('Plattformen nicht gefunden', 'Platforms not found');
    text = missing.length === 1 ? t(`${name} wurde im gewählten Ordner nicht gefunden.`, `${name} was not found in the selected folder.`) : t(`${list} wurden in den gewählten Ordnern nicht gefunden.`, `${list} were not found in the selected folders.`);
    const source = added.find((s) => s.platform === missing[0]);
    if (source) action = { label: sourceText.changeFolder, run: () => void actions.changeFolder(source.platform) };
  } else if (active.length && active.every((platform) => stateOf(platform)?.state === 'error')) {
    title = t('Spiele konnten nicht eingelesen werden', 'Games could not be scanned');
    text = active.map((platform) => adapterErrorText(sourceName[platform], stateOf(platform)?.errorCode ?? null)).join(' ');
    action = { label: sourceText.retry, run: rescan };
  } else if (active.length) {
    text = t(`${list} melden derzeit keine Spiele.`, `${list} currently report no games.`);
    action = { label: sourceText.rescan, run: rescan };
  }

  return (
    <section className="empty" aria-live="polite">
      <span className="signet" aria-hidden="true" />
      <h2>{title}</h2>
      {text && <p>{text}</p>}
      {action && (sources || action.run === onOpenSources) && (
        <button type="button" className="primary" disabled={!actions.canEdit && action.run !== onOpenSources} onClick={action.run}>
          {action.label}
        </button>
      )}
    </section>
  );
}

function Loading({ text }: { text: string }) {
  return (
    <div className="loading" role="status">
      <div className="progress" aria-hidden="true" />
      {text}
    </div>
  );
}

function Banner({ children }: { children: ReactNode }) {
  const t = useTranslation();
  const [closed, setClosed] = useState(false);
  if (closed) return null;
  return (
    <div className="banner" role="status">
      <span aria-hidden="true">⚠</span>
      <span>{children}</span>
      <button type="button" onClick={() => setClosed(true)}>
        {t('Schließen', 'Close')}
      </button>
    </div>
  );
}
