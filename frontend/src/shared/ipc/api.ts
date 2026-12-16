import { commands, events } from './generated/bindings';
import type { AchievementDto_Serialize, AddInput_Deserialize, CollectionDto, CollectionSaveDto_Serialize, FolderKind, FreeGamesDto_Serialize, FriendsDto_Serialize, PageLayouts_Serialize, WishlistEntryDto_Serialize, SoundPacksDto_Serialize, Language, ManualOverlapDetected, MarketInfoDto_Serialize, SettingsDto, StoreDetailsDto_Serialize, StoreFeaturedDto_Serialize, StoreItemDto_Serialize, UserPreferences } from './generated/bindings';
import type { AccountStatusChanged, AccountStatusDto, AdapterStatusDto, AppStatusDto, GameDto, PickedFolder, Platform, PlaySession, SessionEnded, SourceDto, SourceMode, SourcePart, SourcePlatform, SourceSuggestionDto } from './types';

export type * from './types';
export type { SettingsDto, UserPreferences } from './generated/bindings';
export type StoreItem = StoreItemDto_Serialize;
export type Achievement = AchievementDto_Serialize;
export type StoreFeatured = StoreFeaturedDto_Serialize;
export type StoreDetails = StoreDetailsDto_Serialize;
export type MarketInfo = MarketInfoDto_Serialize;
export type Friends = FriendsDto_Serialize;
export type SteamWishEntry = WishlistEntryDto_Serialize;
export type FreeGames = FreeGamesDto_Serialize;
export type Giveaway = FreeGames['items'][number];
export type Collection = CollectionDto;
export type CollectionSave = CollectionSaveDto_Serialize;
export type SoundPacks = SoundPacksDto_Serialize;
export type SoundPack = SoundPacks['packs'][number];
export type PageLayouts = PageLayouts_Serialize;
export type Friend = Friends['friends'][number];
export type FriendSource = Friends['sources'][number];
/** Exactly one of both: a library game or a Steam store app. */
export type StoreTarget = { gameId: string } | { appId: number };

export type Unlisten = () => void;

export interface Api {
  sgdb: typeof sgdbApi;
  manual: typeof manualApi;
  store: typeof storeApi;
  modules: typeof modulesApi;
  /** ADR-0020: combined friends list of all connected accounts that allow it. */
  friendsList(): Promise<Friends>;
  /** Opens Steam's privacy settings in the Steam client (fixed page), e.g. to make the friends list visible. */
  steamPrivacyOpen(): Promise<void>;
  libraryList(): Promise<GameDto[]>;
  adapterStatusList(): Promise<AdapterStatusDto[]>;
  appStatus(): Promise<AppStatusDto>;
  settingsGet(): Promise<SettingsDto>;
  settingsSet(preferences: UserPreferences): Promise<void>;
  windowSetFullscreen(fullscreen: boolean): Promise<void>;
  appQuit(): Promise<void>;
  onWindowModeChanged(callback: (fullscreen: boolean) => void): Promise<Unlisten>;
  gameLaunch(gameId: string): Promise<void>;
  gameSetFavorite(gameId: string, favorite: boolean): Promise<void>;
  /** Hides a game in the library or shows it again; playtime stays. */
  gameSetHidden(gameId: string, hidden: boolean): Promise<void>;
  /** ICHI sessions of the last `days` days (1–366), of one game or all, newest first. */
  playHistory(gameId: string | null, days: number): Promise<PlaySession[]>;
  gameFocusWindow(gameId: string): Promise<void>;
  /** Opens the game's page in its own launcher (Steam, Epic Games, GOG Galaxy) so the user can install it there. */
  gameOpenInstallPage(gameId: string): Promise<void>;
  sourceList(): Promise<SourceDto[]>;
  sourceSuggestions(): Promise<SourceSuggestionDto[]>;
  /** null = the user cancelled the dialog */
  sourcePickFolder(platform: SourcePlatform): Promise<PickedFolder | null>;
  sourceAdd(platform: SourcePlatform, mode: SourceMode, pickRef: string | null): Promise<void>;
  /** null = use the detected folder */
  sourceSetRoot(platform: SourcePlatform, pickRef: string | null): Promise<void>;
  sourceSetEnabled(platform: SourcePlatform, part: SourcePart, on: boolean): Promise<void>;
  sourceRescan(platform: SourcePlatform): Promise<void>;
  sourceRemove(platform: SourcePlatform, deleteCredentials: boolean): Promise<void>;
  onboardingDone(): Promise<boolean>;
  onboardingComplete(): Promise<void>;
  accountStatusList(): Promise<AccountStatusDto[]>;
  /** Achievements synced from a connected account (ADR-0015); empty without one. */
  gameAchievements(gameId: string): Promise<Achievement[]>;
  accountConnect(platform: Platform): Promise<void>;
  accountSetApiKey(platform: Platform, key: string): Promise<void>;
  accountConnectCancel(platform: Platform): Promise<void>;
  accountSetEnabled(platform: Platform, enabled: boolean): Promise<void>;
  accountDisconnect(platform: Platform): Promise<void>;
  accountSync(platform: Platform): Promise<void>;
  accountSyncCancel(platform: Platform): Promise<void>;
  onAccountStatusChanged(callback: (event: AccountStatusChanged) => void): Promise<Unlisten>;
  onLibraryChanged(callback: () => void): Promise<Unlisten>;
  onAdapterStatusChanged(callback: () => void): Promise<Unlisten>;
  onSourceChanged(callback: () => void): Promise<Unlisten>;
  onGameStatusChanged(callback: () => void): Promise<Unlisten>;
  onSessionEnded(callback: (event: SessionEnded) => void): Promise<Unlisten>;
}

