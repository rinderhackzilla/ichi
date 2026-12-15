import { useCallback, useEffect, useRef, useState } from 'react';
import type { AdapterStatusDto, Api, AppStatusDto, GameDto, SourceDto } from '../ipc/api';

export interface LibraryData {
  games: GameDto[];
  adapters: AdapterStatusDto[];
  /** null when the sources request fails, without blocking the library. */
  sources: SourceDto[] | null;
}

export function useLibrary(api: Api) {
  const [data, setData] = useState<LibraryData | null>(null);
  const [failed, setFailed] = useState(false);
  const [appStatus, setAppStatus] = useState<AppStatusDto | null>(null);
  // null = unknown or unavailable: no onboarding is shown then.
  const [onboardingDone, setOnboardingDone] = useState<boolean | null>(null);
  const latest = useRef(0);

  const reload = useCallback(async () => {
    const request = ++latest.current;
    try {
      const [games, adapters, sources, suggestions] = await Promise.all([
        api.libraryList(),
        api.adapterStatusList(),
        api.sourceList().catch((error) => (console.error(error), null)),
        api.sourceSuggestions().catch((error) => (console.error(error), null)),
      ]);
      if (request !== latest.current) return; // a newer request overtook this one
      const activePlatforms = sources?.filter((source) => source.configured && source.localEnabled).map((source) => source.platform);
      setData({
        games,
        adapters: activePlatforms ? adapters.filter((adapter) => activePlatforms.some((platform) => platform === adapter.platform)) : adapters,
        sources: sources?.map((source) => ({
          ...source,
          suggested: source.suggested && (suggestions?.some((suggestion) => suggestion.platform === source.platform && suggestion.detectedRoot === source.detectedRoot) ?? true),
        })) ?? null,
      });
      setFailed(false);
    } catch (error) {
      console.error(error);
      if (request === latest.current) setFailed(true); // keep the last known data
    }
  }, [api]);

  useEffect(() => {
    let active = true;
    const subscriptions = [api.onLibraryChanged(reload), api.onAdapterStatusChanged(reload), api.onGameStatusChanged(reload), api.onSourceChanged(reload)];
    // Load only after listening, so a change in between is not lost.
    void Promise.allSettled(subscriptions).then((results) => {
      for (const result of results) {
        if (result.status === 'rejected') console.error(result.reason);
      }
      if (active) void reload();
    });
    api.appStatus().then(
      (status) => active && setAppStatus(status),
      (error) => console.error(error),
    );
    api.onboardingDone().then(
      (done) => active && setOnboardingDone(done),
      (error) => console.error(error),
    );
    return () => {
      active = false;
      latest.current++;
      subscriptions.forEach((subscription) => subscription.then((unlisten) => unlisten(), () => {}));
    };
  }, [api, reload]);

  return { data, failed, appStatus, onboardingDone, setOnboardingDone, reload };
}
