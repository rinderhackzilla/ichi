import { useEffect, useState } from 'react';
import { useLanguage, useTranslation } from '../shared/locale';
import { artworkUrl } from '../shared/ipc/artwork';

/** Top bar clock of the fullscreen mode; updates every 15 s. */
export function Clock() {
  const language = useLanguage();
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 15_000);
    return () => window.clearInterval(timer);
  }, []);
  return <time className="bp-clock" dateTime={now.toISOString()}>{new Intl.DateTimeFormat(language, { hour: '2-digit', minute: '2-digit' }).format(now)}</time>;
}

/** Controller and keyboard hints at the foot of the fullscreen mode (Big Picture). */
export function HintBar({ gamepad }: { gamepad: boolean }) {
  const t = useTranslation();
  const hints: [string, string][] = gamepad
    ? [['A', t('Auswählen', 'Select')], ['B', t('Zurück', 'Back')], ['LB RB', t('Bereich', 'Section')], ['☰', t('Desktop', 'Desktop')]]
    : [['↵', t('Auswählen', 'Select')], ['Esc', t('Zurück', 'Back')], ['← ↑ → ↓', t('Bewegen', 'Move')], ['Strg ↵', t('Direkt starten', 'Quick start')]];
  return (
    <footer className="bp-hints" aria-label={t('Steuerung', 'Controls')}>
      {hints.map(([key, label]) => <span key={key}><kbd>{key}</kbd>{label}</span>)}
    </footer>
  );
}

/** Blurred artwork of the focused game behind the fullscreen pages (tvOS top shelf / Big Picture backdrop). */
export function Ambient({ heroId, coverId }: { heroId: string | null; coverId: string | null }) {
  const id = heroId ?? coverId;
  const [shown, setShown] = useState(id);
  useEffect(() => {
    const timer = window.setTimeout(() => setShown(id), 160);
    return () => window.clearTimeout(timer);
  }, [id]);
  return (
    <div className="bp-ambient" aria-hidden="true">
      {shown && <img key={shown} src={artworkUrl(shown, 'w300')} alt="" decoding="async" draggable={false} />}
    </div>
  );
}

/** Whether a gamepad is connected (for the hint bar). */
export function useGamepadConnected() {
  const [connected, setConnected] = useState(() => typeof navigator !== 'undefined' && !!navigator.getGamepads && Array.from(navigator.getGamepads()).some(Boolean));
  useEffect(() => {
    const on = () => setConnected(true);
    const off = () => setConnected(typeof navigator !== 'undefined' && !!navigator.getGamepads && Array.from(navigator.getGamepads()).some(Boolean));
    window.addEventListener('gamepadconnected', on);
    window.addEventListener('gamepaddisconnected', off);
    return () => {
      window.removeEventListener('gamepadconnected', on);
      window.removeEventListener('gamepaddisconnected', off);
    };
  }, []);
  return connected;
}
