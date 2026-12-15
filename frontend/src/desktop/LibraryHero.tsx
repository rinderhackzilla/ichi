import { formatDuration, useI18n } from '../shared/i18n';
import { useTranslation } from '../shared/locale';
import type { GameDto } from '../shared/ipc/api';
import { GameTitle, HeroArt } from './CoverArt';
import { Icon } from './Icons';
import { primaryAction, type useGameActions } from './useGameActions';
import { PlatformLogo } from './PlatformLogo';

export function LibraryHero({ game, actions, onSelect }: {
  game: GameDto;
  actions: ReturnType<typeof useGameActions>;
  onSelect: (id: string) => void;
}) {
  const t = useTranslation();
  const { formatAgo, sourceName, status, ui } = useI18n();
  const action = primaryAction(game);
  const launching = game.status === 'launching';
  const actionLabel = launching ? ui.launching : action === 'focus' ? ui.switchToGame : action === 'retry' ? ui.retry : ui.play;
  const lastPlayed = game.lastPlayedAt;
  const activity = lastPlayed ? formatAgo(lastPlayed) : game.status === 'notInstalled' ? status.notInstalled : null;
  const playtime = game.playtimeMinutes == null ? null : formatDuration(game.playtimeMinutes);
  const metadata = [sourceName[game.platform], activity, playtime].filter(Boolean).join(' · ');

  return (
    <section className="library-hero" aria-label={t('Hervorgehobenes Spiel', 'Featured game')}>
      <div className="hero-copy">
        {lastPlayed && <p className="hero-context">{ui.lastPlayed}</p>}
        <GameTitle as="h2" title={game.displayTitle} logoId={game.logoId} />
        <p className="stage-meta"><PlatformLogo platform={game.platform} size={16} />{metadata}</p>
        <div className="stage-actions">
          {(action || launching) && (
            <button type="button" className="primary" disabled={launching || actions.busy.has(game.gameId)} onClick={() => actions.run(game)}>
              {action === 'launch' && <Icon name="play" />}
              {actionLabel}
            </button>
          )}
          <button type="button" className="stage-button" data-game-id={game.gameId} onClick={() => onSelect(game.gameId)}>{ui.details}</button>
        </div>
      </div>
      <HeroArt heroId={game.heroId} coverId={game.coverId} />
    </section>
  );
}