type CommandResult<T> = Promise<{ status: 'ok'; data: T } | { status: 'error'; error: unknown }>;

async function unwrap<T>(result: CommandResult<T>): Promise<T> {
  const value = await result;
  if (value.status === 'error') throw value.error;
  return value.data;
}

async function complete(result: CommandResult<null>): Promise<void> {
  await unwrap(result);
}

export const sgdbApi = {
  status: () => unwrap(commands.sgdbStatus()),
  setEnabled: (on: boolean) => complete(commands.sgdbSetEnabled(on)),
  setKey: (key: string) => complete(commands.sgdbKeySet(key)),
  clearKey: () => complete(commands.sgdbKeyClear()),
  artwork: (gameId: string) => unwrap(commands.sgdbArtwork(gameId)),
  find: (gameId: string, term: string | null) => unwrap(commands.sgdbFind(gameId, term)),
  link: (gameId: string, matchRef: string, previous: number | null) => complete(commands.sgdbConfirmLink(gameId, matchRef, previous)),
  assets: (gameId: string, kind: string, page: number) => unwrap(commands.sgdbListAssets(gameId, kind, page)),
  select: (gameId: string, assetRef: string, replaceId: string | null) => complete(commands.sgdbSelect(gameId, assetRef, replaceId)),
  removeSelection: (gameId: string, artworkId: string) => complete(commands.sgdbRemoveSelection(gameId, artworkId)),
  fillLocal: (gameId: string) => unwrap(commands.sgdbFillLocal(gameId)),
};

export const manualApi = {
  pickExe: () => unwrap(commands.localGamePickExe()),
  pickFolder: (pickRef: string, kind: FolderKind) => unwrap(commands.localGamePickFolder(pickRef, kind)),
  search: (pickRef: string, term: string) => unwrap(commands.localGameSearch(pickRef, term)),
  add: (input: AddInput_Deserialize) => unwrap(commands.localGameAdd(input)),
  remove: (gameId: string) => complete(commands.localGameRemove(gameId)),
  keepBoth: (manualGameId: string, platformGameId: string) => complete(commands.manualOverlapKeepBoth(manualGameId, platformGameId)),
  onOverlap: (callback: (event: ManualOverlapDetected) => void) => events.manualOverlapDetected.listen(({ payload }) => callback(payload)),
};

export const storeApi = {
  featured: (language: Language): Promise<StoreFeatured> => unwrap(commands.steamStoreFeatured(language)),
  details: (target: StoreTarget, language: Language): Promise<StoreDetails | null> =>
    unwrap(commands.steamStoreDetails('gameId' in target ? target.gameId : null, 'appId' in target ? target.appId : null, language)),
  open: (appId: number) => complete(commands.steamStoreOpen(appId)),
  /** The connected Steam account's wishlist in the user's order; `null` without a Steam account. */
  wishlist: (): Promise<SteamWishEntry[] | null> => unwrap(commands.steamWishlist()),
  /** ADR-0019: current Steam players and best prices (CheapShark); empty when switched off. */
  market: (target: StoreTarget): Promise<MarketInfo> =>
    unwrap(commands.marketInfo('gameId' in target ? target.gameId : null, 'appId' in target ? target.appId : null)),
  /** Opens a CheapShark deal (redirect to the store's offer) in the browser. */
  openDeal: (dealId: string) => complete(commands.marketDealOpen(dealId)),
};

