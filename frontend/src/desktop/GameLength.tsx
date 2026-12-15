// Module "HowLongToBeat" (ADR-0022): how long a game takes, from HowLongToBeat, noted by the user.
// HowLongToBeat has no official interface, so ICHI fetches nothing from it: the user opens the site from here
// and enters the times. Idea from the HLTB for Deck plugin (MIT); no code is taken.
import { useEffect, useState, type FormEvent } from 'react';
import { formatDuration } from '../shared/i18n';
import type { Api, GameDto, GameLength } from '../shared/ipc/api';
import { minutesLeft } from '../shared/library/insights';
import { useLanguage, useTranslation } from '../shared/locale';
import { Icon } from './Icons';

/** The user's noted times by game ID; reloads with the library (`revision`), empty while the module is off. */
export function useGameLengths(api: Api, revision: unknown, enabled: boolean): Map<string, GameLength> {
  const [lengths, setLengths] = useState<Map<string, GameLength>>(() => new Map());
  useEffect(() => {
    if (!enabled) {
      setLengths(new Map());
      return;
    }
    let live = true;
    api.modules.gameLengths().then(list => live && setLengths(new Map(list.map(length => [length.gameId, length]))), error => console.error(error));
    return () => { live = false; };
  }, [api, revision, enabled]);
  return lengths;
}

/** Main-story minutes by game ID, for suggestions and statistics. */
export function mainStory(lengths: Map<string, GameLength>): Map<string, number> {
  const result = new Map<string, number>();
  for (const [id, length] of lengths) if (length.mainMinutes) result.set(id, length.mainMinutes);
  return result;
}

/** Hours as the user writes them ("12", "12,5", "12.5") to minutes; empty → null, unreadable → NaN. */
export function hoursToMinutes(text: string): number | null {
  const trimmed = text.trim().replace(',', '.');
  if (!trimmed) return null;
  if (!/^\d{1,4}(\.\d{1,2})?$/.test(trimmed)) return Number.NaN;
  return Math.round(Number(trimmed) * 60);
}

/** Lengths read in hours: "18 h", "28,5 h"; under an hour in minutes. */
export function formatLength(minutes: number, language: string): string {
  if (minutes < 60) return formatDuration(minutes);
  return `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(Math.round((minutes / 60) * 10) / 10)} h`;
}

const toHours = (minutes: number | null) => minutes ? String(Math.round((minutes / 60) * 10) / 10).replace('.', ',') : '';

export function GameLengthPanel({ api, game, length, canEdit }: { api: Api; game: GameDto; length: GameLength | undefined; canEdit: boolean }) {
  const t = useTranslation();
  const language = useLanguage();
  const [editing, setEditing] = useState(false);
  const has = !!length && (length.mainMinutes || length.extraMinutes || length.completeMinutes);
  const main = length?.mainMinutes ?? null;
  const played = game.playtimeMinutes ?? 0;
  const left = minutesLeft(game, main ?? undefined);
  const percent = main ? Math.min(100, Math.round((played / main) * 100)) : 0;
  const rows: [string, number | null][] = [
    [t('Hauptgeschichte', 'Main story'), length?.mainMinutes ?? null],
    [t('Mit Extras', 'Main + extras'), length?.extraMinutes ?? null],
    [t('Komplett', 'Completionist'), length?.completeMinutes ?? null],
  ];
  const open = () => void api.modules.openHltb(length?.hltbId ?? null, game.displayTitle).catch(error => console.error(error));
  const number = new Intl.NumberFormat(language);
  const hours = (minutes: number) => formatLength(minutes, language);

  return (
    <section className="game-length" aria-labelledby="game-length-title">
      <h2 id="game-length-title">{t('Spieldauer', 'How long to beat')}</h2>
      {has ? (
        <>
          <dl className="length-values">
            {rows.map(([label, minutes]) => minutes ? <div key={label}><dt>{label}</dt><dd>{hours(minutes)}</dd></div> : null)}
          </dl>
          {main && (
            <div className="length-progress">
              <span className="length-bar" role="progressbar" aria-label={t('Fortschritt in der Hauptgeschichte', 'Progress through the main story')}
                aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent}><span style={{ width: `${percent}%` }} /></span>
              <p>
                {left === null
                  ? t(`${hours(played)} gespielt, so lang wie die Hauptgeschichte oder länger.`, `${hours(played)} played, as long as the main story or longer.`)
                  : t(`${hours(played)} von ${hours(main)} gespielt (${number.format(percent)} %), noch etwa ${hours(left)}.`,
                    `${hours(played)} of ${hours(main)} played (${number.format(percent)}%), about ${hours(left)} to go.`)}
              </p>
            </div>
          )}
        </>
      ) : (
        <p className="length-empty">{t('Noch keine Zeiten eingetragen. Öffne HowLongToBeat und trag die Zeiten hier ein.', 'No times yet. Open HowLongToBeat and enter the times here.')}</p>
      )}
      <div className="length-actions">
        <button type="button" onClick={open}><Icon name="external" />{length?.hltbId ? t('Auf HowLongToBeat ansehen', 'View on HowLongToBeat') : t('Auf HowLongToBeat suchen', 'Search on HowLongToBeat')}</button>
        {canEdit && !editing && <button type="button" onClick={() => setEditing(true)}>{has ? t('Zeiten ändern', 'Change times') : t('Zeiten eintragen', 'Enter times')}</button>}
      </div>
      {editing && <LengthForm api={api} game={game} length={length} onDone={() => setEditing(false)} />}
      <p className="length-note">{t('Zeiten von HowLongToBeat, von dir eingetragen. ICHI fragt HowLongToBeat nicht selbst ab.', 'Times from HowLongToBeat, entered by you. ICHI does not query HowLongToBeat itself.')}</p>
    </section>
  );
}

