import { getCurrentWindow } from '@tauri-apps/api/window';
import { useTranslation } from '../shared/locale';

/** Immersive title bar (owner 2026-12-20): no native frame; the bar is the drag region, these are the window buttons. */
export function WindowControls() {
  const t = useTranslation();
  const run = (action: 'minimize' | 'toggleMaximize' | 'close') => () => {
    try { void getCurrentWindow()[action](); } catch { /* not inside Tauri (tests, browser preview) */ }
  };
  return (
    <div className="window-controls">
      <button type="button" className="window-button" title={t('Fenster minimieren', 'Minimize window')} onClick={run('minimize')}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2 6h8" /></svg>
      </button>
      <button type="button" className="window-button" title={t('Fenster maximieren', 'Maximize window')} onClick={run('toggleMaximize')}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><rect x="2.5" y="2.5" width="7" height="7" rx="1" /></svg>
      </button>
      <button type="button" className="window-button close" title={t('Fenster schließen', 'Close window')} onClick={run('close')}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6" /></svg>
      </button>
    </div>
  );
}
