import { useEffect, useRef, useState } from 'react';
import { useTranslation } from '../shared/locale';
import { Icon } from './Icons';

// shortcut: the on-screen keyboard switch lives in localStorage, not in UserPreferences; move it there with the next preferences change.
const KEY = 'ichi.tvKeyboard';
const read = () => { try { return localStorage.getItem(KEY) !== 'off'; } catch { return true; } };
const listeners = new Set<(on: boolean) => void>();

export function useTvKeyboard(): [boolean, (on: boolean) => void] {
  const [on, setOn] = useState(read);
  useEffect(() => { listeners.add(setOn); return () => { listeners.delete(setOn); }; }, []);
  const set = (next: boolean) => {
    try { localStorage.setItem(KEY, next ? 'on' : 'off'); } catch { /* private mode: keep it for this session */ }
    listeners.forEach(listener => listener(next));
  };
  return [on, set];
}

// Eleven keys per row, so the keyboard is an even grid; ":" and "-" are common in game titles.
const ROWS = ['1234567890ß', 'qwertzuiopü', 'asdfghjklöä', 'yxcvbnm.-:\''];

/**
 * Big Picture library search (owner 2026-12-20): a real field in the main area that filters as you type, and an
 * on-screen keyboard for the controller when it is switched on (Settings → Controls).
 */
export function TvSearch({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const t = useTranslation();
  const [keyboardOn] = useTvKeyboard();
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const close = (refocus: boolean) => { setOpen(false); if (refocus) field.current?.focus(); };
  const type = (text: string) => onChange(value + text);

  return (
    <div ref={box} className="tv-search" data-open={open || undefined}
      onBlur={event => { if (!box.current?.contains(event.relatedTarget as Node | null)) setOpen(false); }}
      onKeyDown={event => { if (event.key === 'Escape' && open) { event.stopPropagation(); close(true); } }}>
      <label className="tv-search-field">
        <Icon name="search" />
        <input ref={field} type="search" value={value} placeholder={t('Bibliothek durchsuchen', 'Search the library')}
          aria-label={t('Bibliothek durchsuchen', 'Search the library')} onChange={event => onChange(event.target.value)}
          onFocus={() => keyboardOn && setOpen(true)} onClick={() => keyboardOn && setOpen(true)} />
        {value && <button type="button" className="tv-search-clear" onClick={() => { onChange(''); field.current?.focus(); }} aria-label={t('Suche leeren', 'Clear search')}>×</button>}
      </label>
      {open && (
        <div className="tv-keyboard" role="group" aria-label={t('Bildschirmtastatur', 'On-screen keyboard')}>
          {ROWS.map(row => (
            <div key={row} className="tv-key-row">
              {[...row].map(char => <button key={char} type="button" className="tv-key" onClick={() => type(char)}>{char}</button>)}
            </div>
          ))}
          <div className="tv-key-row">
            <button type="button" className="tv-key action space" onClick={() => type(' ')}>{t('Leerzeichen', 'Space')}</button>
            <button type="button" className="tv-key action" onClick={() => onChange(value.slice(0, -1))} aria-label={t('Löschen', 'Backspace')}>⌫</button>
            <button type="button" className="tv-key action" onClick={() => onChange('')}>{t('Leeren', 'Clear')}</button>
            <button type="button" className="tv-key action done" onClick={() => close(true)}>{t('Fertig', 'Done')}</button>
          </div>
        </div>
      )}
    </div>
  );
}

/** Settings → Controls: the switch for the on-screen keyboard. */
export function TvKeyboardSetting() {
  const t = useTranslation();
  const [on, setOn] = useTvKeyboard();
  return (
    <label className="settings-row">
      <span>{t('Bildschirmtastatur im Vollbild', 'On-screen keyboard in fullscreen')}</span>
      <input type="checkbox" role="switch" checked={on} onChange={event => setOn(event.target.checked)} />
    </label>
  );
}
