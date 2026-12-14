import { useCallback, useEffect, useRef, useState } from 'react';
import { useI18n } from '../shared/i18n';
import type { Api, SourcePlatform } from '../shared/ipc/api';
import { defaultVisibility, selectVisibleGames } from '../shared/library/select';
import type { LibraryData } from '../shared/library/useLibrary';
import type { Toast } from './useGameActions';

interface Notify {
  toast: (text: string, kind?: Toast['kind'], detailsFor?: string, action?: Toast['action']) => void;
  announce: (text: string) => void;
}

const codeOf = (error: unknown) => (error as { code?: string } | null)?.code ?? null;

/** Source management (ADR-0016). Nothing is shown ahead of the core: every change ends in a reload. */
export function useSourceActions(api: Api, notify: Notify, reload: () => Promise<void>, canEdit: boolean, data: LibraryData | null) {
  const { adapterErrorText, platformName, sources: text } = useI18n();
  const [busy, setBusy] = useState<ReadonlySet<SourcePlatform>>(new Set());
  const inFlight = useRef(new Set<SourcePlatform>());
  const [added, setAdded] = useState<ReadonlySet<SourcePlatform>>(new Set());
  const [errors, setErrors] = useState<Partial<Record<SourcePlatform, string>>>({});
  // "Nicht jetzt" lives only in memory: gone after a restart (Q4, RQ-SM5).
  const [dismissed, setDismissed] = useState<ReadonlySet<SourcePlatform>>(new Set());
  const { announce, toast } = notify;

  useEffect(() => {
    if (!data?.sources || added.size === 0) return;
    for (const source of data.sources) {
      if (!added.has(source.platform) || !source.configured || source.scanning || busy.has(source.platform)) continue;
      const count = selectVisibleGames(data.games, defaultVisibility, 'desktop').filter((game) => game.platform === source.platform).length;
      const message = text.added(platformName[source.platform], count);
      toast(message);
      setAdded((current) => new Set([...current].filter((platform) => platform !== source.platform)));
    }
  }, [added, busy, data, toast, text, platformName]);

  const setError = (platform: SourcePlatform, message: string | null) =>
    setErrors((current) => {
      const next = { ...current };
      if (message === null) delete next[platform];
      else next[platform] = message;
      return next;
    });

  /** One action per platform at a time (the core would also reject a second add, but never rely on that). */
  const run = useCallback(
    async (platform: SourcePlatform, action: () => Promise<boolean | void>, failure: string) => {
      const name = platformName[platform];
      if (!canEdit || inFlight.current.has(platform)) return;
      inFlight.current.add(platform);
      setBusy((current) => new Set(current).add(platform));
      setError(platform, null);
      try {
        return await action();
      } catch (error) {
        const code = codeOf(error);
        if (code === 'SOURCE_NOT_CONFIGURED') {
          toast(text.notConfigured(name));
        } else if (code === 'SOURCE_PATH_INVALID') {
          setError(platform, text.invalidFolder(name));
        } else {
          console.error(error);
          setError(platform, code === 'ADAPTER_UNAVAILABLE' ? adapterErrorText(name, code) : failure);
        }
      } finally {
        await reload();
        inFlight.current.delete(platform);
        setBusy((current) => {
          const next = new Set(current);
          next.delete(platform);
          return next;
        });
      }
    },
    [adapterErrorText, canEdit, platformName, reload, text, toast],
  );

  /** The folder dialog belongs to the core; the UI only sees an opaque reference. Null = cancelled or invalid (text shown). */
  const pick = useCallback(
    async (platform: SourcePlatform) => {
      const folder = await api.sourcePickFolder(platform);
      if (folder && !folder.valid) {
        setError(platform, text.invalidFolder(platformName[platform]));
        return null;
      }
      return folder;
    },
    [api, platformName, text],
  );

  const setEnabled = useCallback(
    (platform: SourcePlatform, on: boolean) =>
      run(platform, async () => (await api.sourceSetEnabled(platform, 'local', on), true), text.actionFailed(platformName[platform])).then((done) => {
        if (done && !on) notify.toast(text.hiding(platformName[platform]), 'info', undefined, { label: text.undo, run: () => void setEnabled(platform, true) });
      }),
    [api, notify, platformName, run, text],
  );

  return {
    canEdit,
    busy,
    errors,
    dismissed,
    /** A suggestion adds directly; otherwise the core's folder dialog asks for the folder first. */
    add: (platform: SourcePlatform, suggested: boolean) =>
      run(
        platform,
        async () => {
          const folder = suggested ? null : await pick(platform);
          if (!suggested && !folder) return false; // cancelled, or invalid with the text already shown
          await api.sourceAdd(platform, 'local', folder?.pickRef ?? null);
          setAdded((current) => new Set(current).add(platform));
          announce(text.added(platformName[platform]));
          return true;
        },
        text.addFailed(platformName[platform]),
      ),
    addAccountOnly: (platform: SourcePlatform) =>
      run(platform, () => api.sourceAdd(platform, 'accountOnly', null), text.addFailed(platformName[platform])),
    notNow: (platform: SourcePlatform) => setDismissed((current) => new Set(current).add(platform)),
    setEnabled,
    rescan: (platform: SourcePlatform) => run(platform, () => api.sourceRescan(platform), text.actionFailed(platformName[platform])),
    changeFolder: (platform: SourcePlatform) =>
      run(
        platform,
        async () => {
          const folder = await pick(platform);
          if (folder) await api.sourceSetRoot(platform, folder.pickRef);
        },
        text.actionFailed(platformName[platform]),
      ),
    useDetected: (platform: SourcePlatform) => run(platform, () => api.sourceSetRoot(platform, null), text.actionFailed(platformName[platform])),
    remove: (platform: SourcePlatform, deleteCredentials = false) =>
      run(
        platform,
        async () => {
          await api.sourceRemove(platform, deleteCredentials);
          setAdded((current) => new Set([...current].filter((pending) => pending !== platform)));
          notify.toast(text.removed(platformName[platform]));
        },
        text.actionFailed(platformName[platform]),
      ),
  };
}

export type SourceActions = ReturnType<typeof useSourceActions>;
