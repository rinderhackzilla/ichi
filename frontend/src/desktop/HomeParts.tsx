// Shared pieces of the "Stille Bühne" Home (desktop Start and Big Picture Home, docs/design/concepts/home): the
// ownership marks, the stage's one action, and the data both pages read. Only data ICHI has; a missing piece is
// left out by the page, never filled with an example.
import { useMemo, type ReactNode } from 'react';
import { useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, SteamWishEntry, StoreDetails, UserPreferences } from '../shared/ipc/api';
import { RECENT_DAYS, tasteSeeds } from '../shared/library/taste';
import { rankForYou, unplayedGames, type ForYouPick } from '../shared/library/home';
import { isInstalled, titleKey } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { readFeedback, useStoreDetailsBatch, type DetailRequest } from './discoverData';
import { useSteamWishlist } from './Discover';
import { useStoreValue } from './Store';
import { canOpenInstallPage, launcherOf, primaryAction, type useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;
type T = ReturnType<typeof useTranslation>;

/** "142 Std." / "45 Min." (rounded, the stage is not a statistics page). */
export function hoursText(minutes: number, t: T): string {
  if (minutes < 60) return t(`${Math.max(1, Math.round(minutes))} Min.`, `${Math.max(1, Math.round(minutes))} min`);
  const hours = Math.round(minutes / 6) / 10;
  const value = hours >= 10 ? String(Math.round(hours)) : String(hours).replace('.', t(',', '.'));
  return t(`${value} Std.`, `${value} h`);
}

/**
 * Ownership by shape, never by colour alone (concept §7): ● installed, ○ owned but not installed, ◇ wishlist.
 * ◐ (subscription) has no source in ICHI yet, so it is never shown. The label always says it in words.
 */
export type OwnershipKind = 'installed' | 'owned' | 'wish';
export function Ownership({ kind, children }: { kind: OwnershipKind; children?: ReactNode }) {
  return <span className="own-mark" data-kind={kind} aria-hidden={children ? undefined : true}>{children}</span>;
}
export const ownershipOf = (game: GameDto): OwnershipKind => isInstalled(game) ? 'installed' : 'owned';

/** The game's one action on the stage and on Big Picture tiles: play, switch to it, retry, or install in its launcher. */
export function useStageAction(actions: Actions) {
  const { ui } = useI18n();
  return (game: GameDto): { label: string; kind: 'launch' | 'focus' | 'retry' | 'install' | 'wait'; run: () => void; disabled: boolean } | null => {
    const busy = actions.busy.has(game.gameId);
    if (game.status === 'launching') return { label: ui.launching, kind: 'wait', run: () => {}, disabled: true };
    const action = primaryAction(game);
    if (action) {
      const label = action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : game.lastPlayedAt ? ui.continuePlaying : ui.play;
      return { label, kind: action, run: () => actions.run(game), disabled: busy };
    }
    if (canOpenInstallPage(game)) {
      return { label: ui.installIn(launcherOf(game) ?? game.platform), kind: 'install', run: () => void actions.openInstallPage(game), disabled: busy };
    }
    return null;
  };
}

/** The line under a game on the stage: playtime, platform, ownership. */
export function useGameFacts() {
  const t = useTranslation();
  const { sourceName } = useI18n();
  return (game: GameDto) => ({
    played: game.playtimeMinutes && game.playtimeMinutes > 0 ? hoursText(game.playtimeMinutes, t) : null,
    platform: sourceName[game.platform],
    ownership: ownershipOf(game),
    ownershipLabel: isInstalled(game) ? t('Installiert', 'Installed') : t('Im Besitz · nicht installiert', 'Owned · not installed'),
  });
}

/** The reason under a "Für dich" pick, in one sentence, from what ICHI knows; nothing when it knows nothing. */
export function useForYouReason() {
  const t = useTranslation();
  const language = useLanguage();
  return (pick: ForYouPick): string | null => {
    const anchor = pick.reason.anchor;
    if (!anchor) return null;
    const seed = anchor.seed;
    const why = seed.reasons.includes('playtime') && seed.game.playtimeMinutes
      ? t(`das du ${hoursText(seed.game.playtimeMinutes, t)} gespielt hast`, `which you played for ${hoursText(seed.game.playtimeMinutes, t)}`)
      : seed.reasons.includes('favorite') ? t('einer deiner Favoriten', 'one of your favourites')
        : t('das du zuletzt gespielt hast', 'which you played lately');
    const list = new Intl.ListFormat(language, { type: 'conjunction' }).format(anchor.genres.slice(0, 2));
    if (anchor.developer) {
      return t(`Vom Studio hinter ${seed.game.displayTitle} (${anchor.developer}), ${why}.`, `From the studio behind ${seed.game.displayTitle} (${anchor.developer}), ${why}.`);
    }
    return t(`Ähnlich wie ${seed.game.displayTitle}, ${why}: ${list}.`, `Like ${seed.game.displayTitle}, ${why}: ${list}.`);
  };
}

/** Steam wishlist entries (Store module on) and what was kept in ICHI's Discover, without what the user owns. */
export interface WishEntry { appId: number; name: string; image: string | null; steam: boolean; details: StoreDetails | null | undefined }

const FOR_YOU_LIMIT = 10;
const WISH_LIMIT = 8;

/**
 * What the Home pages read besides the library: ICHI's sessions (taste and the week), the Steam pages of the games
 * that carry the taste and of the unplayed candidates (only with the Store module), and the wishlists.
 */
export function useHomeData(api: Api, visible: GameDto[], collections: Collection[], preferences: UserPreferences, excludeId: string | null | undefined, wishlist: boolean) {
  const language = useLanguage();
  const store = preferences.showStore;
  // Refreshed whenever a game was played (its last-played time moves).
  const latest = visible.reduce((max, game) => game.lastPlayedAt && game.lastPlayedAt > max ? game.lastPlayedAt : max, '');
  const sessions = useStoreValue(() => api.playHistory(null, RECENT_DAYS), `home-sessions:${latest}:${visible.length}`);
  const seeds = useMemo(() => tasteSeeds(visible, sessions ?? [], collections), [visible, sessions, collections]);
  const candidates = useMemo(() => unplayedGames(visible, excludeId, FOR_YOU_LIMIT), [visible, excludeId]);

  const steamWish = useSteamWishlist(api, store && wishlist);
  const local = useMemo(() => wishlist ? readFeedback().wishlist : [], [wishlist]);
  const steamEntries: SteamWishEntry[] = steamWish.state === 'ready' ? steamWish.entries.slice(0, 30) : [];

  const requests = useMemo((): DetailRequest[] => {
    if (!store) return [];
    const list: DetailRequest[] = [];
    for (const game of [...seeds.map(seed => seed.game), ...candidates]) {
      if (!list.some(request => request.key === `game:${game.gameId}`)) list.push({ key: `game:${game.gameId}`, target: { gameId: game.gameId } });
    }
    for (const appId of new Set([...steamEntries.map(entry => entry.appId), ...local.map(entry => entry.appId)])) list.push({ key: `app:${appId}`, target: { appId } });
    return list;
  }, [store, seeds, candidates, steamEntries.map(entry => entry.appId).join(','), local]);
  const batch = useStoreDetailsBatch(api, requests, language);
  const gameDetails = (gameId: string) => store ? batch.get(`game:${gameId}`) : null;
  const seedsDone = seeds.every(seed => gameDetails(seed.game.gameId) !== undefined);
  const candidatesDone = candidates.every(game => gameDetails(game.gameId) !== undefined);
  // Ranked once the pages it compares have arrived, so the pick does not jump while Steam answers.
  const forYou = useMemo(() => rankForYou(candidates, seedsDone && candidatesDone ? seeds : [], gameDetails),
    [candidates, seeds, seedsDone, candidatesDone, store]);

  const owned = useMemo(() => new Set(visible.filter(game => !game.isTechnical).map(game => titleKey(game.displayTitle))), [visible]);
  const wishes = useMemo((): WishEntry[] => {
    if (!wishlist) return [];
    const entries: WishEntry[] = [];
    const add = (appId: number, name: string, image: string | null, steam: boolean) => {
      if (entries.some(entry => entry.appId === appId)) return;
      const details = store ? batch.get(`app:${appId}`) : null;
      const title = details?.name || name;
      // A game the user owns never appears as a wish too (concept: owned and wished stay apart).
      if (title && owned.has(titleKey(title))) return;
      entries.push({ appId, name: title, image: details?.headerImage ?? image, steam, details });
    };
    for (const entry of steamEntries) add(entry.appId, '', null, true);
    for (const entry of local) add(entry.appId, entry.name, entry.image, false);
    return entries.filter(entry => entry.name || entry.details === undefined).slice(0, WISH_LIMIT);
  }, [wishlist, steamEntries.map(entry => entry.appId).join(','), local, owned, store, batch.done]);

  return { sessions, seeds, forYou, wishes, steamWish, gameDetails };
}
