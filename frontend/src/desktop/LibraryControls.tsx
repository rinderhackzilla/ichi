import { useI18n } from '../shared/i18n';
import type { Collection, GameDto } from '../shared/ipc/api';
import { useTranslation } from '../shared/locale';
import type { LibraryQuery } from '../shared/library/select';
import { PlatformLogo } from './PlatformLogo';

export function LibraryControls({ games, collections = [], query, onChange }: { games: GameDto[]; collections?: Collection[]; query: LibraryQuery; onChange: (query: LibraryQuery) => void }) {
  const { sourceName, status, ui } = useI18n();
  const t = useTranslation();
  const platforms = (['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'] as const).filter(platform => games.some(game => game.platform === platform));
  return (
    <div className="library-filters">
      {platforms.length > 1 && (
        <div className="platform-filters" role="group" aria-label={ui.platforms}>
          {platforms.map(platform => {
            const checked = query.platforms.includes(platform);
            return (
              <button key={platform} type="button" aria-pressed={checked} onClick={() => onChange({
                ...query, platforms: checked ? query.platforms.filter(item => item !== platform) : [...query.platforms, platform],
              })}><PlatformLogo platform={platform} />{sourceName[platform]}</button>
            );
          })}
        </div>
      )}
      <label className="filter-toggle"><input type="checkbox" checked={query.installedOnly} onChange={event => onChange({ ...query, installedOnly: event.target.checked })} /> {status.installed}</label>
      <button type="button" aria-pressed={query.favoritesOnly} onClick={() => onChange({ ...query, favoritesOnly: !query.favoritesOnly })}>
        <span aria-hidden="true">★</span> {ui.favorites}
      </button>
      {collections.length > 0 && (
        <label className="library-sort">{t('Sammlung', 'Collection')}
          <select value={query.collection ?? ''} onChange={event => onChange({ ...query, collection: event.target.value || null })}>
            <option value="">{t('Alle Spiele', 'All games')}</option>
            {collections.map(collection => <option key={collection.id} value={collection.id}>{collection.name}</option>)}
          </select>
        </label>
      )}
      <label className="library-sort">{ui.sortBy}
        <select value={query.sort} onChange={event => onChange({ ...query, sort: event.target.value === 'lastPlayed' ? 'lastPlayed' : 'name' })}>
          <option value="name">{ui.sortName}</option>
          <option value="lastPlayed">{ui.lastPlayed}</option>
        </select>
      </label>
    </div>
  );
}