function LengthForm({ api, game, length, onDone }: { api: Api; game: GameDto; length: GameLength | undefined; onDone: () => void }) {
  const t = useTranslation();
  const [main, setMain] = useState(toHours(length?.mainMinutes ?? null));
  const [extra, setExtra] = useState(toHours(length?.extraMinutes ?? null));
  const [complete, setComplete] = useState(toHours(length?.completeMinutes ?? null));
  const [link, setLink] = useState(length?.hltbId ? String(length.hltbId) : '');
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const save = async (values: [string, string, string, string]) => {
    const minutes = values.slice(0, 3).map(hoursToMinutes);
    if (minutes.some(value => Number.isNaN(value) || (value !== null && (value < 1 || value > 60000)))) {
      setProblem(t('Bitte Stunden zwischen 0,1 und 1000 eingeben, zum Beispiel 12 oder 12,5.', 'Please enter hours between 0.1 and 1000, for example 12 or 12.5.'));
      return;
    }
    setBusy(true);
    setProblem(null);
    try {
      const result = await api.modules.setGameLength(game.gameId, minutes[0], minutes[1], minutes[2], values[3].trim() || null);
      if (result === 'invalidLink') setProblem(t('Das ist kein Link zu einem Spiel auf HowLongToBeat. Erwartet: howlongtobeat.com/game/12345 oder die Nummer.', 'That is not a link to a game on HowLongToBeat. Expected: howlongtobeat.com/game/12345 or the number.'));
      else if (result === 'invalidValue') setProblem(t('Bitte Stunden zwischen 0,1 und 1000 eingeben.', 'Please enter hours between 0.1 and 1000.'));
      else onDone();
    } catch (error) {
      console.error(error);
      setProblem(t('Die Zeiten konnten nicht gespeichert werden.', 'The times could not be saved.'));
    } finally {
      setBusy(false);
    }
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    void save([main, extra, complete, link]);
  };

  return (
    <form className="length-form" onSubmit={submit} aria-label={t('Zeiten eintragen', 'Enter times')}>
      <fieldset disabled={busy}>
        <label><span>{t('Hauptgeschichte (Std.)', 'Main story (h)')}</span><input inputMode="decimal" value={main} onChange={event => setMain(event.target.value)} /></label>
        <label><span>{t('Mit Extras (Std.)', 'Main + extras (h)')}</span><input inputMode="decimal" value={extra} onChange={event => setExtra(event.target.value)} /></label>
        <label><span>{t('Komplett (Std.)', 'Completionist (h)')}</span><input inputMode="decimal" value={complete} onChange={event => setComplete(event.target.value)} /></label>
        <label className="length-link"><span>{t('Link zur Spielseite (optional)', 'Link to the game page (optional)')}</span>
          <input value={link} placeholder="https://howlongtobeat.com/game/…" onChange={event => setLink(event.target.value)} /></label>
        {problem && <p role="alert" className="length-problem">{problem}</p>}
        <div className="length-form-actions">
          <button type="submit" className="primary">{t('Speichern', 'Save')}</button>
          <button type="button" onClick={onDone}>{t('Abbrechen', 'Cancel')}</button>
          {length && <button type="button" onClick={() => void save(['', '', '', ''])}>{t('Zeiten entfernen', 'Remove times')}</button>}
        </div>
      </fieldset>
    </form>
  );
}
