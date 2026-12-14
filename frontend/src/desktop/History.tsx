// Play history from ICHI's own sessions: per game on the details page, last weeks on the statistics page.
import type { Api, GameDto } from '../shared/ipc/api';
import type { PlaySession } from '../shared/ipc/types';
import { useStoreValue } from './Store';
import { formatDuration, useI18n } from '../shared/i18n';
import { dailyMinutes, summarize } from '../shared/library/history';
import { useLanguage, useTranslation } from '../shared/locale';

/** Sessions shown on a game page; the summary covers all loaded sessions. */
const SHOWN_SESSIONS = 6;
/** Days on the statistics page's activity chart. */
const ACTIVITY_DAYS = 28;

export function GameHistory({ sessions }: { sessions: PlaySession[] | null | undefined }) {
  const t = useTranslation();
  const language = useLanguage();
  if (!sessions || sessions.length === 0) return null;
  const summary = summarize(sessions);
  const day = new Intl.DateTimeFormat(language, { weekday: 'short', day: 'numeric', month: 'short' });
  const time = new Intl.DateTimeFormat(language, { hour: '2-digit', minute: '2-digit' });
  return (
    <section className="game-history" aria-labelledby="game-history-title">
      <h2 id="game-history-title">{t('Spielverlauf', 'Play history')}</h2>
      <p className="history-summary">
        {t(`${summary.count === 1 ? '1 Sitzung' : `${summary.count} Sitzungen`} im letzten Jahr · ${formatDuration(summary.minutes)} · längste ${formatDuration(summary.longest)}`,
          `${summary.count === 1 ? '1 session' : `${summary.count} sessions`} in the last year · ${formatDuration(summary.minutes)} · longest ${formatDuration(summary.longest)}`)}
      </p>
      <ol className="history-sessions">
        {sessions.slice(0, SHOWN_SESSIONS).map(session => {
          const start = new Date(session.startedAt);
          return (
            <li key={session.startedAt}>
              <span>{day.format(start)}</span>
              <span className="history-time">{time.format(start)}{session.endedAt ? `–${time.format(new Date(session.endedAt))}` : ` · ${t('läuft', 'running')}`}</span>
              <strong>{formatDuration(session.minutes)}</strong>
            </li>
          );
        })}
      </ol>
    </section>
  );
}

/** Minutes per day for the last `days` days as columns; today is last. */
export function ActivityChart({ sessions, days, now = new Date() }: { sessions: PlaySession[]; days: number; now?: Date }) {
  const t = useTranslation();
  const language = useLanguage();
  const { ui } = useI18n();
  const buckets = dailyMinutes(sessions, days, now);
  const top = Math.max(1, ...buckets.map(bucket => bucket.minutes));
  const total = buckets.reduce((sum, bucket) => sum + bucket.minutes, 0);
  const activeDays = buckets.filter(bucket => bucket.minutes > 0).length;
  const label = new Intl.DateTimeFormat(language, { weekday: 'short', day: 'numeric', month: 'short' });
  const short = new Intl.DateTimeFormat(language, { day: 'numeric' });
  return (
    <section className="stats-section activity" aria-labelledby="stats-activity">
      <h2 id="stats-activity">{t(`Letzte ${days} Tage`, `Last ${days} days`)}</h2>
      {total === 0 ? <p className="stats-empty">{t('In dieser Zeit hat ICHI keine Sitzung erfasst.', 'ICHI recorded no session in this time.')}</p> : (
        <>
          <p className="history-summary">{t(`${formatDuration(total)} an ${activeDays === 1 ? '1 Tag' : `${activeDays} Tagen`}, mit ICHI gestartet oder erkannt`, `${formatDuration(total)} on ${activeDays === 1 ? '1 day' : `${activeDays} days`}, started or detected by ICHI`)}</p>
          <ol className="activity-chart" aria-label={ui.playtime}>
            {buckets.map(bucket => {
              const date = new Date(`${bucket.day}T12:00:00`);
              return (
                <li key={bucket.day} title={`${label.format(date)}: ${bucket.minutes ? formatDuration(bucket.minutes) : t('nicht gespielt', 'not played')}`}>
                  <span className="activity-bar" data-empty={bucket.minutes ? undefined : true} style={{ height: `${bucket.minutes ? Math.max(4, Math.round((bucket.minutes / top) * 100)) : 0}%` }} />
                  <span className="activity-day" aria-hidden="true">{short.format(date)}</span>
                </li>
              );
            })}
          </ol>
        </>
      )}
    </section>
  );
}

/** Loads one game's sessions of the last year; reloads when its playtime or last start changes. */
export function GameHistoryPanel({ api, game }: { api: Api; game: GameDto }) {
  const sessions = useStoreValue(() => api.playHistory(game.gameId, 366), `history:${game.gameId}:${game.playtimeMinutes ?? 0}:${game.lastPlayedAt ?? ''}`);
  return <GameHistory sessions={sessions} />;
}

/** The activity chart of the statistics page, reloaded when any playtime changes. */
export function RecentActivity({ api, games }: { api: Api; games: GameDto[] }) {
  const total = games.reduce((sum, game) => sum + (game.playtimeMinutes ?? 0), 0);
  const last = games.reduce((latest, game) => (game.lastPlayedAt && game.lastPlayedAt > latest ? game.lastPlayedAt : latest), '');
  const sessions = useStoreValue(() => api.playHistory(null, ACTIVITY_DAYS), `activity:${total}:${last}`);
  if (!sessions) return null;
  return <ActivityChart sessions={sessions} days={ACTIVITY_DAYS} />;
}
