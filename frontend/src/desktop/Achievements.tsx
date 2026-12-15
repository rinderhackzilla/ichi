import type { Achievement, Api, GameDto } from '../shared/ipc/api';
import { useLanguage, useTranslation } from '../shared/locale';
import { useStoreValue } from './Store';

/** Unlocked first (newest first), then locked ones by name. */
export function orderAchievements(list: readonly Achievement[], language: string): Achievement[] {
  const { compare } = new Intl.Collator(language);
  return [...list].sort((a, b) =>
    Number(!!b.unlockedAt) - Number(!!a.unlockedAt)
    || (b.unlockedAt ?? '').localeCompare(a.unlockedAt ?? '')
    || compare(a.name, b.name));
}

/** Shown before "Alle Erfolge" is opened. */
const PREVIEW = 6;

/**
 * Achievements synced from the platform account (ADR-0015, Steam today) through `game_achievements`.
 * Renders nothing while loading, without an account or for games without achievements.
 */
export function GameAchievements({ api, game }: { api: Api; game: GameDto }) {
  const t = useTranslation();
  const language = useLanguage();
  const list = useStoreValue(() => api.gameAchievements(game.gameId), `achievements:${game.gameId}:${game.lastPlayedAt ?? ''}`);
  if (!list || list.length === 0) return null;
  const ordered = orderAchievements(list, language);
  const unlocked = ordered.filter(item => item.unlockedAt).length;
  const percent = Math.round((unlocked / ordered.length) * 100);
  const date = new Intl.DateTimeFormat(language, { dateStyle: 'medium' });
  const item = (achievement: Achievement) => {
    const secret = achievement.hidden && !achievement.unlockedAt;
    return (
      <li key={achievement.key} className="achievement" data-unlocked={achievement.unlockedAt ? '' : undefined}>
        <span className="achievement-mark" aria-hidden="true">{achievement.unlockedAt ? '✓' : ''}</span>
        <span className="achievement-copy">
          <strong>{secret ? t('Verborgener Erfolg', 'Hidden achievement') : achievement.name}</strong>
          {!secret && achievement.description && <span>{achievement.description}</span>}
        </span>
        <span className="achievement-meta">
          {achievement.unlockedAt ? date.format(new Date(achievement.unlockedAt)) : t('Gesperrt', 'Locked')}
          {achievement.rarity != null && <> · {t(`${achievement.rarity.toLocaleString(language, { maximumFractionDigits: 1 })} % der Spieler`, `${achievement.rarity.toLocaleString(language, { maximumFractionDigits: 1 })} % of players`)}</>}
        </span>
      </li>
    );
  };
  return (
    <section className="game-achievements" aria-label={t('Erfolge', 'Achievements')}>
      <div className="section-head">
        <h2>{t('Erfolge', 'Achievements')}</h2>
        <span className="section-note">{t(`${unlocked} von ${ordered.length} · ${percent} %`, `${unlocked} of ${ordered.length} · ${percent} %`)}</span>
      </div>
      <div className="achievement-progress" role="progressbar" aria-label={t('Fortschritt', 'Progress')} aria-valuemin={0} aria-valuemax={ordered.length} aria-valuenow={unlocked}>
        <span style={{ width: `${percent}%` }} />
      </div>
      <ul className="achievement-list">{ordered.slice(0, PREVIEW).map(item)}</ul>
      {ordered.length > PREVIEW && (
        <details className="achievement-more">
          <summary>{t(`Alle ${ordered.length} Erfolge`, `All ${ordered.length} achievements`)}</summary>
          <ul className="achievement-list">{ordered.slice(PREVIEW).map(item)}</ul>
        </details>
      )}
      <p className="section-source">{t('Aus deinem verbundenen Konto synchronisiert.', 'Synced from your connected account.')}</p>
    </section>
  );
}

/**
 * Statistics page: achievements of the most played games (one `game_achievements` call each, no new data source).
 * Only games with synced achievements count; without any the section stays out.
 */
export function AchievementOverview({ api, games, onOpenGame }: { api: Api; games: GameDto[]; onOpenGame: (gameId: string) => void }) {
  const t = useTranslation();
  const language = useLanguage();
  const key = games.map(game => game.gameId).join(',');
  const lists = useStoreValue(() => Promise.all(games.map(game => api.gameAchievements(game.gameId).catch(() => [] as Achievement[]))), `achievement-overview:${key}`);
  if (!lists) return null;
  const rows = games.map((game, index) => ({ game, list: lists[index] ?? [] })).filter(row => row.list.length > 0);
  if (rows.length === 0) return null;
  const total = rows.reduce((sum, row) => sum + row.list.length, 0);
  const unlocked = rows.reduce((sum, row) => sum + row.list.filter(item => item.unlockedAt).length, 0);
  const recent = rows.flatMap(row => row.list.filter(item => item.unlockedAt).map(item => ({ game: row.game, item })))
    .sort((a, b) => (b.item.unlockedAt ?? '').localeCompare(a.item.unlockedAt ?? '')).slice(0, 5);
  const date = new Intl.DateTimeFormat(language, { dateStyle: 'medium' });
  const percent = (part: number, whole: number) => Math.round((part / whole) * 100);
  return (
    <section className="stats-section stats-achievements" aria-labelledby="stats-achievements">
      <div className="section-head">
        <h2 id="stats-achievements">{t('Erfolge', 'Achievements')}</h2>
        <span className="section-note">{t(`${unlocked} von ${total} · ${percent(unlocked, total)} %`, `${unlocked} of ${total} · ${percent(unlocked, total)} %`)}</span>
      </div>
      <div className="achievement-progress" role="progressbar" aria-label={t('Fortschritt', 'Progress')} aria-valuemin={0} aria-valuemax={total} aria-valuenow={unlocked}>
        <span style={{ width: `${percent(unlocked, total)}%` }} />
      </div>
      <div className="stats-achievement-columns">
        <ul className="stats-game-progress" aria-label={t('Fortschritt je Spiel', 'Progress per game')}>
          {rows.map(row => {
            const done = row.list.filter(item => item.unlockedAt).length;
            return (
              <li key={row.game.gameId}>
                <button type="button" data-game-id={row.game.gameId} onClick={() => onOpenGame(row.game.gameId)}>
                  <span className="stats-name">{row.game.displayTitle}<small>{t(`${done} von ${row.list.length}`, `${done} of ${row.list.length}`)}</small></span>
                  <span className="stats-bar" aria-hidden="true"><span style={{ width: `${Math.max(2, percent(done, row.list.length))}%` }} /></span>
                  <span className="stats-bar-value">{percent(done, row.list.length)} %</span>
                </button>
              </li>
            );
          })}
        </ul>
        {recent.length > 0 && (
          <div>
            <h3>{t('Zuletzt freigeschaltet', 'Recently unlocked')}</h3>
            <ul className="achievement-list single">
              {recent.map(({ game, item }) => (
                <li key={`${game.gameId}:${item.key}`} className="achievement" data-unlocked="">
                  <span className="achievement-mark" aria-hidden="true">✓</span>
                  <span className="achievement-copy"><strong>{item.name}</strong><span>{game.displayTitle}</span></span>
                  <span className="achievement-meta">{date.format(new Date(item.unlockedAt!))}</span>
                </li>
              ))}
            </ul>
          </div>
        )}
      </div>
      <p className="section-source">{t('Aus verbundenen Konten, für deine meistgespielten Spiele.', 'From connected accounts, for your most played games.')}</p>
    </section>
  );
}
