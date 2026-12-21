import { TvSearch } from './TvSearch';
import { useEffect, useRef, useState } from 'react';
import { useI18n } from '../shared/i18n';
import type { Collection, GameDto } from '../shared/ipc/api';
import { isInstalled, isUnplayed, queryLibrary, type LibraryQuery, type LibrarySortMode } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { Icon } from './Icons';
import { PlatformLogo } from './PlatformLogo';

/**
 * Library controls on the monitor, Steam-like (Joe, 2026-12-16: "einen direkten Weg … zu sehen, was alles installiert
 * ist, so wie bei Steam" and "Bereiche links-rechts teilen"): a side column with "Alle | Installiert" on top, then the
 * views (all games, favorites, collections) and the platforms as plain rows with counts; the grid stays on the right
 * under a toolbar with only the search and the sort order.
 */
export function LibrarySidebar({ games, collections = [], query, onChange }: { games: GameDto[]; collections?: Collection[]; query: LibraryQuery; onChange: (query: LibraryQuery) => void }) {
  const { sourceName, status, ui } = useI18n();
  const t = useTranslation();
  const language = useLanguage();
  const real = games.filter(game => !game.isTechnical);
  const platforms = (['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'] as const).filter(platform => real.some(game => game.platform === platform));
  const count = (value: number) => <span className="side-count" aria-hidden="true">{value.toLocaleString(language)}</span>;
  const view = (favoritesOnly: boolean, collection: string | null) => onChange({ ...query, favoritesOnly, collection });
  return (
    <nav className="library-side" aria-label={t('Bibliothek filtern', 'Filter the library')}>
      <div className="side-scope" role="group" aria-label={t('Anzeigen', 'Show')}>
        <button type="button" aria-pressed={!query.installedOnly} onClick={() => onChange({ ...query, installedOnly: false })}>{t('Alle', 'All')}{count(real.length)}</button>
        <button type="button" aria-pressed={query.installedOnly} onClick={() => onChange({ ...query, installedOnly: true })}>{status.installed}{count(real.filter(isInstalled).length)}</button>
      </div>
      <div className="side-group" role="group" aria-label={t('Ansicht', 'View')}>
        <button type="button" aria-pressed={!query.favoritesOnly && !query.collection} onClick={() => view(false, null)}>{ui.allGames}</button>
        <button type="button" aria-pressed={query.favoritesOnly} onClick={() => view(!query.favoritesOnly, null)}>
          <span className="view-star" aria-hidden="true">★</span>{ui.favorites}{count(real.filter(game => game.favorite).length)}
        </button>
        <button type="button" aria-pressed={!!query.unplayedOnly} onClick={() => onChange({ ...query, unplayedOnly: !query.unplayedOnly })}>{t('Ungespielt', 'Unplayed')}{count(real.filter(isUnplayed).length)}</button>
      </div>
      {collections.length > 0 && (
        <div className="side-group" role="group" aria-label={t('Sammlungen', 'Collections')}>
          <h2 className="side-head" aria-hidden="true">{t('Sammlungen', 'Collections')}</h2>
          {collections.map(collection => (
            <button key={collection.id} type="button" aria-pressed={query.collection === collection.id}
              onClick={() => view(false, query.collection === collection.id ? null : collection.id)}>{collection.name}</button>
          ))}
        </div>
      )}
      {platforms.length > 1 && (
        <div className="side-group platform-filters" role="group" aria-label={ui.platforms}>
          <h2 className="side-head" aria-hidden="true">{ui.platforms}</h2>
          {platforms.map(platform => {
            const checked = query.platforms.includes(platform);
            return (
              <button key={platform} type="button" aria-pressed={checked} onClick={() => onChange({
                ...query, platforms: checked ? query.platforms.filter(item => item !== platform) : [...query.platforms, platform],
              })}><PlatformLogo platform={platform} />{sourceName[platform]}{count(real.filter(game => game.platform === platform).length)}</button>
            );
          })}
        </div>
      )}
    </nav>
  );
}

