import { formatDuration, useI18n } from '../shared/i18n';
import type { Api, GameDto } from '../shared/ipc/api';
import { useTranslation } from '../shared/locale';
import { GameTitle, HeroArt } from './CoverArt';
import { Icon } from './Icons';
import { PlatformLogo } from './PlatformLogo';
import { useStoreDetails } from './Store';
import { primaryAction, type useGameActions } from './useGameActions';

/**
 * Home hero "Weiterspielen" (desktop Start and fullscreen Home share it): one dominant game, its artwork across
 * the window, one primary action that follows the game status. The Steam description is only asked for when the
 * Store module is on; offline the hero simply stays without it.
 */
export function HomeHero({ api, game, actions, onSelect, storeEnabled }: {
  api: Api;
  game: GameDto;
  actions: ReturnType<typeof useGameActions>;
  onSelect: (id: string) => void;
  storeEnabled: boolean;
}) {
  const t = useTranslation();
  const { formatAgo, sourceName, status, ui } = useI18n();
  const details = useStoreDetails(api, storeEnabled ? { gameId: game.gameId } : null);
  const action = primaryAction(game);
  const launching = game.status === 'launching';
  const label = launching ? ui.launching : action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : ui.play;
  const context = game.status === 'running' ? ui.running
    : launching ? ui.launching
      : game.lastPlayedAt ? ui.continuePlaying : t('Aus deiner Bibliothek', 'From your library');
  const meta = [
    sourceName[game.platform],
    game.lastPlayedAt && t(`zuletzt ${formatAgo(game.lastPlayedAt)}`, `last played ${formatAgo(game.lastPlayedAt)}`),
    game.playtimeMinutes != null && game.playtimeMinutes > 0 && formatDuration(game.playtimeMinutes),
    game.status === 'notInstalled' && status.notInstalled,
  ].filter(Boolean).join(' · ');

  return (
    <section className="start-hero" data-status={game.status} aria-label={ui.continuePlaying}>
      {!game.heroId && details?.background
        ? <span className="hero-art" aria-hidden="true"><img src={details.background} alt="" decoding="async" /></span>
        : <HeroArt heroId={game.heroId} coverId={game.coverId} />}
      <div className="start-hero-copy">
        <p className="hero-context">{game.status === 'running' && <span className="live-dot" aria-hidden="true" />}{context}</p>
        <GameTitle as="h2" title={game.displayTitle} logoId={game.logoId} />
        <p className="stage-meta"><PlatformLogo platform={game.platform} size={16} />{meta}</p>
        {details?.shortDescription && <p className="start-hero-quote">{details.shortDescription}</p>}
        <div className="stage-actions">
          {(action || launching) && (
            <button type="button" className="primary" disabled={launching || actions.busy.has(game.gameId)} onClick={() => actions.run(game)}>
              {action === 'launch' && <Icon name="play" />}{label}
            </button>
          )}
          <button type="button" className="stage-button" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}>{ui.details}</button>
        </div>
      </div>
    </section>
  );
}
