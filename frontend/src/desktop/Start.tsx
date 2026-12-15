import { Fragment, useState, type ReactNode } from 'react';
import { visibleSections, type SectionId } from '../shared/layout';
import { formatDuration, useI18n } from '../shared/i18n';
import type { Api, Collection, GameDto, UserPreferences } from '../shared/ipc/api';
import { recentGames, selectVisibleGames } from '../shared/library/select';
import { useLanguage, useTranslation } from '../shared/locale';
import { GameTitle, HeroArt } from './CoverArt';
import { GameShelf } from './GameGrid';
import { Icon } from './Icons';
import { CollectionShelves, FreeGames } from './Modules';
import { DealTiles, StoreRail, useFeatured, useStoreDetails, type StoreCategory } from './Store';
import { primaryAction, type useGameActions } from './useGameActions';
import { PlatformLogo } from './PlatformLogo';

type Actions = ReturnType<typeof useGameActions>;

/**
 * Desktop start: by default the hero, the last played games, collection shelves, free games, then Steam deals and
 * store categories; Settings → Seiten changes order and visibility (ADR-0022). The full library has its own page.
 */
export function Start({ api, games, preferences, collections = [], actions, onSelect, onStoreApp, onStore, onLibrary }: {
  api: Api;
  games: GameDto[];
  preferences: UserPreferences;
  collections?: Collection[];
  actions: Actions;
  onSelect: (id: string) => void;
  onStoreApp: (appId: number) => void;
  onStore: (category: StoreCategory) => void;
  onLibrary: () => void;
}) {
  const t = useTranslation();
  const language = useLanguage();
  const { ui } = useI18n();
  const order0 = visibleSections('start', preferences);
  const featured = useFeatured(api, order0.includes('deals') || order0.includes('store'));
  const visible = selectVisibleGames(games, preferences, 'desktop', language);
  const recent = recentGames(visible, preferences.continuePlaying ? preferences.continuePlayingLimit : 3, language);
  const spotlight = recent.length ? recent.slice(0, 3) : visible.filter(game => game.heroId).slice(0, 3);

  const shelfClass = preferences.coverSize === 'compact' ? 'library compact-covers' : 'library';
  // ADR-0022: the sections in the order and visibility from Settings → Seiten.
  const sections: Record<SectionId<'start'>, () => ReactNode> = {
    hero: () => spotlight.length > 0 && <StartHero api={api} games={spotlight} actions={actions} onSelect={onSelect} />,
    continue: () => recent.length > 0 && (
      <div className={shelfClass}>
        <GameShelf title={ui.continuePlaying} games={recent} onSelect={onSelect} actions={actions} recent />
      </div>
    ),
    libraryButton: () => visible.length > 0 && (
      <button type="button" className="start-library" onClick={onLibrary}>
        <Icon name="library" />{t(`Ganze Bibliothek · ${visible.length} Spiele`, `Full library · ${visible.length} games`)}
      </button>
    ),
    collections: () => collections.length > 0 && (
      <div className={shelfClass}>
        <CollectionShelves collections={collections} games={visible} onSelect={onSelect} actions={actions} />
      </div>
    ),
    freeGames: () => <FreeGames api={api} enabled />,
    deals: () => featured && <DealTiles featured={featured} onOpen={onStoreApp} />,
    store: () => <StoreRail featured={featured} onOpen={onStoreApp} onAll={onStore} />,
  };
  const order = order0 as SectionId<'start'>[];

  return (
    <div className="start">
      <h1 className="sr-only">Start</h1>
      {order.map(id => <Fragment key={id}>{sections[id]()}</Fragment>)}
    </div>
  );
}

function StartHero({ api, games, actions, onSelect }: { api: Api; games: GameDto[]; actions: Actions; onSelect: (id: string) => void }) {
  const t = useTranslation();
  const { formatAgo, sourceName, ui } = useI18n();
  const [index, setIndex] = useState(0);
  const game = games[Math.min(index, games.length - 1)];
  const details = useStoreDetails(api, { gameId: game.gameId });
  const action = primaryAction(game);
  const launching = game.status === 'launching';
  const actionLabel = launching ? ui.launching : action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : ui.play;
  const meta = [sourceName[game.platform], game.lastPlayedAt && formatAgo(game.lastPlayedAt), game.playtimeMinutes != null && formatDuration(game.playtimeMinutes)]
    .filter(Boolean).join(' · ');

  return (
    <section className="start-hero" aria-label={t('Hervorgehobenes Spiel', 'Featured game')}>
      {!game.heroId && details?.background
        ? <span className="hero-art" aria-hidden="true"><img src={details.background} alt="" decoding="async" /></span>
        : <HeroArt heroId={game.heroId} coverId={game.coverId} />}
      <div className="start-hero-copy">
        <span className="tag">{game.lastPlayedAt ? ui.lastPlayed : t('Aus deiner Bibliothek', 'From your library')}</span>
        <GameTitle as="h2" title={game.displayTitle} logoId={game.logoId} />
        {details?.shortDescription && <p className="start-hero-quote">{details.shortDescription}</p>}
        <p className="stage-meta"><PlatformLogo platform={game.platform} size={16} />{meta}</p>
        <div className="stage-actions">
          {(action || launching) && (
            <button type="button" className="primary" disabled={launching || actions.busy.has(game.gameId)} onClick={() => actions.run(game)}>
              {action === 'launch' && <Icon name="play" />}{actionLabel}
            </button>
          )}
          <button type="button" className="stage-button" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}>{ui.details}</button>
        </div>
      </div>
      {details && (details.metacritic != null || details.recommendations != null) && (
        <div className="start-score">
          {details.metacritic != null && <span className="score-badge">{details.metacritic}</span>}
          <span>
            <strong>{details.metacritic != null ? 'Metacritic' : t('Steam-Rezensionen', 'Steam reviews')}</strong>
            {details.recommendations != null && <span>{t(`${details.recommendations.toLocaleString()} Empfehlungen`, `${details.recommendations.toLocaleString()} recommendations`)}</span>}
          </span>
        </div>
      )}
      {games.length > 1 && (
        <div className="start-dots" role="group" aria-label={t('Hervorgehobene Spiele', 'Featured games')}>
          {games.map((item, i) => (
            <button key={item.gameId} type="button" aria-label={item.displayTitle} aria-pressed={item === game} onClick={() => setIndex(i)} />
          ))}
        </div>
      )}
    </section>
  );
}
