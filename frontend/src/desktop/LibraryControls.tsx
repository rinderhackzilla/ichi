import { useEffect, useRef, useState } from 'react';
import { useI18n } from '../shared/i18n';
import type { Collection, GameDto } from '../shared/ipc/api';
import { useTranslation } from '../shared/locale';
import type { LibraryQuery, LibrarySortMode } from '../shared/library/select';
import { Icon } from './Icons';
import { PlatformLogo } from './PlatformLogo';

/**
 * Library controls (continues the Home page): a row of views (all games, favorites, the user's collections) and one
 * quiet toolbar with text search, the installed switch, the platform menu and the sort order.
 */
export function LibraryControls({ games, collections = [], query, onChange }: { games: GameDto[]; collections?: Collection[]; query: LibraryQuery; onChange: (query: LibraryQuery) => void }) {
  const { sourceName, status, ui } = useI18n();
  const t = useTranslation();
  const platforms = (['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'] as const).filter(platform => games.some(game => game.platform === platform));
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!open) return;
    const close = (event: Event) => {
      if (event instanceof KeyboardEvent ? event.key === 'Escape' : !box.current?.contains(event.target as Node)) setOpen(false);
    };
    window.addEventListener('pointerdown', close);
    window.addEventListener('keydown', close);
    return () => {
      window.removeEventListener('pointerdown', close);
      window.removeEventListener('keydown', close);
    };
  }, [open]);
  // Ctrl+F jumps to the search while the library is open (Ctrl+K stays the global quick search).
  useEffect(() => {
    const find = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f' && !event.altKey) {
        event.preventDefault();
        search.current?.focus();
        search.current?.select();
      }
    };
    window.addEventListener('keydown', find);
    return () => window.removeEventListener('keydown', find);
  }, []);
  const chosen = query.platforms.length === 0 ? t('Alle', 'All')
    : query.platforms.length === 1 ? sourceName[query.platforms[0]] : t(`${query.platforms.length} gewählt`, `${query.platforms.length} selected`);
  const sorts: [LibrarySortMode, string][] = [
    ['name', ui.sortName],
    ['lastPlayed', ui.lastPlayed],
    ['playtime', t('Meistgespielt', 'Most played')],
    ['added', t('Zuletzt hinzugefügt', 'Recently added')],
  ];
  const view = (favoritesOnly: boolean, collection: string | null) => onChange({ ...query, favoritesOnly, collection });

  return (
    <div className="library-controls">
      <div className="library-views" role="group" aria-label={t('Ansicht', 'View')}>
        <button type="button" aria-pressed={!query.favoritesOnly && !query.collection} onClick={() => view(false, null)}>{ui.allGames}</button>
        <button type="button" aria-pressed={query.favoritesOnly} onClick={() => view(!query.favoritesOnly, null)}>
          <span className="view-star" aria-hidden="true">★</span>{ui.favorites}
        </button>
        {collections.map(collection => (
          <button key={collection.id} type="button" aria-pressed={query.collection === collection.id}
            onClick={() => view(false, query.collection === collection.id ? null : collection.id)}>{collection.name}</button>
        ))}
      </div>
      <div className="library-filters">
        <label className="library-search">
          <Icon name="search" />
          <span className="sr-only">{t('In der Bibliothek suchen', 'Search the library')}</span>
          <input ref={search} type="search" value={query.search ?? ''} placeholder={t('In der Bibliothek suchen', 'Search the library')}
            onChange={event => onChange({ ...query, search: event.target.value })}
            onKeyDown={event => {
              if (event.key === 'Escape' && query.search) {
                event.preventDefault();
                event.stopPropagation();
                onChange({ ...query, search: '' });
              }
            }} />
          <kbd className="search-kbd" aria-hidden="true">{t('Strg F', 'Ctrl F')}</kbd>
        </label>
        <div className="segment" role="group" aria-label={t('Anzeigen', 'Show')}>
          <label className="segment-item"><input type="checkbox" checked={query.installedOnly} onChange={event => onChange({ ...query, installedOnly: event.target.checked })} />{status.installed}</label>
        </div>
        {platforms.length > 1 && (
          <div className="filter-menu" ref={box}>
            <button type="button" className="text-menu" aria-expanded={open} aria-haspopup="true" onClick={() => setOpen(!open)}>
              {t('Plattform', 'Platform')} <b>{chosen}</b><span className="chevron" aria-hidden="true" />
            </button>
            {open && (
              <div className="platform-filters menu" role="group" aria-label={ui.platforms}>
                {platforms.map(platform => {
                  const checked = query.platforms.includes(platform);
                  return (
                    <button key={platform} type="button" aria-pressed={checked} onClick={() => onChange({
                      ...query, platforms: checked ? query.platforms.filter(item => item !== platform) : [...query.platforms, platform],
                    })}><PlatformLogo platform={platform} />{sourceName[platform]}<span className="check" aria-hidden="true">{checked ? '✓' : ''}</span></button>
                  );
                })}
              </div>
            )}
          </div>
        )}
        <label className="text-menu library-sort">{ui.sortBy}
          <select value={query.sort} onChange={event => onChange({ ...query, sort: sorts.find(([id]) => id === event.target.value)?.[0] ?? 'name' })}>
            {sorts.map(([id, label]) => <option key={id} value={id}>{label}</option>)}
          </select>
        </label>
      </div>
    </div>
  );
}
