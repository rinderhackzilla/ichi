import { useEffect, useRef, useState } from 'react';
import { formatDuration, useI18n } from '../shared/i18n';
import type { GameDto } from '../shared/ipc/api';
import { useLanguage, useTranslation } from '../shared/locale';
import { CoverGlow, GameTitle, glowSource, HeroArt } from './CoverArt';
import { Icon } from './Icons';
import { canOpenInstallPage, launcherOf, type useGameActions } from './useGameActions';
import { PlatformLogo } from './PlatformLogo';
import { ContextMenu } from './Overlays';

type Actions = ReturnType<typeof useGameActions>;

// Once per minute is enough for "12 min" (launch-states.md §2).
function useNow() {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 60_000);
    return () => clearInterval(timer);
  }, []);
  return now;
}

export function GameDetails({ game, actions, onBack, onFavorite, onHidden, otherVersions = [], onOpenVersion }: {
  game: GameDto; actions: Actions; onBack?: () => void; onFavorite?: (favorite: boolean) => Promise<void>; onHidden?: (hidden: boolean) => Promise<void>;
  /** The same game from other platforms in the library (matched by title). */
  otherVersions?: GameDto[]; onOpenVersion?: (gameId: string) => void;
}) {
  const t = useTranslation();
  const language = useLanguage();
  const { focusFailedText, formatAgo, formatClock, formatDateTime, launchErrorText, missingText, playtimeText, sourceName, status, ui } = useI18n();
  const now = useNow();
  const [showCode, setShowCode] = useState(false);
  const [savingFavorite, setSavingFavorite] = useState(false);
  const [savingHidden, setSavingHidden] = useState(false);
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);
  const moreButton = useRef<HTMLButtonElement>(null);
  const launcher = launcherOf(game);
  const busy = actions.busy.has(game.gameId);
  const error = game.status === 'error' ? (game.errorCode ?? 'INTERNAL') : actions.launchError(game);
  const retry = error !== null;
  const playtime = playtimeText(game);

  let primary = null;
  if (game.isTechnical) {
    primary = <p className="hint">{ui.technicalHint(sourceName[game.platform])}</p>;
  } else if (game.status === 'launching') {
    primary = (
      <>
        <button type="button" className="primary" disabled>
          {ui.launching}
        </button>
        <div className="progress" aria-hidden="true" />
        <p className="sub">{ui.waitingFor(launcher)}</p>
      </>
    );
  } else if (game.status === 'running') {
    const since = game.runningSince;
    const detected = game.origin === 'detected';
    const minutes = since ? Math.floor((now - Date.parse(since)) / 60_000) : 0;
    const duration = minutes < 1 ? (detected ? t('gerade erkannt', 'just detected') : t('gerade gestartet', 'just started')) : formatDuration(minutes);
    const start = since ? formatClock(since) : '';
    primary = (
      <>
        <button type="button" className="primary secondary" disabled={busy} onClick={() => void actions.focus(game, true)}>
          {ui.switchToGame}
        </button>
        <p className="sub">{!since ? ui.running : detected ? t(`${ui.running} · erkannt um ${start} · ${duration}`, `${ui.running} · detected at ${start} · ${duration}`) : t(`${ui.running} seit ${start} · ${duration}`, `${ui.running} since ${start} · ${duration}`)}</p>
        {actions.focusFailed === game.gameId && (
          <p className="hint">
            <span aria-hidden="true">ⓘ</span> {focusFailedText()}
          </p>
        )}
      </>
    );
  } else if (game.status === 'unavailable') {
    // Focusable but inactive, as specified.
    primary = (
      <>
        <button type="button" className="primary" aria-disabled="true">
          {ui.play}
        </button>
        <p className="sub">{ui.launcherMissing(launcher ?? '')}</p>
      </>
    );
  } else if (game.status === 'ready' || game.status === 'error') {
    primary = (
      <>
        <button type="button" className={retry ? 'primary secondary' : 'primary'} disabled={busy} onClick={() => void actions.launch(game, true)}>
          {retry ? `↻ ${ui.retry}` : ui.play}
        </button>
        {retry && (
          <>
            <p className="error">
              <span aria-hidden="true">⚠</span> {launchErrorText(error, launcher)}
            </p>
            <button type="button" className="link" aria-expanded={showCode} onClick={() => setShowCode(!showCode)}>
              {ui.details}
            </button>
            {showCode && (
              <p className="sub">
                {ui.errorCode(error)}
                {game.errorParams && ` · ${ui.timeLimit(game.errorParams.timeoutSeconds)}`}
              </p>
            )}
          </>
        )}
      </>
    );
  } else if (canOpenInstallPage(game)) {
    // ICHI never installs; the click opens the game's page in its launcher (Steam, Epic Games, GOG Galaxy).
    primary = (
      <>
        <button type="button" className="primary" disabled={busy} onClick={() => void actions.openInstallPage(game)}>
          {ui.installIn(launcher ?? sourceName[game.platform])}
        </button>
        <p className="sub">{ui.installHint(launcher ?? sourceName[game.platform])}</p>
      </>
    );
  } else if (game.status === 'notInstalled') {
    primary = <p className="sub">{status.notInstalledHint(sourceName[game.platform])}</p>;
  } else if (game.installState === 'missing' || game.status === 'missing') {
    primary = <p className="sub">{missingText}</p>;
  }

  return (
    <section className="details" data-game-id={game.gameId} aria-label={game.displayTitle}>
      <CoverGlow src={glowSource(game)} />
      {/* Same stage as the Start hero (Joe, 2026-12-16: "eine gemeinsame Sprache"): artwork across the window with its
          gradient, a context line, the wordmark, one fact line and the actions. */}
      <div className="start-hero detail-stage" data-status={game.status}>
        <HeroArt heroId={game.heroId} coverId={game.coverId} />
        {onBack && (
          <button type="button" className="stage-button detail-back" onClick={onBack}>
            <Icon name="back" />{t('Zurück', 'Back')}
          </button>
        )}
        <div className="start-hero-copy">
          <p className="hero-context">
            {game.status === 'running' && <span className="live-dot" aria-hidden="true" />}
            <PlatformLogo platform={game.platform} size={16} />
            {game.platform === 'local' ? t('Manuell hinzugefügt', 'Added manually') : t(`${sourceName[game.platform]}-Version`, `${sourceName[game.platform]} version`)}
          </p>
          <GameTitle as="h1" title={game.displayTitle} logoId={game.logoId} />
          <p className="stage-meta detail-meta">
            {/* Identity line: whether it can start, and how much it was played. */}
            {game.status === 'running' ? <span className="installation running">{ui.running}</span>
              : game.status === 'notInstalled' ? <span className="installation owned">{status.notInstalled}</span>
                : game.installState === 'installed' && game.status !== 'missing' && <span className="installation">{status.installed}</span>}
            {!game.isTechnical && game.playtimeMinutes != null && game.playtimeMinutes > 0 && <span>{t(`${formatDuration(game.playtimeMinutes)} gespielt`, `${formatDuration(game.playtimeMinutes)} played`)}</span>}
            {game.lastPlayedAt && <span>{t(`zuletzt ${formatAgo(game.lastPlayedAt)}`, `last played ${formatAgo(game.lastPlayedAt)}`)}</span>}
          </p>
          {otherVersions.length > 0 && onOpenVersion && (
            <p className="other-versions">
              <span>{t('Auch in deiner Bibliothek:', 'Also in your library:')}</span>
              {otherVersions.map(other => (
                <button key={other.gameId} type="button" className="platform-pill" data-platform={other.platform} onClick={() => onOpenVersion(other.gameId)}
                  aria-label={t(`${sourceName[other.platform]}-Version öffnen`, `Open the ${sourceName[other.platform]} version`)}>
                  <PlatformLogo platform={other.platform} size={14} />{sourceName[other.platform]}{other.installState === 'installed' && <span className="other-installed"> · {t('installiert', 'installed')}</span>}
                </button>
              ))}
            </p>
          )}
          <div className="stage-actions detail-actions">
            <div className="detail-primary">{primary}</div>
            {!game.isTechnical && (
              <button type="button" className="stage-button round-action favorite-action" aria-label={ui.favorite} aria-pressed={game.favorite} disabled={!onFavorite || savingFavorite} onClick={async () => {
                if (!onFavorite) return;
                setSavingFavorite(true);
                try {
                  await onFavorite(!game.favorite);
                } finally {
                  setSavingFavorite(false);
                }
              }}>
                <span aria-hidden="true">{game.favorite ? '★' : '☆'}</span>
              </button>
            )}
            {!game.isTechnical && onHidden && (
              <button ref={moreButton} type="button" className="stage-button round-action more-action" aria-haspopup="menu" aria-expanded={!!menu} disabled={savingHidden}
                aria-label={t('Weitere Aktionen', 'More actions')} title={t('Weitere Aktionen', 'More actions')}
                onClick={event => {
                  const box = event.currentTarget.getBoundingClientRect();
                  setMenu({ x: box.left, y: box.bottom + 8 });
                }}>
                <span aria-hidden="true">⋯</span>
              </button>
            )}
            {menu && onHidden && (
              <ContextMenu x={menu.x} y={menu.y} onClose={() => { setMenu(null); moreButton.current?.focus(); }} items={[{
                label: game.hidden ? t('Einblenden', 'Show again') : t('Ausblenden', 'Hide'),
                onSelect: async () => {
                  setSavingHidden(true);
                  try {
                    await onHidden(!game.hidden);
                  } finally {
                    setSavingHidden(false);
                  }
                },
              }]} />
            )}
          </div>
        </div>
      </div>
      {!game.isTechnical && (
        <dl className="facts">
          <div><dt>{ui.playtime}</dt><dd>{playtime ?? ui.noPlaytime}</dd></div>
          {game.lastPlayedAt && (
            <div><dt>{ui.lastPlayed}</dt><dd>{formatDateTime(game.lastPlayedAt)}</dd></div>
          )}
          <div><dt>{t('Plattform', 'Platform')}</dt><dd className="platform-name"><PlatformLogo platform={game.platform} size={16} />{game.platform === 'local' ? t('Manuell', 'Manual') : sourceName[game.platform]}</dd></div>
          {!Number.isNaN(Date.parse(game.addedAt)) && <div><dt>{t('In der Bibliothek seit', 'In library since')}</dt><dd>{new Intl.DateTimeFormat(language, { dateStyle: 'medium' }).format(new Date(game.addedAt))}</dd></div>}
        </dl>
      )}
    </section>
  );
}
