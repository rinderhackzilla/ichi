import type { Api, Collection, CollectionSave, FreeGames, GameLength, SoundPacks, Friends, MarketInfo, SettingsDto, StoreDetails, StoreFeatured } from './api';
import { defaultPreferences } from '../settings';
import type { AccountStatusChanged, AccountStatusDto, AdapterStatusDto, AppStatusDto, GameDto, PickedFolder, Platform, PlaySession, SessionEnded, SourceDto, SourceMode, SourcePart, SourcePlatform } from './types';

export const mockGame = (over: Partial<GameDto> = {}): GameDto => ({
  gameId: 'mock-1',
  displayTitle: 'Beispielspiel',
  sortTitle: (over.displayTitle ?? 'Beispielspiel').toLowerCase(),
  installState: 'installed',
  addedAt: '2026-12-08T12:00:00Z',
  lastPlayedAt: null,
  platform: 'steam',
  isTechnical: false,
  hidden: false,
  status: 'ready',
  runningSince: null,
  origin: null,
  errorCode: null,
  errorParams: null,
  playtimeMinutes: null,
  playtimeSource: null,
  playtimePlatform: null,
  coverId: null,
  heroId: null,
  logoId: null,
  favorite: false,
  manualOverlaps: [],
  ...over,
});

export const mockStatus = (over: Partial<AdapterStatusDto> = {}): AdapterStatusDto => ({
  platform: 'steam',
  state: 'ok',
  errorCode: null,
  scanning: false,
  lastSuccessAt: '2026-12-08T12:00:00Z',
  ...over,
});

export const mockSource = (over: Partial<SourceDto> = {}): SourceDto => ({
  platform: 'steam',
  configured: true,
  localEnabled: true,
  accountEnabled: false,
  root: 'D:/Steam',
  rootSource: 'detected',
  detectedRoot: 'D:/Steam',
  suggested: false,
  adapterState: 'ok',
  errorCode: null,
  scanning: false,
  lastSuccessAt: '2026-12-08T12:00:00Z',
  ...over,
});

/** A platform that is neither detected nor added. */
export const mockOtherSource = (platform: SourcePlatform, over: Partial<SourceDto> = {}) =>
  mockSource({ platform, configured: false, localEnabled: false, root: null, rootSource: null, detectedRoot: null, adapterState: null, lastSuccessAt: null, ...over });

export interface MockData {
  sources: SourceDto[];
  onboardingDone: boolean;
  /** what the folder dialog returns next; null = cancelled */
  pick: PickedFolder | null;
  games: GameDto[];
  adapters: AdapterStatusDto[];
  app: AppStatusDto;
  settings: SettingsDto;
  featured: StoreFeatured;
  storeDetails: StoreDetails | null;
  market: MarketInfo;
  friends: Friends;
  sessions: PlaySession[];
  freeGames: FreeGames;
  collections: Collection[];
  gameLengths: GameLength[];
  soundPacks: SoundPacks;
}

