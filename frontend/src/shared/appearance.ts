import { useEffect } from 'react';
import type { UserPreferences } from './ipc/api';

/** ADR-0017: theme, accent, transparency and mode as data attributes on <html>; tokens.css reacts to them. */
export function useAppearance(preferences: Pick<UserPreferences, 'theme' | 'accent' | 'reduceTransparency'>, fullscreen: boolean) {
  const { theme, accent, reduceTransparency } = preferences;
  useEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = theme;
    root.dataset.accent = accent;
    root.dataset.mode = fullscreen ? 'fullscreen' : 'desktop';
    if (reduceTransparency) root.dataset.transparency = 'reduced';
    else delete root.dataset.transparency;
  }, [theme, accent, reduceTransparency, fullscreen]);
}
