// Play history from ICHI's own sessions: per game on the details page, last weeks on the statistics page.
import type { Api, GameDto } from '../shared/ipc/api';
import type { PlaySession } from '../shared/ipc/types';
import { useStoreValue } from './Store';
import { formatDuration, useI18n } from '../shared/i18n';
import { dailyMinutes, monthlyMinutes, summarize } from '../shared/library/history';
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
      <div className="section-head"><h2 id="game-history-title">{t('Spielverlauf', 'Play history')}</h2><span className="section-note">{t('mit ICHI erfasst', 'recorded by ICHI')}</span></div>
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
              <span className="history-bar" aria-hidden="true"><span style={{ width: `${Math.max(3, Math.round((session.minutes / Math.max(1, summary.longest)) * 100))}%` }} /></span>
              <strong>{formatDuration(session.minutes)}</strong>
            </li>
          );
        })}
      </ol>
    </section>
  );
}

export type ActivityRange = 'days' | 'months';

/**
 * Activity of the statistics page from ICHI's sessions: the last 28 days or the last 12 months as columns, current
 * period last. Columns carry their value as a title and in the summary line, so the chart reads without colour.
 */
export function ActivityOverview({ sessions, range, onRange, now = new Date() }: { sessions: PlaySession[]; range: ActivityRange; onRange: (range: ActivityRange) => void; now?: Date }) {
  const t = useTranslation();
  const language = useLanguage();
  const { ui } = useI18n();
  const columns = range === 'days'
    ? dailyMinutes(sessions, ACTIVITY_DAYS, now).map(bucket => {
      const date = new Date(`${bucket.day}T12:00:00`);
      return { key: bucket.day, minutes: bucket.minutes, label: new Intl.DateTimeFormat(language, { weekday: 'short', day: 'numeric', month: 'short' }).format(date), short: new Intl.DateTimeFormat(language, { day: 'numeric' }).format(date) };
    })
    : monthlyMinutes(sessions, 12, now).map(bucket => {
      const date = new Date(`${bucket.month}-15T12:00:00`);
      return { key: bucket.month, minutes: bucket.minutes, label: new Intl.DateTimeFormat(language, { month: 'long', year: 'numeric' }).format(date), short: new Intl.DateTimeFormat(language, { month: 'short' }).format(date) };
    });
  const top = Math.max(1, ...columns.map(column => column.minutes));
  const total = columns.reduce((sum, column) => sum + column.minutes, 0);
  const active = columns.filter(column => column.minutes > 0).length;
  const title = range === 'days' ? t(`Letzte ${ACTIVITY_DAYS} Tage`, `Last ${ACTIVITY_DAYS} days`) : t('Letzte 12 Monate', 'Last 12 months');
  const activeText = range === 'days'
    ? (active === 1 ? t('1 Tag', '1 day') : t(`${active} Tagen`, `${active} days`))
    : (active === 1 ? t('1 Monat', '1 month') : t(`${active} Monaten`, `${active} months`));
  return (
    <section className="stats-section activity" aria-labelledby="stats-activity" data-range={range}>
      <div className="section-head">
        <h2 id="stats-activity">{title}</h2>
        <div className="segment" role="group" aria-label={t('Zeitraum', 'Period')}>
          <button type="button" className="segment-item" aria-pressed={range === 'days'} onClick={() => onRange('days')}>{t('4 Wochen', '4 weeks')}</button>
          <button type="button" className="segment-item" aria-pressed={range === 'months'} onClick={() => onRange('months')}>{t('12 Monate', '12 months')}</button>
        </div>
      </div>
      {total === 0 ? <p className="stats-empty">{t('In dieser Zeit hat ICHI keine Sitzung erfasst.', 'ICHI recorded no session in this time.')}</p> : (
        <>
          <p className="history-summary">{range === 'days'
            ? t(`${formatDuration(total)} an ${activeText}, mit ICHI gestartet oder erkannt`, `${formatDuration(total)} on ${activeText}, started or detected by ICHI`)
            : t(`${formatDuration(total)} in ${activeText}, mit ICHI gestartet oder erkannt`, `${formatDuration(total)} in ${activeText}, started or detected by ICHI`)}</p>
          <ol className="activity-chart" aria-label={ui.playtime} style={{ gridTemplateColumns: `repeat(${columns.length}, minmax(0, 1fr))` }}>
            {columns.map(column => (
              <li key={column.key} title={`${column.label}: ${column.minutes ? formatDuration(column.minutes) : t('nicht gespielt', 'not played')}`}>
                <span className="activity-bar" data-empty={column.minutes ? undefined : true} style={{ height: `${column.minutes ? Math.max(4, Math.round((column.minutes / top) * 100)) : 0}%` }} />
                <span className="activity-day" aria-hidden="true">{column.short}</span>
              </li>
            ))}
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

/** ICHI sessions of the last year for the statistics page, reloaded when any playtime or last start changes. */
export function useRecentSessions(api: Api, games: GameDto[]) {
  const total = games.reduce((sum, game) => sum + (game.playtimeMinutes ?? 0), 0);
  const last = games.reduce((latest, game) => (game.lastPlayedAt && game.lastPlayedAt > latest ? game.lastPlayedAt : latest), '');
  return useStoreValue(() => api.playHistory(null, 366), `activity:${total}:${last}`);
}
