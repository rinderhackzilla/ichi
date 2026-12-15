import type { Api, SettingsDto, UserPreferences } from './ipc/api';
import { useCallback, useEffect, useRef, useState } from 'react';

export const defaultPreferences: UserPreferences = {
  language: 'de', startupMode: 'windowed', minimizeBehavior: 'keepMode',
  libraryView: 'grid', librarySort: 'name', defaultPlatforms: [], installedOnly: false, favoritesOnly: false,
  showTechnicalComponents: false, showHidden: false, continuePlaying: true, continuePlayingLimit: 12, coverSize: 'comfortable',
  marketData: true, theme: 'graphite', accent: 'blue', reduceTransparency: false,
  reduceMotion: false, textScale: 'normal', startView: 'home', friendAlerts: true, showStore: true,
  freeGames: true, uiSounds: false, suggestMode: 'mixed', collectionShelves: true, corners: 'standard', coverGlow: false,
  howLongToBeat: true, soundPack: 'builtin:ichi', uiVolume: 60, menuMusic: false, musicVolume: 40,
  pageLayouts: { start: [], home: [], game: [] }, platformBadges: true,
};

export function useSettings(api: Api) {
  const [settings, setSettings] = useState<SettingsDto | null>(null);
  const [error, setError] = useState<'load' | 'save' | null>(null);
  const [saving, setSaving] = useState(false);
  const savingRef = useRef(false);

  const read = useCallback(async () => {
    setError(null);
    try {
      setSettings(await api.settingsGet());
    } catch {
      setError('load');
    }
  }, [api]);

  useEffect(() => { void read(); }, [read]);

  const update = async (changes: Partial<UserPreferences>) => {
    if (!settings || savingRef.current) return;
    const preferences = { ...settings.preferences, ...changes };
    savingRef.current = true;
    setSaving(true);
    setError(null);
    try {
      await api.settingsSet(preferences);
      setSettings(previous => previous && { ...previous, preferences });
    } catch {
      setError('save');
    } finally {
      savingRef.current = false;
      setSaving(false);
    }
  };

  return { settings, preferences: settings?.preferences ?? defaultPreferences, error, saving, read, update };
}
