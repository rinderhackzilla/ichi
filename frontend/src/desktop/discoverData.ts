// Data for Discover iteration 2: what the user told Discover, and Steam Store details of many apps at once.
import { useCallback, useEffect, useState } from 'react';
import type { Api, StoreDetails, StoreTarget } from '../shared/ipc/api';
import { emptyFeedback, type DiscoverFeedback } from '../shared/library/taste';

/**
 * "Interessiert mich", "Nicht interessiert", the wishlist and genre wishes are kept in this app's web storage
 * (WebView2 keeps it with ICHI's profile), not in ICHI's database: the backend has no place for them yet. They are
 * ICHI's own and never sent to Steam.
 */
export const FEEDBACK_KEY = 'ichi.discover.feedback.v1';

const numbers = (value: unknown) => Array.isArray(value) ? value.filter((entry): entry is number => Number.isInteger(entry) && entry > 0) : [];
const words = (value: unknown) => Array.isArray(value) ? value.filter((entry): entry is string => typeof entry === 'string' && entry.length > 0 && entry.length < 80) : [];

export function readFeedback(storage: Pick<Storage, 'getItem'> | null = safeStorage()): DiscoverFeedback {
  try {
    const raw = storage?.getItem(FEEDBACK_KEY);
    if (!raw) return emptyFeedback;
    const value = JSON.parse(raw) as Partial<Record<keyof DiscoverFeedback, unknown>>;
    const wishlist = Array.isArray(value.wishlist) ? value.wishlist.flatMap(entry => {
      const item = entry as { appId?: unknown; name?: unknown; image?: unknown };
      return Number.isInteger(item.appId) && typeof item.name === 'string'
        ? [{ appId: item.appId as number, name: item.name.slice(0, 200), image: typeof item.image === 'string' ? item.image : null }] : [];
    }) : [];
    return { interested: numbers(value.interested), dismissed: numbers(value.dismissed), wishlist, more: words(value.more), less: words(value.less) };
  } catch {
    return emptyFeedback;
  }
}

function safeStorage(): Storage | null {
  try { return typeof localStorage === 'undefined' ? null : localStorage; } catch { return null; }
}

export function useDiscoverFeedback(): [DiscoverFeedback, (change: (current: DiscoverFeedback) => DiscoverFeedback) => void] {
  const [feedback, setFeedback] = useState(() => readFeedback());
  const update = useCallback((change: (current: DiscoverFeedback) => DiscoverFeedback) => {
    setFeedback(current => {
      const next = change(current);
      try { safeStorage()?.setItem(FEEDBACK_KEY, JSON.stringify(next)); } catch (error) { console.error(error); }
      return next;
    });
  }, []);
  return [feedback, update];
}

/** Toggles `id` in a list field of the feedback; `except` is removed at the same time (interested vs. not interested). */
export const toggle = <K extends 'interested' | 'dismissed' | 'more' | 'less'>(feedback: DiscoverFeedback, field: K, id: DiscoverFeedback[K][number], except?: Exclude<'interested' | 'dismissed' | 'more' | 'less', K>): DiscoverFeedback => {
  const list = feedback[field] as (typeof id)[];
  const next = { ...feedback, [field]: list.includes(id) ? list.filter(entry => entry !== id) : [...list, id] };
  if (except) next[except] = (feedback[except] as (typeof id)[]).filter(entry => entry !== id) as never;
  return next;
};

export interface DetailRequest { key: string; target: StoreTarget }

/** Store details per request key and language, for the whole session; the backend caches them too (6 h). */
const detailCache = new Map<string, StoreDetails | null>();
/** Requests at once; the backend spaces Steam calls anyway (300 ms) and answers known pages from its disk cache. */
const PARALLEL = 4;

/**
 * Store details of many apps and library games. `get` is `undefined` while a request is open, `null` when Steam has no
 * page (or the request failed). Results arrive one by one, so the page can show the progress honestly.
 */
export function useStoreDetailsBatch(api: Api, requests: DetailRequest[], language: string) {
  const [, setTick] = useState(0);
  const signature = requests.map(request => request.key).join('|');
  useEffect(() => {
    let live = true;
    const queue = requests.filter(request => !detailCache.has(`${language}:${request.key}`));
    if (!queue.length) return;
    let next = 0;
    const work = async () => {
      while (live && next < queue.length) {
        const request = queue[next++];
        const cacheKey = `${language}:${request.key}`;
        try {
          detailCache.set(cacheKey, await api.store.details(request.target, language as 'de' | 'en'));
        } catch (error) {
          console.error(error);
          detailCache.set(cacheKey, null);
        }
        if (live) setTick(tick => tick + 1);
      }
    };
    for (let i = 0; i < PARALLEL; i += 1) void work();
    return () => { live = false; };
    // `signature` names the requests; the array is rebuilt on every render.
  }, [api, signature, language]);
  const get = (key: string) => detailCache.get(`${language}:${key}`);
  const done = requests.filter(request => detailCache.has(`${language}:${request.key}`)).length;
  return { get, done, total: requests.length };
}

/** Test helper: forget loaded details between tests. */
export const clearDetailCache = () => detailCache.clear();
