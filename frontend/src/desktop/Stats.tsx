// Statistics ("Aktivität"): a personal overview from the library and ICHI's sessions, in the language of Home,
// Library and the game page. Only existing data: playtime per game, sessions (ADR-0007), synced achievements.
import { useState } from 'react';
import type { Api, GameDto, PlaySession } from '../shared/ipc/api';
import { formatDuration, useI18n } from '../shared/i18n';
import { libraryStats } from '../shared/library/insights';
import { sessionsByDay } from '../shared/library/history';
import { useLanguage, useTranslation } from '../shared/locale';
import { AchievementOverview } from './Achievements';
import { CoverArt, HeroArt } from './CoverArt';
import { artworkUrl } from '../shared/ipc/artwork';
import { ActivityOverview, useRecentSessions, type ActivityRange } from './History';
import { Icon } from './Icons';
import { PlatformLogo } from './PlatformLogo';

/** "1.234 h" from minutes; below ten hours with minutes. */
export function formatHours(minutes: number, language = 'de'): string {
  if (minutes < 600) return formatDuration(minutes);
  return `${Math.round(minutes / 60).toLocaleString(language)} h`;
}

/** One row per game and day: its sessions (newest first, as given) and their minutes, the latest played game first. */
function perGame(sessions: PlaySession[]) {
  const rows = new Map<string, { gameId: string; sessions: PlaySession[]; minutes: number }>();
  for (const session of sessions) {
    const row = rows.get(session.gameId) ?? { gameId: session.gameId, sessions: [], minutes: 0 };
    row.sessions.push(session);
    row.minutes += session.minutes;
    rows.set(session.gameId, row);
  }
  return [...rows.values()];
}

/** Days shown in "Verlauf" before "Älteren Verlauf anzeigen"; the rest of the history waits folded. */
const HISTORY_DAYS = 3;
/** Most played games shown next to the leading one. */
const TOP_COVERS = 5;