/** Test double only; the app uses the generated bindings. */
export function createMockApi(initial: Partial<MockData> = {}) {
  const data: MockData = {
    games: [
      mockGame(),
      mockGame({ gameId: 'mock-2', displayTitle: 'Ein zweites Beispielspiel' }),
      mockGame({ gameId: 'mock-3', displayTitle: 'Steamworks Common Redistributables', isTechnical: true }),
    ],
    adapters: [mockStatus()],
    sources: [mockSource()],
    onboardingDone: true,
    pick: null,
    app: { dbReadOnly: false, dbReadOnlyReason: null },
    settings: { preferences: defaultPreferences, version: '0.1.0', fullscreen: false },
    featured: { specials: [], topSellers: [], newReleases: [], comingSoon: [] },
    storeDetails: null,
    market: { enabled: true, steamAppId: null, currentPlayers: null, prices: null },
    friends: { friends: [], sources: [] },
    sessions: [],
    freeGames: { enabled: true, items: [] },
    collections: [],
    gameLengths: [],
    soundPacks: { folder: 'C:\\Users\\Joe\\AppData\\Roaming\\ichi\\sounds', packs: [] },
    ...initial,
  };
  const library = new Set<() => void>();
  const status = new Set<() => void>();
  const game = new Set<() => void>();
  const ended = new Set<(event: SessionEnded) => void>();
  const sourceEvents = new Set<() => void>();
  const accountEvents = new Set<(event: AccountStatusChanged) => void>();
  const windowModeEvents = new Set<(fullscreen: boolean) => void>();
  const accounts = new Map<Platform, AccountStatusDto>();
  /** Recorded source calls, e.g. ['sourceAdd', 'gog', 'local', 'ref']. */
  const calls: unknown[][] = [];
  const change = (platform: SourcePlatform, over: Partial<SourceDto>) => {
    data.sources = data.sources.map((s) => (s.platform === platform ? { ...s, ...over } : s));
    sourceEvents.forEach((callback) => callback());
  };
  const listen = <T,>(set: Set<T>) => async (callback: T) => {
    set.add(callback);
    return () => void set.delete(callback);
  };
  const updateAccount = (platform: Platform, patch: Partial<AccountStatusDto>) => {
    const account: AccountStatusDto = {
      platform, apiKeyConfigured: false, accountEnabled: false, state: 'disconnected',
      authKind: null, accountLabel: null, errorCode: null, lastSyncAt: null,
      ...accounts.get(platform), ...patch,
    };
    accounts.set(platform, account);
    accountEvents.forEach((callback) => callback({ ...account, progress: null }));
  };
  let collectionSeq = 0;
  const nameProblem = (name: string, except?: string): CollectionSave | null => {
    const trimmed = name.trim();
    if (!trimmed || trimmed.length > 60) return { id: null, problem: 'invalidName' };
    if (data.collections.some(c => c.id !== except && c.name.toLowerCase() === trimmed.toLowerCase())) return { id: null, problem: 'nameTaken' };
    return null;
  };
  const collectionsChanged = () => library.forEach(callback => callback());
  return {
    modules: {
      freeGames: async () => data.freeGames,
      openFreeGame: async (id: number) => void calls.push(['openFreeGame', id]),
      collections: async () => data.collections.map(c => ({ ...c, gameIds: [...c.gameIds] })),
      createCollection: async (name: string): Promise<CollectionSave> => {
        calls.push(['createCollection', name]);
        const problem = nameProblem(name);
        if (problem) return problem;
        const id = `col-${++collectionSeq}`;
        data.collections = [...data.collections, { id, name: name.trim(), gameIds: [] }];
        collectionsChanged();
        return { id, problem: null };
      },
      renameCollection: async (id: string, name: string): Promise<CollectionSave> => {
        calls.push(['renameCollection', id, name]);
        const problem = nameProblem(name, id);
        if (problem) return problem;
        data.collections = data.collections.map(c => c.id === id ? { ...c, name: name.trim() } : c);
        collectionsChanged();
        return { id, problem: null };
      },
      deleteCollection: async (id: string) => {
        calls.push(['deleteCollection', id]);
        data.collections = data.collections.filter(c => c.id !== id);
        collectionsChanged();
      },
      setCollectionGame: async (collectionId: string, gameId: string, member: boolean) => {
        calls.push(['setCollectionGame', collectionId, gameId, member]);
        data.collections = data.collections.map(c => c.id !== collectionId ? c
          : { ...c, gameIds: member ? (c.gameIds.includes(gameId) ? c.gameIds : [...c.gameIds, gameId]) : c.gameIds.filter(id => id !== gameId) });
        collectionsChanged();
      },
      gameLengths: async () => data.gameLengths.map(l => ({ ...l })),
      setGameLength: async (gameId: string, main: number | null, extra: number | null, complete: number | null, hltb: string | null) => {
        calls.push(['setGameLength', gameId, main, extra, complete, hltb]);
        const link = hltb?.trim() ?? '';
        const match = /^(?:https?:\/\/(?:www\.)?howlongtobeat\.com\/game\/)?(\d{1,8})(?:\D.*)?$/.exec(link);
        if (link && !match) return 'invalidLink' as const;
        const values = [main, extra, complete];
        if (values.some(v => v !== null && (v < 1 || v > 60000))) return 'invalidValue' as const;
        const hltbId = match ? Number(match[1]) : null;
        data.gameLengths = data.gameLengths.filter(l => l.gameId !== gameId);
        if (values.some(v => v !== null) || hltbId !== null)
          data.gameLengths = [...data.gameLengths, { gameId, mainMinutes: main, extraMinutes: extra, completeMinutes: complete, hltbId }];
        collectionsChanged();
        return null;
      },
      openHltb: async (hltbId: number | null, title: string) => void calls.push(['openHltb', hltbId, title]),
      soundPacks: async () => (calls.push(['soundPacks']), data.soundPacks),
      openSoundFolder: async () => void calls.push(['openSoundFolder']),
    },
    friendsList: async () => data.friends,
    store: {
      featured: async () => data.featured,
      details: async () => data.storeDetails,
      open: async (appId: number) => void calls.push(['storeOpen', appId]),
      market: async () => data.market,
    },
    manual: {
      pickExe: async () => null,
      pickFolder: async () => null,
      search: async () => [],
      add: async () => ({ gameId: 'new-manual', reactivated: false, artworkRequested: false, artworkLinkFailed: false }),
      remove: async () => {},
      keepBoth: async () => {},
      onOverlap: async () => () => {},
    },
    sgdb: {
      status: async () => ({ enabled: false, keyConfigured: false, status: 'disabled', retryAfterSec: null }),
      setEnabled: async () => {},
      setKey: async () => {},
      clearKey: async () => {},
      artwork: async () => ({ remoteGameId: null, assets: [] }),
      find: async () => [],
      link: async () => {},
      assets: async (_gameId: string, _kind: string, page: number) => ({ assets: [], page, total: 0, hasMore: false }),
      select: async () => {},
      removeSelection: async () => {},
      fillLocal: async () => 0,
    },
    libraryList: async () => data.games.filter((game) => {
      const source = data.sources.find((source) => source.platform === game.platform);
      return !source || (source.configured && (source.localEnabled || source.accountEnabled));
    }),
    adapterStatusList: async () => data.adapters,
    appStatus: async () => data.app,
    settingsGet: async () => data.settings,
    settingsSet: async (preferences) => {
      calls.push(['settingsSet', preferences]);
      data.settings = { ...data.settings, preferences };
    },
    windowSetFullscreen: async (fullscreen) => {
      data.settings = { ...data.settings, fullscreen };
      windowModeEvents.forEach(callback => callback(fullscreen));
    },
    onWindowModeChanged: listen(windowModeEvents),
    appQuit: async () => void calls.push(['appQuit']),
    sourceList: async () => data.sources,
    sourceSuggestions: async () => data.sources.flatMap(({ configured, suggested, platform, detectedRoot }) =>
      !configured && suggested && detectedRoot ? [{ platform, detectedRoot }] : [],
    ),
    sourcePickFolder: async (platform: SourcePlatform) => (calls.push(['sourcePickFolder', platform]), data.pick),
    sourceAdd: async (platform: SourcePlatform, mode: SourceMode, pickRef: string | null) => {
      calls.push(['sourceAdd', platform, mode, pickRef]);
      const source = data.sources.find((source) => source.platform === platform);
      if (source?.configured) return;
      change(platform, {
        configured: true,
        localEnabled: mode === 'local',
        root: pickRef ? data.pick?.displayPath : source?.detectedRoot,
        rootSource: pickRef ? 'manual' : 'detected',
        suggested: false,
        adapterState: 'ok',
      });
    },
    sourceSetRoot: async (platform: SourcePlatform, pickRef: string | null) => {
      calls.push(['sourceSetRoot', platform, pickRef]);
      const source = data.sources.find((source) => source.platform === platform);
      change(platform, { root: pickRef ? data.pick?.displayPath : source?.detectedRoot, rootSource: pickRef ? 'manual' : 'detected' });
    },
    sourceSetEnabled: async (platform: SourcePlatform, part: SourcePart, on: boolean) => {
      calls.push(['sourceSetEnabled', platform, part, on]);
      change(platform, part === 'local' ? { localEnabled: on } : { accountEnabled: on });
      if (part === 'account' && (platform === 'steam' || platform === 'epic' || platform === 'gog')) {
        updateAccount(platform, { accountEnabled: on });
      }
    },
    sourceRescan: async (platform: SourcePlatform) => void calls.push(['sourceRescan', platform]),
    sourceRemove: async (platform: SourcePlatform, deleteCredentials: boolean) => {
      calls.push(['sourceRemove', platform, deleteCredentials]);
      const source = data.sources.find((source) => source.platform === platform);
      change(platform, {
        configured: false, localEnabled: false, accountEnabled: false, root: null, rootSource: null,
        suggested: Boolean(source?.detectedRoot), adapterState: null, errorCode: null, lastSuccessAt: null,
      });
      if ((platform === 'steam' || platform === 'epic' || platform === 'gog') && accounts.has(platform)) {
        updateAccount(platform, deleteCredentials
          ? { accountEnabled: false, apiKeyConfigured: false, state: 'disconnected', authKind: null }
          : { accountEnabled: false });
      }
    },
    onboardingDone: async () => data.onboardingDone,
    onboardingComplete: async () => {
      calls.push(['onboardingComplete']);
      data.onboardingDone = true;
    },
    onSourceChanged: listen(sourceEvents),
    accountStatusList: async () => [...accounts.values()],
    accountConnect: async (platform: Platform) => {
      calls.push(['accountConnect', platform]);
      updateAccount(platform, { state: 'connected', authKind: platform === 'steam' ? 'open_id' : 'web_session' });
    },
    accountSetApiKey: async (platform: Platform, _key: string) => {
      calls.push(['accountSetApiKey', platform]);
      updateAccount(platform, { apiKeyConfigured: true });
    },
    accountConnectCancel: async (platform: Platform) => void calls.push(['accountConnectCancel', platform]),
    accountSetEnabled: async (platform: Platform, enabled: boolean) => {
      calls.push(['accountSetEnabled', platform, enabled]);
      updateAccount(platform, { accountEnabled: enabled });
    },
    accountDisconnect: async (platform: Platform) => {
      calls.push(['accountDisconnect', platform]);
      updateAccount(platform, { accountEnabled: false, apiKeyConfigured: false, state: 'disconnected', authKind: null });
    },
    accountSync: async (platform: Platform) => void calls.push(['accountSync', platform]),
    accountSyncCancel: async (platform: Platform) => void calls.push(['accountSyncCancel', platform]),
    onAccountStatusChanged: listen(accountEvents),
    calls,
    gameLaunch: async (_gameId: string) => {},
    gameSetFavorite: async (gameId: string, favorite: boolean) => {
      data.games = data.games.map(game => game.gameId === gameId ? { ...game, favorite } : game);
      library.forEach(callback => callback());
    },
    gameSetHidden: async (gameId: string, hidden: boolean) => {
      calls.push(['gameSetHidden', gameId, hidden]);
      data.games = data.games.map(game => game.gameId === gameId ? { ...game, hidden } : game);
      library.forEach(callback => callback());
    },
    playHistory: async (gameId: string | null, days: number) => {
      const since = Date.now() - days * 86_400_000;
      return data.sessions.filter(session => (gameId === null || session.gameId === gameId) && Date.parse(session.startedAt) >= since);
    },
    gameFocusWindow: async (_gameId: string) => {},
    onLibraryChanged: listen(library),
    onAdapterStatusChanged: listen(status),
    onGameStatusChanged: listen(game),
    onSessionEnded: listen(ended),
    /** Test helper: change the data and fire the change events. */
    push(next: Partial<MockData>) {
      Object.assign(data, next);
      [...library, ...status, ...game, ...sourceEvents].forEach((callback) => callback());
    },
    /** Test helper: replace one game, then fire game_status_changed like the core. */
    patchGame(gameId: string, over: Partial<GameDto>) {
      data.games = data.games.map((g) => (g.gameId === gameId ? { ...g, ...over } : g));
      game.forEach((callback) => callback());
    },
    emitSessionEnded: (event: SessionEnded) => ended.forEach((callback) => callback(event)),
    listenerCount: () => library.size + status.size + game.size + ended.size + sourceEvents.size,
  } satisfies Api & Record<string, unknown>;
}
