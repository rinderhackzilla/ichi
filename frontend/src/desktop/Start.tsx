import { Fragment, type ReactNode } from 'react';
import { visibleSections, type SectionId } from '../shared/layout';
import { useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, UserPreferences } from '../shared/ipc/api';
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

/**
 * "Entdecken" on Start is a teaser, not a second Discover page (Joe, 2026-12-16: "schau, was wirklich drauf muss"):
 * one rail of Steam deals, the free games, and the other lists as quiet links into Discover.
 */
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
  const links = featured ? ([
    ['newReleases', t('Neuerscheinungen', 'New releases')],
    ['topSellers', t('Topseller', 'Top sellers')],
    ['comingSoon', t('Demnächst', 'Coming soon')],
  ] as const).filter(([id]) => featured[id].length > 0) : [];

  return (
    <section className="discover" aria-label={t('Entdecken', 'Discover')}>
      <div className="discover-head">
        <h2>{t('Entdecken', 'Discover')}</h2>
        {links.length > 0 && (
          <nav className="discover-links" aria-label={t('Mehr im Steam Store', 'More in the Steam Store')}>
            {links.map(([id, title]) => <button key={id} type="button" className="shelf-link" onClick={() => onAll(id)}>{title}</button>)}
          </nav>
        )}
      </div>
      {/* Deals on the left, the free games as a quiet list on the right (Joe, 2026-12-16: "links-rechts teilen"). */}
      <div className="discover-split">
        {store && (featured === undefined
          ? <p className="store-note">{t('Steam Store wird geladen …', 'Loading Steam Store…')}</p>
          : featured === null
            ? <p className="store-note">{t('Der Steam Store ist gerade nicht erreichbar. Deine Bibliothek ist davon nicht betroffen.', 'The Steam Store is not reachable right now. Your library is not affected.')}</p>
            : featured.specials.length > 0 && <StoreShelf title={t('Angebote', 'Specials')} items={featured.specials.slice(0, 12)} onOpen={onOpen} onAll={() => onAll('specials')} />)}
        {freeGames && <FreeGames api={api} enabled />}
      </div>
    </section>
  );
}
