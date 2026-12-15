import { Fragment, type ReactNode } from 'react';
import { visibleSections, type SectionId } from '../shared/layout';
import { useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, StoreItem, UserPreferences } from '../shared/ipc/api';
import { homeHighlights, selectVisibleGames } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { GameShelf } from './GameGrid';
import { HomeHero } from './HomeHero';
import { CollectionShelves, FreeGames } from './Modules';
import { StoreShelf, useFeatured, type StoreCategory } from './Store';
import type { useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;

/**
 * Desktop Start (Home): 1. hero "Weiterspielen", 2. "Zuletzt gespielt", 3. the user's collections as cover shelves,
 * 4. "Entdecken" with Steam new releases, top sellers, specials and free games. Settings → Seiten changes order and
 * visibility (ADR-0022). The full library has its own page in the top bar.
 */
export function Start({ api, games, preferences, collections = [], actions, onSelect, onStoreApp, onStore }: {
  api: Api;
  games: GameDto[];
  preferences: UserPreferences;
  collections?: Collection[];
  actions: Actions;
  onSelect: (id: string) => void;
  onStoreApp: (appId: number) => void;
  onStore: (category: StoreCategory) => void;
}) {
  const language = useLanguage();
  const { ui } = useI18n();
  const visible = selectVisibleGames(games, preferences, 'desktop', language);
  const order = visibleSections('start', preferences) as SectionId<'start'>[];
  const { hero, recent } = homeHighlights(visible, preferences.continuePlaying ? preferences.continuePlayingLimit : 0, language, order.includes('hero'));
  const shelfClass = preferences.coverSize === 'compact' ? 'library compact-covers' : 'library';

  const sections: Record<SectionId<'start'>, () => ReactNode> = {
    hero: () => hero && <HomeHero api={api} game={hero} actions={actions} onSelect={onSelect} storeEnabled={preferences.showStore} />,
    continue: () => recent.length > 0 && (
      <div className={`${shelfClass} home-recent`}>
        <GameShelf title={ui.recentlyPlayed} games={recent} onSelect={onSelect} actions={actions} recent />
      </div>
    ),
    collections: () => collections.length > 0 && (
      <div className={shelfClass}>
        <CollectionShelves collections={collections} games={visible} onSelect={onSelect} actions={actions} />
      </div>
    ),
    discover: () => <Discover api={api} store={preferences.showStore} freeGames={preferences.freeGames} onOpen={onStoreApp} onAll={onStore} />,
  };
  return (
    <div className="start">
      <h1 className="sr-only">Start</h1>
      {order.map(id => <Fragment key={id}>{sections[id]()}</Fragment>)}
    </div>
  );
}

/** "Entdecken": each Steam app appears once, in the first category that lists it; free games follow. */
function Discover({ api, store, freeGames, onOpen, onAll }: {
  api: Api;
  store: boolean;
  freeGames: boolean;
  onOpen: (appId: number) => void;
  onAll: (category: StoreCategory) => void;
}) {
  const t = useTranslation();
  const featured = useFeatured(api, store);
  if (!store && !freeGames) return null;
  const seen = new Set<number>();
  const fresh = (items: StoreItem[]) => items.filter(item => !seen.has(item.appId) && !!seen.add(item.appId)).slice(0, 12);
  const rails = featured ? ([
    ['newReleases', t('Neuerscheinungen', 'New releases')],
    ['topSellers', t('Topseller', 'Top sellers')],
    ['specials', t('Angebote', 'Specials')],
  ] as const).map(([id, title]) => ({ id, title, items: fresh(featured[id]) })) : [];

  return (
    <section className="discover" aria-label={t('Entdecken', 'Discover')}>
      <div className="discover-head">
        <h2>{t('Entdecken', 'Discover')}</h2>
        {store && <span className="discover-source">{t('Aus dem Steam Store', 'From the Steam Store')}</span>}
      </div>
      {store && (featured === undefined
        ? <p className="store-note">{t('Steam Store wird geladen …', 'Loading Steam Store…')}</p>
        : featured === null
          ? <p className="store-note">{t('Der Steam Store ist gerade nicht erreichbar. Deine Bibliothek ist davon nicht betroffen.', 'The Steam Store is not reachable right now. Your library is not affected.')}</p>
          : rails.map(rail => <StoreShelf key={rail.id} title={rail.title} items={rail.items} onOpen={onOpen} onAll={() => onAll(rail.id)} />))}
      {freeGames && <FreeGames api={api} enabled />}
    </section>
  );
}
