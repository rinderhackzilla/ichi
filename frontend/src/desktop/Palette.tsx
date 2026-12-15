// Quick search (Ctrl+K): jump to any game or section, start a game with Ctrl+Enter.
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import type { GameDto } from '../shared/ipc/api';
import { useI18n } from '../shared/i18n';
import { useTranslation } from '../shared/locale';
import { CoverArt } from './CoverArt';
import { PlatformLogo } from './PlatformLogo';

export interface PaletteCommand {
  id: string;
  label: string;
  /** Extra words that should find the command. */
  keywords?: string;
  run: () => void;
}

type Entry = { kind: 'game'; game: GameDto } | { kind: 'command'; command: PaletteCommand };

const fold = (text: string) => text.toLocaleLowerCase('de').normalize('NFD').replace(/[̀-ͯ]/g, '');

/** 0 = no match; higher is better. Every word of the query has to appear. */
export function matchScore(text: string, query: string): number {
  const haystack = fold(text);
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return 1;
  if (!words.every(word => haystack.includes(word))) return 0;
  if (haystack.startsWith(words.join(' '))) return 3;
  return haystack.split(/[\s:·\-–]+/).some(part => part.startsWith(words[0])) ? 2 : 1;
}

export function paletteEntries(games: GameDto[], commands: PaletteCommand[], query: string, limit = 9): Entry[] {
  const gameHits = games
    .map(game => ({ game, score: matchScore(game.displayTitle, query) }))
    .filter(hit => hit.score > 0)
    .sort((a, b) => b.score - a.score || (b.game.lastPlayedAt ?? '').localeCompare(a.game.lastPlayedAt ?? '') || a.game.sortTitle.localeCompare(b.game.sortTitle))
    .slice(0, query.trim() ? limit : 5)
    .map(hit => ({ kind: 'game' as const, game: hit.game }));
  const commandHits = commands
    .filter(command => matchScore(`${command.label} ${command.keywords ?? ''}`, query) > 0)
    .map(command => ({ kind: 'command' as const, command }));
  return [...gameHits, ...commandHits];
}

export function usePaletteShortcut(onOpen: () => void, enabled = true) {
  useEffect(() => {
    if (!enabled) return;
    const handler = (event: globalThis.KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        onOpen();
      }
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [onOpen, enabled]);
}

export function CommandPalette({ games, commands, onOpenGame, onPlayGame, onClose }: {
  games: GameDto[];
  commands: PaletteCommand[];
  onOpenGame: (gameId: string) => void;
  onPlayGame: (game: GameDto) => void;
  onClose: () => void;
}) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const entries = useMemo(() => paletteEntries(games, commands, query), [games, commands, query]);
  const current = Math.min(active, Math.max(entries.length - 1, 0));

  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    input.current?.focus();
    return () => previous?.focus?.({ preventScroll: true });
  }, []);
  useEffect(() => { setActive(0); }, [query]);

  const choose = (entry: Entry | undefined, play: boolean) => {
    if (!entry) return;
    onClose();
    if (entry.kind === 'command') entry.command.run();
    else if (play) onPlayGame(entry.game);
    else onOpenGame(entry.game.gameId);
  };
  const keyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (entries.length) setActive((current + (event.key === 'ArrowDown' ? 1 : entries.length - 1)) % entries.length);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      choose(entries[current], event.ctrlKey || event.metaKey);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    }
  };
  const id = (index: number) => `palette-option-${index}`;

  return (
    <div className="palette-backdrop" onMouseDown={event => { if (event.target === event.currentTarget) onClose(); }}>
      <div className="palette" role="dialog" aria-modal="true" aria-label={t('Schnellsuche', 'Quick search')}>
        <input ref={input} className="palette-input" type="search" value={query} placeholder={t('Spiel oder Bereich suchen …', 'Search a game or section…')}
          role="combobox" aria-expanded="true" aria-controls="palette-list" aria-activedescendant={entries.length ? id(current) : undefined}
          onChange={event => setQuery(event.target.value)} onKeyDown={keyDown} />
        <ul id="palette-list" className="palette-list" role="listbox" aria-label={t('Treffer', 'Results')}>
          {entries.map((entry, index) => (
            <li key={entry.kind === 'game' ? entry.game.gameId : entry.command.id} id={id(index)} role="option" aria-selected={index === current}
              className={index === current ? 'active' : undefined} onMouseEnter={() => setActive(index)} onClick={event => choose(entry, event.ctrlKey || event.metaKey)}>
              {entry.kind === 'game' ? (
                <>
                  <span className="palette-thumb"><CoverArt coverId={entry.game.coverId} title={entry.game.displayTitle} /></span>
                  <span className="palette-label">{entry.game.displayTitle}<small><PlatformLogo platform={entry.game.platform} size={12} /> {sourceName[entry.game.platform]}</small></span>
                  <span className="palette-hint">{entry.game.installState === 'installed' ? t('Strg+Enter startet', 'Ctrl+Enter plays') : ''}</span>
                </>
              ) : (
                <>
                  <span className="palette-thumb palette-command" aria-hidden="true">›</span>
                  <span className="palette-label">{entry.command.label}</span>
                </>
              )}
            </li>
          ))}
          {entries.length === 0 && <li className="palette-empty" role="presentation">{t('Nichts gefunden.', 'Nothing found.')}</li>}
        </ul>
      </div>
    </div>
  );
}