/** The quiet row above the grid: text search (Ctrl+F) and the sort order. */
export function LibraryToolbar({ query, onChange }: { query: LibraryQuery; onChange: (query: LibraryQuery) => void }) {
  const { ui } = useI18n();
  const t = useTranslation();
  const search = useRef<HTMLInputElement>(null);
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
  const sorts: [LibrarySortMode, string][] = [
    ['name', ui.sortName],
    ['lastPlayed', ui.lastPlayed],
    ['playtime', t('Meistgespielt', 'Most played')],
    ['added', t('Zuletzt hinzugefügt', 'Recently added')],
  ];
  return (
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
      <label className="text-menu library-sort">{ui.sortBy}
        <select value={query.sort} onChange={event => onChange({ ...query, sort: sorts.find(([id]) => id === event.target.value)?.[0] ?? 'name' })}>
          {sorts.map(([id, label]) => <option key={id} value={id}>{label}</option>)}
        </select>
      </label>
    </div>
  );
}

/**
 * Library controls on the TV (Joe, 2026-12-15: monitor and TV may differ; 2026-12-20: "ordentliche Suchfunktion mit
 * Filtern"). One quiet bar: a short search field, "Filter", the sort order (each press takes the next one) and
 * "Überrasch mich". Filter opens a panel the controller walks (a dialog, so the D-pad stays inside and B closes it);
 * every active filter stays visible under the bar as a chip that removes it.
 */