/** ADR-0021: built-in modules (free games, collections). */
export const modulesApi = {
  /** Free games right now from GamerPower; `enabled: false` when the module is off. */
  freeGames: (): Promise<FreeGames> => unwrap(commands.freeGamesList()),
  /** Opens the giveaway's GamerPower page in the browser. */
  openFreeGame: (id: number) => complete(commands.freeGameOpen(id)),
  collections: (): Promise<Collection[]> => unwrap(commands.collectionsList()),
  createCollection: (name: string): Promise<CollectionSave> => unwrap(commands.collectionCreate(name)),
  renameCollection: (id: string, name: string): Promise<CollectionSave> => unwrap(commands.collectionRename(id, name)),
  deleteCollection: (id: string) => complete(commands.collectionDelete(id)),
  setCollectionGame: (collectionId: string, gameId: string, member: boolean) => complete(commands.collectionSetGame(collectionId, gameId, member)),
  /** ADR-0022: sound packs in the sound folder. */
  soundPacks: (): Promise<SoundPacks> => unwrap(commands.soundPacksList()),
  openSoundFolder: () => complete(commands.soundFolderOpen()),
};

export const api: Api = {
  sgdb: sgdbApi,
  modules: modulesApi,
  manual: manualApi,
  store: storeApi,
  friendsList: () => unwrap(commands.friendsList()),
  steamPrivacyOpen: () => complete(commands.steamPrivacyOpen()),
  libraryList: () => unwrap(commands.libraryList()),
  adapterStatusList: () => unwrap(commands.adapterStatusList()),
  appStatus: () => unwrap(commands.appStatus()),
  settingsGet: () => unwrap(commands.settingsGet()),
  settingsSet: (preferences) => complete(commands.settingsSet(preferences)),
  windowSetFullscreen: (fullscreen) => complete(commands.windowSetFullscreen(fullscreen)),
  appQuit: () => commands.appQuit(),
  onWindowModeChanged: (callback) => events.windowModeChanged.listen(({ payload }) => callback(payload.fullscreen)),
  gameLaunch: (gameId) => complete(commands.gameLaunch(gameId)),
  gameSetFavorite: (gameId, favorite) => complete(commands.gameSetFavorite(gameId, favorite)),
  gameSetHidden: (gameId, hidden) => complete(commands.gameSetHidden(gameId, hidden)),
  playHistory: (gameId, days) => unwrap(commands.playHistory(gameId, days)),
  gameFocusWindow: (gameId) => complete(commands.gameFocusWindow(gameId)),
  gameOpenInstallPage: (gameId) => complete(commands.gameOpenInstallPage(gameId)),
  sourceList: () => unwrap(commands.sourceList()),
  sourceSuggestions: () => unwrap(commands.sourceSuggestions()),
  sourcePickFolder: (platform) => unwrap(commands.sourcePickFolder(platform)),
  sourceAdd: (platform, mode, pickRef) => complete(commands.sourceAdd(platform, mode, pickRef)),
  sourceSetRoot: (platform, pickRef) => complete(commands.sourceSetRoot(platform, pickRef)),
  sourceSetEnabled: (platform, part, on) => complete(commands.sourceSetEnabled(platform, part, on)),
  sourceRescan: (platform) => complete(commands.sourceRescan(platform)),
  sourceRemove: (platform, deleteCredentials) => complete(commands.sourceRemove(platform, deleteCredentials)),
  onboardingDone: () => unwrap(commands.onboardingDone()),
  onboardingComplete: () => complete(commands.onboardingComplete()),
  accountStatusList: () => unwrap(commands.accountStatusList()),
  gameAchievements: (gameId: string) => unwrap(commands.gameAchievements(gameId)),
  accountConnect: (platform) => complete(commands.accountConnect(platform)),
  accountSetApiKey: (platform, key) => complete(commands.accountSetApiKey(platform, key)),
  accountConnectCancel: (platform) => complete(commands.accountConnectCancel(platform)),
  accountSetEnabled: (platform, enabled) => complete(commands.accountSetEnabled(platform, enabled)),
  accountDisconnect: (platform) => complete(commands.accountDisconnect(platform, false)),
  accountSync: (platform) => complete(commands.accountSync(platform)),
  accountSyncCancel: (platform) => complete(commands.accountSyncCancel(platform)),
  onAccountStatusChanged: (callback) => events.accountStatusChanged.listen(({ payload }) => callback(payload)),
  onSourceChanged: (callback) => events.sourceChanged.listen(() => callback()),
  onLibraryChanged: async (callback) => events.libraryChanged.listen(() => callback()),
  onAdapterStatusChanged: async (callback) => events.adapterStatusChanged.listen(() => callback()),
  // The status payload is not used: a reload returns the same status plus playtime (one source of truth).
  onGameStatusChanged: async (callback) => events.gameStatusChanged.listen(() => callback()),
  onSessionEnded: async (callback) => events.sessionEnded.listen((event) => callback(event.payload)),
};
