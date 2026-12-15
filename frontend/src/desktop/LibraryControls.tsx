import { useEffect, useRef, useState } from 'react';
import { useI18n } from '../shared/i18n';
import type { Collection, GameDto } from '../shared/ipc/api';
import { isInstalled, isUnplayed, type LibraryQuery, type LibrarySortMode } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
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
  const language = useLanguage();
  const count = (value: number) => <span className="segment-count" aria-hidden="true">{value.toLocaleString(language)}</span>;
  const real = games.filter(game => !game.isTechnical);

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
          <label className="segment-item"><input type="checkbox" checked={query.installedOnly} onChange={event => onChange({ ...query, installedOnly: event.target.checked })} />{status.installed}{count(real.filter(isInstalled).length)}</label>
          <label className="segment-item"><input type="checkbox" checked={!!query.unplayedOnly} onChange={event => onChange({ ...query, unplayedOnly: event.target.checked })} />{t('Ungespielt', 'Unplayed')}{count(real.filter(isUnplayed).length)}</label>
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

/**
 * Library controls on the TV (Joe, 2026-12-15: monitor and TV may differ). No text field, no drop-down, no pop-up:
 * every choice is a large pill that the controller reaches with the D-pad and sets with A. Views first, then the
 * platforms as a single choice, then "installed", the sort order (each press takes the next one), search and
 * "Überrasch mich". A search typed on the monitor stays visible as a chip that clears it.
 */
export function TvLibraryControls({ games, collections = [], query, onChange, onSearch, onSurprise }: {
  games: GameDto[];
  collections?: Collection[];
  query: LibraryQuery;
  onChange: (query: LibraryQuery) => void;
  onSearch?: () => void;
  onSurprise?: () => void;
}) {
  const { sourceName, status, ui } = useI18n();
  const t = useTranslation();
  const platforms = (['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'] as const).filter(platform => games.some(game => game.platform === platform));
  const sorts: [LibrarySortMode, string][] = [
    ['name', ui.sortName],
    ['lastPlayed', ui.lastPlayed],
    ['playtime', t('Meistgespielt', 'Most played')],
    ['added', t('Zuletzt hinzugefügt', 'Recently added')],
  ];
  const sortIndex = Math.max(0, sorts.findIndex(([id]) => id === query.sort));
  const nextSort = sorts[(sortIndex + 1) % sorts.length][0];
  const view = (favoritesOnly: boolean, collection: string | null) => onChange({ ...query, favoritesOnly, collection });
  const onlyPlatform = query.platforms.length === 1 ? query.platforms[0] : null;
  const search = query.search?.trim();

  return (
    <div className="tv-library-controls">
      <div className="tv-pills" role="group" aria-label={t('Ansicht', 'View')}>
        <button type="button" aria-pressed={!query.favoritesOnly && !query.collection} onClick={() => view(false, null)}>{ui.allGames}</button>
        <button type="button" aria-pressed={query.favoritesOnly} onClick={() => view(!query.favoritesOnly, null)}>
          <span className="view-star" aria-hidden="true">★</span>{ui.favorites}
        </button>
        {collections.map(collection => (
          <button key={collection.id} type="button" aria-pressed={query.collection === collection.id}
            onClick={() => view(false, query.collection === collection.id ? null : collection.id)}>{collection.name}</button>
        ))}
      </div>
      <div className="tv-library-row">
        {platforms.length > 1 && (
          <div className="tv-pills" role="group" aria-label={ui.platforms}>
            <button type="button" aria-pressed={query.platforms.length === 0} onClick={() => onChange({ ...query, platforms: [] })}>{t('Alle Plattformen', 'All platforms')}</button>
            {platforms.map(platform => (
              <button key={platform} type="button" aria-pressed={onlyPlatform === platform} aria-label={sourceName[platform]} title={sourceName[platform]}
                onClick={() => onChange({ ...query, platforms: onlyPlatform === platform ? [] : [platform] })}>
                <PlatformLogo platform={platform} size={22} /><span className="tv-pill-text">{sourceName[platform]}</span>
              </button>
            ))}
          </div>
        )}
        <div className="tv-pills tv-library-actions" role="group" aria-label={t('Anzeigen und sortieren', 'Show and sort')}>
          <button type="button" aria-pressed={query.installedOnly} onClick={() => onChange({ ...query, installedOnly: !query.installedOnly })}>{status.installed}</button>
          <button type="button" aria-pressed={!!query.unplayedOnly} onClick={() => onChange({ ...query, unplayedOnly: !query.unplayedOnly })}>{t('Ungespielt', 'Unplayed')}</button>
          <button type="button" className="tv-sort" onClick={() => onChange({ ...query, sort: nextSort })}
            aria-label={t(`Sortiert nach ${sorts[sortIndex][1]}. Drücken für ${sorts.find(([id]) => id === nextSort)![1]}.`, `Sorted by ${sorts[sortIndex][1]}. Press for ${sorts.find(([id]) => id === nextSort)![1]}.`)}>
            <span className="tv-sort-label">{ui.sortBy}</span><b>{sorts[sortIndex][1]}</b>
          </button>
          {onSearch && <button type="button" onClick={onSearch}><Icon name="search" />{t('Suchen', 'Search')}</button>}
          {onSurprise && <button type="button" onClick={onSurprise}><Icon name="dice" />{t('Überrasch mich', 'Surprise me')}</button>}
          {search && (
            <button type="button" className="tv-search-chip" onClick={() => onChange({ ...query, search: '' })}
              aria-label={t(`Suche „${search}“ aufheben`, `Clear search “${search}”`)}>„{search}“ ×</button>
          )}
        </div>
      </div>
    </div>
  );
}