export function StatsPage({ api, games, onOpenGame, onRandom }: { api: Api; games: GameDto[]; onOpenGame: (gameId: string) => void; onRandom: () => void }) {
  const t = useTranslation();
  const language = useLanguage();
  const { sourceName, formatAgo } = useI18n();
  const stats = libraryStats(games);
  const sessions = useRecentSessions(api, games);
  const [range, setRange] = useState<ActivityRange>('days');
  const [allDays, setAllDays] = useState(false);
  const byId = new Map(games.map(game => [game.gameId, game]));
  const played = games.filter(game => !game.isTechnical && !game.hidden && ((game.playtimeMinutes ?? 0) > 0 || game.lastPlayedAt)).length;
  const top = stats.mostPlayed[0];
  const topPlatform = stats.platforms[0]?.minutes || 1;
  const share = (value: number, whole: number) => `${Math.max(2, Math.round((value / whole) * 100))}%`;
  const days = sessions ? sessionsByDay(sessions.filter(session => byId.has(session.gameId))) : [];
  const dayLabel = (day: string) => {
    const date = new Date(`${day}T12:00:00`);
    const today = new Date();
    const yesterday = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1);
    if (date.toDateString() === today.toDateString()) return t('Heute', 'Today');
    if (date.toDateString() === yesterday.toDateString()) return t('Gestern', 'Yesterday');
    return new Intl.DateTimeFormat(language, { weekday: 'long', day: 'numeric', month: 'long' }).format(date);
  };
  const clock = new Intl.DateTimeFormat(language, { hour: '2-digit', minute: '2-digit' });

  return (
    <div className="stats-page">
      {/* Stage: the most played game carries the page, the totals sit on it like the facts of a game page. */}
      <section className="stats-stage" aria-labelledby="stats-title">
        {top && <HeroArt heroId={top.heroId} coverId={top.coverId} />}
        <div className="stats-stage-copy">
          <div className="page-heading">
            <h1 id="stats-title">{t('Statistik', 'Statistics')}</h1>
            <button type="button" className="stage-button" onClick={onRandom}>{t('Überrasch mich', 'Surprise me')}</button>
          </div>
          {/* One number leads (the total), two follow smaller; installed and favorites are a quiet line. */}
          <dl className="stats-totals">
            <div data-weight="lead"><dt>{t('Gespielt insgesamt', 'Total playtime')}</dt><dd>{formatHours(stats.totalMinutes, language)}</dd></div>
            <div><dt>{t('Angespielt', 'Played')}</dt><dd>{played.toLocaleString(language)}</dd><small>{t(`von ${stats.games.toLocaleString(language)} Spielen`, `of ${stats.games.toLocaleString(language)} games`)}</small></div>
            <div><dt>{t('Nie gespielt', 'Never played')}</dt><dd>{stats.neverPlayed.toLocaleString(language)}</dd><small>{stats.games ? t(`${Math.round((stats.neverPlayed / stats.games) * 100)} % der Bibliothek`, `${Math.round((stats.neverPlayed / stats.games) * 100)} % of the library`) : ''}</small></div>
          </dl>
          <p className="stats-facts">{t(`${stats.installed.toLocaleString(language)} installiert · ${stats.favorites.toLocaleString(language)} ${stats.favorites === 1 ? 'Favorit' : 'Favoriten'}`, `${stats.installed.toLocaleString(language)} installed · ${stats.favorites.toLocaleString(language)} ${stats.favorites === 1 ? 'favorite' : 'favorites'}`)}</p>
        </div>
      </section>

      {sessions && <ActivityOverview sessions={sessions} range={range} onRange={setRange} />}

      {top && (
        <section className="stats-section stats-top" aria-labelledby="stats-top">
          <div className="section-head"><h2 id="stats-top">{t('Am meisten gespielt', 'Most played')}</h2><span className="section-note">{t('Spielzeit laut Plattform, sonst in ICHI erfasst', 'Playtime from the platform, otherwise recorded by ICHI')}</span></div>
          <div className="stats-top-layout">
            <button type="button" className="stats-feature" data-game-id={top.gameId} onClick={() => onOpenGame(top.gameId)}>
              <HeroArt heroId={top.heroId} coverId={top.coverId} />
              <span className="stats-feature-copy">
                <span className="stats-rank">1</span>
                <GameTitleText game={top} />
                <span className="stats-feature-meta"><PlatformLogo platform={top.platform} size={14} />{sourceName[top.platform]} · {formatHours(top.playtimeMinutes ?? 0, language)}</span>
              </span>
            </button>
            <ol className="stats-covers" start={2}>
              {stats.mostPlayed.slice(1, 1 + TOP_COVERS).map((game, index) => (
                <li key={game.gameId}>
                  <button type="button" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)}>
                    <span className="stats-cover"><CoverArt coverId={game.coverId} title={game.displayTitle} /><span className="stats-rank">{index + 2}</span></span>
                    <span className="stats-name">{game.displayTitle}<small>{formatHours(game.playtimeMinutes ?? 0, language)}</small></span>
                  </button>
                </li>
              ))}
            </ol>
          </div>
        </section>
      )}

      {days.length > 0 && (
        <section className="stats-section stats-history" aria-labelledby="stats-history">
          <div className="section-head"><h2 id="stats-history">{t('Verlauf', 'History')}</h2><span className="section-note">{t('Sitzungen, mit ICHI gestartet oder erkannt', 'Sessions started or detected by ICHI')}</span></div>
          <ol className="stats-days">
            {(allDays ? days : days.slice(0, HISTORY_DAYS)).map(group => (
              <li key={group.day}>
                <h3>{dayLabel(group.day)}<span>{formatDuration(group.sessions.reduce((sum, session) => sum + session.minutes, 0))}</span></h3>
                <ul>
                  {perGame(group.sessions).map(({ gameId, sessions: list, minutes }) => {
                    const game = byId.get(gameId)!;
                    const first = list[list.length - 1];
                    const latest = list[0];
                    const span = `${clock.format(new Date(first.startedAt))}${latest.endedAt ? `–${clock.format(new Date(latest.endedAt))}` : ` · ${t('läuft', 'running')}`}`;
                    return (
                      <li key={gameId}>
                        <button type="button" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)}>
                          <span className="stats-thumb"><CoverArt coverId={game.coverId} title={game.displayTitle} /></span>
                          <span className="stats-name">{game.displayTitle}<small>{list.length > 1 ? t(`${list.length} Sitzungen · ${span}`, `${list.length} sessions · ${span}`) : span}</small></span>
                          <span className="stats-bar-value">{formatDuration(minutes)}</span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              </li>
            ))}
          </ol>
          {days.length > HISTORY_DAYS && (
            <button type="button" className="shelf-link" aria-expanded={allDays} onClick={() => setAllDays(!allDays)}>
              {allDays ? t('Weniger anzeigen', 'Show less') : t(`Älteren Verlauf anzeigen (${days.length - HISTORY_DAYS} weitere Tage)`, `Show older history (${days.length - HISTORY_DAYS} more days)`)}
            </button>
          )}
        </section>
      )}

      <AchievementOverview api={api} games={stats.mostPlayed} onOpenGame={onOpenGame} />

      {/* Secondary views wait behind one quiet row, like "Mehr zum Spiel" on the game page. */}
      <details className="stats-more">
        <summary>{t('Mehr Statistik', 'More statistics')}<span className="game-more-hint">{t('Plattformen, lange nicht gespielt, neu', 'Platforms, not played in a while, new')}</span><Icon name="chevron" /></summary>
        {stats.platforms.length > 0 && (
          <section className="stats-section" aria-labelledby="stats-platforms">
            <div className="section-head"><h2 id="stats-platforms">{t('Nach Plattform', 'By platform')}</h2></div>
            <ul className="stats-bars">
              {stats.platforms.map(item => (
                <li key={item.platform}>
                  <span className="stats-bar-label"><PlatformLogo platform={item.platform} size={14} /> {sourceName[item.platform]}</span>
                  <span className="stats-bar" data-platform={item.platform} aria-hidden="true"><span style={{ width: share(item.minutes, topPlatform) }} /></span>
                  <span className="stats-bar-value">{formatHours(item.minutes, language)} · {(item.games === 1 ? t('1 Spiel', '1 game') : t(`${item.games} Spiele`, `${item.games} games`))}</span>
                </li>
              ))}
            </ul>
          </section>
        )}

        <div className="stats-columns">
          <CoverShelf title={t('Lange nicht gespielt', 'Not played in a while')} empty={t('Alles in letzter Zeit gespielt.', 'Everything was played recently.')}
            games={stats.forgotten} note={game => game.lastPlayedAt ? formatAgo(game.lastPlayedAt) : ''} onOpenGame={onOpenGame} />
          <CoverShelf title={t('Neu in der Bibliothek', 'New in the library')} empty={t('In den letzten 30 Tagen kam nichts dazu.', 'Nothing was added in the last 30 days.')}
            games={stats.recentlyAdded} note={game => formatAgo(game.addedAt)} onOpenGame={onOpenGame} />
        </div>
        <p className="stats-note">{t('Spielzeit laut Plattform, sonst von ICHI erfasst. Ausgeblendete Spiele und technische Komponenten zählen nicht mit.', 'Playtime from the platform, otherwise tracked by ICHI. Hidden games and technical components are not counted.')}</p>
      </details>
    </div>
  );
}

/** The wordmark when there is one (the title stays as text for screen readers); no heading inside a button. */
function GameTitleText({ game }: { game: GameDto }) {
  const [logo, setLogo] = useState(!!game.logoId);
  return (
    <span className="stats-feature-title">
      <span className={logo ? 'sr-only' : undefined}>{game.displayTitle}</span>
      {logo && game.logoId && <img className="stats-feature-logo" src={artworkUrl(game.logoId, 'original')} alt="" aria-hidden="true" decoding="async" draggable={false} onError={() => setLogo(false)} />}
    </span>
  );
}

function CoverShelf({ title, empty, games, note, onOpenGame }: { title: string; empty: string; games: GameDto[]; note: (game: GameDto) => string; onOpenGame: (gameId: string) => void }) {
  return (
    <section className="stats-section" aria-label={title}>
      <div className="section-head"><h2>{title}</h2></div>
      {games.length === 0 ? <p className="stats-empty">{empty}</p> : (
        <ul className="stats-covers compact">
          {games.map(game => (
            <li key={game.gameId}>
              <button type="button" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)}>
                <span className="stats-cover"><CoverArt coverId={game.coverId} title={game.displayTitle} /></span>
                <span className="stats-name">{game.displayTitle}<small>{note(game)}</small></span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
