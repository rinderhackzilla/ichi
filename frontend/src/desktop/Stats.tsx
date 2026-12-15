// Library statistics page: playtime, platforms, most played, forgotten and new games.
import type { ReactNode } from 'react';
import type { GameDto } from '../shared/ipc/api';
import { formatDuration, useI18n } from '../shared/i18n';
import { backlogEstimate, libraryStats } from '../shared/library/insights';
import { useLanguage, useTranslation } from '../shared/locale';
import { CoverArt } from './CoverArt';
import { PlatformLogo } from './PlatformLogo';

/** "1.234 h" from minutes; below ten hours with minutes. */
export function formatHours(minutes: number, language = 'de'): string {
  if (minutes < 600) return formatDuration(minutes);
  return `${Math.round(minutes / 60).toLocaleString(language)} h`;
}

export function StatsPage({ games, history, mainStory, onOpenGame, onRandom }: { games: GameDto[]; history?: ReactNode; mainStory?: ReadonlyMap<string, number>; onOpenGame: (gameId: string) => void; onRandom: () => void }) {
  const t = useTranslation();
  const language = useLanguage();
  const { sourceName, formatAgo } = useI18n();
  const stats = libraryStats(games);
  const backlog = mainStory && mainStory.size > 0 ? backlogEstimate(games, mainStory) : null;
  const topMinutes = stats.platforms[0]?.minutes || 1;
  const topGame = stats.mostPlayed[0]?.playtimeMinutes || 1;
  const share = (value: number, whole: number) => `${Math.max(2, Math.round((value / whole) * 100))}%`;

  return (
    <div className="stats-page">
      <div className="page-heading">
        <h1>{t('Statistik', 'Statistics')}</h1>
        <button type="button" onClick={onRandom}>{t('Überrasch mich', 'Surprise me')}</button>
      </div>
      <div className="stats-tiles">
        <div className="stats-tile"><span>{t('Gespielt insgesamt', 'Total playtime')}</span><strong>{formatHours(stats.totalMinutes, language)}</strong></div>
        <div className="stats-tile"><span>{t('Spiele', 'Games')}</span><strong>{stats.games}</strong><small>{t(`${stats.installed} installiert`, `${stats.installed} installed`)}</small></div>
        <div className="stats-tile"><span>{t('Nie gespielt', 'Never played')}</span><strong>{stats.neverPlayed}</strong><small>{stats.games ? t(`${Math.round((stats.neverPlayed / stats.games) * 100)} % der Bibliothek`, `${Math.round((stats.neverPlayed / stats.games) * 100)} % of the library`) : ''}</small></div>
        <div className="stats-tile"><span>{t('Favoriten', 'Favorites')}</span><strong>{stats.favorites}</strong></div>
        {backlog && (
          <div className="stats-tile"><span>{t('Noch zu spielen', 'Left to play')}</span><strong>{formatHours(backlog.minutes, language)}</strong>
            <small>{t(`Hauptgeschichten von ${backlog.games} ${backlog.games === 1 ? 'Spiel' : 'Spielen'}, laut deinen HowLongToBeat-Zeiten`, `Main stories of ${backlog.games} ${backlog.games === 1 ? 'game' : 'games'}, from your HowLongToBeat times`)}</small></div>
        )}
      </div>

      {history}

      {stats.platforms.length > 0 && (
        <section className="stats-section" aria-labelledby="stats-platforms">
          <h2 id="stats-platforms">{t('Nach Plattform', 'By platform')}</h2>
          <ul className="stats-bars">
            {stats.platforms.map(item => (
              <li key={item.platform}>
                <span className="stats-bar-label"><PlatformLogo platform={item.platform} size={14} /> {sourceName[item.platform]}</span>
                <span className="stats-bar" data-platform={item.platform} aria-hidden="true"><span style={{ width: share(item.minutes, topMinutes) }} /></span>
                <span className="stats-bar-value">{formatHours(item.minutes, language)} · {(item.games === 1 ? t('1 Spiel', '1 game') : t(`${item.games} Spiele`, `${item.games} games`))}</span>
              </li>
            ))}
          </ul>
        </section>
      )}

      {stats.mostPlayed.length > 0 && (
        <section className="stats-section" aria-labelledby="stats-top">
          <h2 id="stats-top">{t('Am meisten gespielt', 'Most played')}</h2>
          <ol className="stats-ranking">
            {stats.mostPlayed.map((game, index) => (
              <li key={game.gameId}>
                <button type="button" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)}>
                  <span className="stats-rank">{index + 1}</span>
                  <span className="stats-thumb"><CoverArt coverId={game.coverId} title={game.displayTitle} /></span>
                  <span className="stats-name">{game.displayTitle}<small><PlatformLogo platform={game.platform} size={12} /> {sourceName[game.platform]}</small></span>
                  <span className="stats-bar" aria-hidden="true"><span style={{ width: share(game.playtimeMinutes ?? 0, topGame) }} /></span>
                  <span className="stats-bar-value">{formatHours(game.playtimeMinutes ?? 0, language)}</span>
                </button>
              </li>
            ))}
          </ol>
        </section>
      )}

      <div className="stats-columns">
        <GameList title={t('Lange nicht gespielt', 'Not played in a while')} empty={t('Alles in letzter Zeit gespielt.', 'Everything was played recently.')}
          games={stats.forgotten} note={game => game.lastPlayedAt ? formatAgo(game.lastPlayedAt) : ''} onOpenGame={onOpenGame} />
        <GameList title={t('Neu in der Bibliothek', 'New in the library')} empty={t('In den letzten 30 Tagen kam nichts dazu.', 'Nothing was added in the last 30 days.')}
          games={stats.recentlyAdded} note={game => formatAgo(game.addedAt)} onOpenGame={onOpenGame} />
      </div>
      <p className="stats-note">{t('Spielzeit laut Plattform, sonst von ICHI erfasst. Ausgeblendete Spiele und technische Komponenten zählen nicht mit.', 'Playtime from the platform, otherwise tracked by ICHI. Hidden games and technical components are not counted.')}</p>
    </div>
  );
}

function GameList({ title, empty, games, note, onOpenGame }: { title: string; empty: string; games: GameDto[]; note: (game: GameDto) => string; onOpenGame: (gameId: string) => void }) {
  return (
    <section className="stats-section">
      <h2>{title}</h2>
      {games.length === 0 ? <p className="stats-empty">{empty}</p> : (
        <ul className="stats-list">
          {games.map(game => (
            <li key={game.gameId}>
              <button type="button" data-game-id={game.gameId} onClick={() => onOpenGame(game.gameId)}>
                <span className="stats-thumb"><CoverArt coverId={game.coverId} title={game.displayTitle} /></span>
                <span className="stats-name">{game.displayTitle}<small>{note(game)}</small></span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
