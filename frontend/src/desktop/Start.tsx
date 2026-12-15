import { useState } from 'react';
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

type Actions = ReturnType<typeof useGameActions>;

/**
 * Desktop start: the last played games, collection shelves, free games, then Steam deals and store categories.
 * The full library has its own page.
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
  const featured = useFeatured(api, preferences.showStore);
  const visible = selectVisibleGames(games, preferences, 'desktop', language);
  const recent = recentGames(visible, preferences.continuePlaying ? preferences.continuePlayingLimit : 3, language);
  const spotlight = recent.length ? recent.slice(0, 3) : visible.filter(game => game.heroId).slice(0, 3);

  return (
    <div className="start">
      <h1 className="sr-only">Start</h1>
      {spotlight.length > 0 && <StartHero api={api} games={spotlight} actions={actions} onSelect={onSelect} />}
      {preferences.continuePlaying && recent.length > 0 && (
        <div className={preferences.coverSize === 'compact' ? 'library compact-covers' : 'library'}>
          <GameShelf title={ui.continuePlaying} games={recent} onSelect={onSelect} actions={actions} recent />
        </div>
      )}
      {visible.length > 0 && (
        <button type="button" className="start-library" onClick={onLibrary}>
          <Icon name="library" />{t(`Ganze Bibliothek · ${visible.length} Spiele`, `Full library · ${visible.length} games`)}
        </button>
      )}
      {preferences.collectionShelves && collections.length > 0 && (
        <div className={preferences.coverSize === 'compact' ? 'library compact-covers' : 'library'}>
          <CollectionShelves collections={collections} games={visible} onSelect={onSelect} actions={actions} />
        </div>
      )}
      <FreeGames api={api} enabled={preferences.freeGames} />
      {preferences.showStore && featured && <DealTiles featured={featured} onOpen={onStoreApp} />}
      {preferences.showStore && <StoreRail featured={featured} onOpen={onStoreApp} onAll={onStore} />}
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
        <p className="stage-meta">{meta}</p>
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