export function TvLibraryControls({ games, collections = [], query, onChange, onSurprise }: {
  games: GameDto[];
  collections?: Collection[];
  query: LibraryQuery;
  onChange: (query: LibraryQuery) => void;
  onSearch?: () => void;
  onSurprise?: () => void;
}) {
  const { sourceName, status, ui } = useI18n();
  const t = useTranslation();
  const language = useLanguage();
  const [open, setOpen] = useState(false);
  const panel = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const platforms = (['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'] as const).filter(platform => games.some(game => game.platform === platform));
  const sorts: [LibrarySortMode, string][] = [
    ['name', ui.sortName],
    ['lastPlayed', ui.lastPlayed],
    ['playtime', t('Meistgespielt', 'Most played')],
    ['added', t('Zuletzt hinzugefügt', 'Recently added')],
  ];
  const sortIndex = Math.max(0, sorts.findIndex(([id]) => id === query.sort));
  const nextSort = sorts[(sortIndex + 1) % sorts.length][0];
  const number = (value: number) => value.toLocaleString(language);
  const count = (value: number) => <span className="tv-count" aria-hidden="true">{number(value)}</span>;
  const togglePlatform = (platform: GameDto['platform']) => onChange({
    ...query, platforms: query.platforms.includes(platform) ? query.platforms.filter(item => item !== platform) : [...query.platforms, platform],
  });
  const collection = collections.find(item => item.id === query.collection);
  const clearFilters = () => onChange({ ...query, platforms: [], installedOnly: false, favoritesOnly: false, unplayedOnly: false, collection: null });
  // Every active filter as a chip; the search lives in its own field, the sort order is not a filter.
  const active: [string, () => void][] = [
    ...(query.installedOnly ? [[status.installed, () => onChange({ ...query, installedOnly: false })] as [string, () => void]] : []),
    ...(query.unplayedOnly ? [[t('Ungespielt', 'Unplayed'), () => onChange({ ...query, unplayedOnly: false })] as [string, () => void]] : []),
    ...(query.favoritesOnly ? [[ui.favorites, () => onChange({ ...query, favoritesOnly: false })] as [string, () => void]] : []),
    ...(collection ? [[collection.name, () => onChange({ ...query, collection: null })] as [string, () => void]] : []),
    ...query.platforms.map(platform => [sourceName[platform], () => togglePlatform(platform)] as [string, () => void]),
  ];
  const results = open ? queryLibrary(games, query, language, collections).length : 0;
  const close = () => { setOpen(false); opener.current?.focus(); };
  useEffect(() => { if (open) panel.current?.querySelector<HTMLElement>('button')?.focus(); }, [open]);

  return (
    <div className="tv-library-controls">
      <div className="tv-library-bar">
        <TvSearch value={query.search ?? ''} onChange={search => onChange({ ...query, search })} />
        <div className="tv-pills" role="group" aria-label={t('Filtern und sortieren', 'Filter and sort')}>
          <button ref={opener} type="button" className="tv-filter-open" aria-expanded={open} onClick={() => setOpen(!open)}>
            <Icon name="sliders" />{t('Filter', 'Filter')}{active.length > 0 && <span className="tv-badge">{active.length}</span>}
          </button>
          <button type="button" className="tv-sort" onClick={() => onChange({ ...query, sort: nextSort })}
            aria-label={t(`Sortiert nach ${sorts[sortIndex][1]}. Drücken für ${sorts.find(([id]) => id === nextSort)![1]}.`, `Sorted by ${sorts[sortIndex][1]}. Press for ${sorts.find(([id]) => id === nextSort)![1]}.`)}>
            <span className="tv-sort-label">{ui.sortBy}</span><b>{sorts[sortIndex][1]}</b>
          </button>
          {onSurprise && <button type="button" onClick={onSurprise}><Icon name="dice" />{t('Überrasch mich', 'Surprise me')}</button>}
        </div>
      </div>
      {active.length > 0 && (
        <div className="tv-active" role="group" aria-label={t('Aktive Filter', 'Active filters')}>
          {active.map(([label, remove]) => (
            <button key={label} type="button" className="tv-chip" onClick={remove} aria-label={t(`${label} entfernen`, `Remove ${label}`)}>{label}<span aria-hidden="true">×</span></button>
          ))}
          {active.length > 1 && <button type="button" className="tv-chip quiet" onClick={clearFilters}>{t('Alle entfernen', 'Remove all')}</button>}
        </div>
      )}
      {open && (
        <div ref={panel} className="tv-filter-panel" role="dialog" aria-label={t('Filter', 'Filter')}
          onKeyDown={event => { if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(); } }}
          onBlur={event => { if (!event.currentTarget.contains(event.relatedTarget as Node | null) && event.relatedTarget) setOpen(false); }}>
          <section className="tv-filter-group" role="group" aria-label={t('Anzeigen', 'Show')}>
            <h2>{t('Anzeigen', 'Show')}</h2>
            <div className="tv-pills">
              <button type="button" aria-pressed={query.installedOnly} onClick={() => onChange({ ...query, installedOnly: !query.installedOnly })}>{status.installed}{count(games.filter(isInstalled).length)}</button>
              <button type="button" aria-pressed={!!query.unplayedOnly} onClick={() => onChange({ ...query, unplayedOnly: !query.unplayedOnly })}>{t('Ungespielt', 'Unplayed')}{count(games.filter(isUnplayed).length)}</button>
              <button type="button" aria-pressed={query.favoritesOnly} onClick={() => onChange({ ...query, favoritesOnly: !query.favoritesOnly, collection: null })}>
                <span className="view-star" aria-hidden="true">★</span>{ui.favorites}{count(games.filter(game => game.favorite).length)}
              </button>
            </div>
          </section>
          {platforms.length > 1 && (
            <section className="tv-filter-group" role="group" aria-label={ui.platforms}>
              <h2>{ui.platforms}</h2>
              <div className="tv-pills">
                {platforms.map(platform => (
                  <button key={platform} type="button" aria-pressed={query.platforms.includes(platform)} aria-label={sourceName[platform]} onClick={() => togglePlatform(platform)}>
                    <PlatformLogo platform={platform} size={22} />{sourceName[platform]}{count(games.filter(game => game.platform === platform).length)}
                  </button>
                ))}
              </div>
            </section>
          )}
          {collections.length > 0 && (
            <section className="tv-filter-group" role="group" aria-label={t('Sammlungen', 'Collections')}>
              <h2>{t('Sammlungen', 'Collections')}</h2>
              <div className="tv-pills">
                {collections.map(item => (
                  <button key={item.id} type="button" aria-pressed={query.collection === item.id}
                    onClick={() => onChange({ ...query, favoritesOnly: false, collection: query.collection === item.id ? null : item.id })}>{item.name}{count(item.gameIds.length)}</button>
                ))}
              </div>
            </section>
          )}
          <footer className="tv-filter-foot">
            <button type="button" onClick={clearFilters} disabled={!active.length}>{t('Zurücksetzen', 'Reset')}</button>
            <button type="button" className="primary" onClick={close}>
              {results === 1 ? t('1 Spiel zeigen', 'Show 1 game') : t(`${number(results)} Spiele zeigen`, `Show ${number(results)} games`)}
            </button>
          </footer>
        </div>
      )}
    </div>
  );
}
