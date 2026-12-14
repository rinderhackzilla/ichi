import { useEffect } from 'react';
import type { UserPreferences } from './ipc/api';

/** ADR-0017: theme, accent, transparency, motion, text size and mode as data attributes on <html>; tokens.css reacts to them. */
export function useAppearance(preferences: Pick<UserPreferences, 'theme' | 'accent' | 'reduceTransparency' | 'reduceMotion' | 'textScale'>, fullscreen: boolean) {
  const { theme, accent, reduceTransparency, reduceMotion, textScale } = preferences;
  useEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = theme;
    root.dataset.accent = accent;
    root.dataset.mode = fullscreen ? 'fullscreen' : 'desktop';
    if (reduceTransparency) root.dataset.transparency = 'reduced';
    else delete root.dataset.transparency;
    if (reduceMotion) root.dataset.motion = 'reduced';
    else delete root.dataset.motion;
    if (textScale === 'normal') delete root.dataset.scale;
    else root.dataset.scale = textScale;
  }, [theme, accent, reduceTransparency, reduceMotion, textScale, fullscreen]);

  // With a larger text size the body is zoomed. Engines disagree on whether viewport units are zoomed too, but
  // pixel lengths always are; so the window height goes in as pixels and the shell divides it by the zoom.
  useEffect(() => {
    if (textScale === 'normal') return;
    const root = document.documentElement;
    const measure = () => root.style.setProperty('--window-height', `${window.innerHeight}px`);
    measure();
    window.addEventListener('resize', measure);
    return () => {
      window.removeEventListener('resize', measure);
      root.style.removeProperty('--window-height');
    };
  }, [textScale]);
}
