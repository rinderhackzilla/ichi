import { useEffect, useRef, useState } from 'react';
import type { Api, GameDto } from '../shared/ipc/api';
import { artworkPreviewUrl } from '../shared/ipc/artwork';
import { useI18n } from '../shared/i18n';
import { useTranslation } from '../shared/locale';

type ManualApi = Api['manual'];
type Pick = NonNullable<Awaited<ReturnType<ManualApi['pickExe']>>>;
type Folder = NonNullable<Awaited<ReturnType<ManualApi['pickFolder']>>>;
type Candidates = Awaited<ReturnType<ManualApi['search']>>;
type Added = Awaited<ReturnType<ManualApi['add']>>;

const errors: Record<string, [string, string]> = {
  LOCAL_TARGET_INVALID: ['Wähle eine gültige Windows-Programmdatei (.exe).', 'Choose a valid Windows executable (.exe).'],
  LOCAL_FOLDER_INVALID: ['Der gewählte Ordner ist nicht verfügbar.', 'The selected folder is unavailable.'],
  LOCAL_FIELDS_INVALID: ['Prüfe Titel und Startparameter.', 'Check the title and launch arguments.'],
  LOCAL_PICK_EXPIRED: ['Wähle die EXE und ihre Ordner erneut.', 'Choose the executable and its folders again.'],
  LOCAL_DUPLICATE: ['Diese EXE ist bereits als manuelles Spiel hinzugefügt.', 'This executable has already been added as a manual game.'],
  LOCAL_TARGET_PLATFORM_OWNED: ['Diese EXE gehört bereits zu einem Plattformeintrag.', 'This executable already belongs to a game from a platform.'],
  LOCAL_NOT_FOUND: ['Der Eintrag ist nicht mehr verfügbar.', 'The entry is no longer available.'],
};

function failureMessage(failure: unknown, t: ReturnType<typeof useTranslation>) {
  const error = errors[(failure as { code?: string } | null)?.code ?? ''];
  return error ? t(...error) : t('Die Änderung konnte nicht gespeichert werden.', 'Could not save your change.');
}

export function ManualGameDialog({ api, onCancel, onAdded, onVisit }: {
  api: Api;
  onCancel: () => void;
  onAdded: (added: Added) => void;
  onVisit: (gameId: string) => void;
}) {
  const t = useTranslation();
  const [picked, setPicked] = useState<Pick | null>(null);
  const [title, setTitle] = useState('');
  const [args, setArgs] = useState('');
  const [work, setWork] = useState<Folder | null>(null);
  const [install, setInstall] = useState<Folder | null>(null);
  const [term, setTerm] = useState('');
  const [provider, setProvider] = useState(false);
  const [matches, setMatches] = useState<Candidates | null>(null);
  const [selected, setSelected] = useState('');
  const [confirmed, setConfirmed] = useState<Candidates[number] | null>(null);
  const [waiting, setWaiting] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [existingId, setExistingId] = useState<string | null>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const requests = useRef(0);
  const focusReturn = useRef(document.activeElement);

  useEffect(() => {
    const element = dialog.current;
    const previous = focusReturn.current;
    element?.showModal();
    return () => {
      element?.close();
      if (previous instanceof HTMLElement) previous.focus();
    };
  }, []);

  async function search(target: Pick, value: string) {
    const request = ++requests.current;
    setWaiting(true);
    setSearchError(null);
    setMatches(null);
    setSelected('');
    setConfirmed(null);
    try {
      const results = await api.manual.search(target.pickRef, value);
      if (requests.current === request) {
        setMatches(results);
        setSelected(results.length === 1 ? results[0].matchRef : '');
      }
    } catch {
      if (requests.current === request) setSearchError(t('SteamGridDB ist gerade nicht verfügbar. Du kannst das Spiel trotzdem hinzufügen.', 'SteamGridDB is unavailable. You can still add the game.'));
    } finally {
      if (requests.current === request) setWaiting(false);
    }
  }

  async function pickExe() {
    setBusy(true);
    setError(null);
    setExistingId(null);
    try {
      const value = await api.manual.pickExe();
      if (!value) return;
      const current = ++requests.current;
      setWaiting(false);
      setPicked(value);
      setWork(null);
      setInstall(null);
      setTerm(value.searchTerm);
      setTitle(value.check.state === 'reactivatable' ? value.check.title : value.searchTerm);
      setMatches(null);
      setConfirmed(null);
      setSearchError(null);
      setProvider(false);
      if (value.check.state === 'duplicate' || value.check.state === 'platformOwned') {
        setExistingId(value.check.gameId);
        setError(t(...errors[value.check.state === 'duplicate' ? 'LOCAL_DUPLICATE' : 'LOCAL_TARGET_PLATFORM_OWNED']));
      } else if (!(value.check.state === 'reactivatable' && value.check.linked)) {
        void api.sgdb.status().then(status => {
          if (requests.current !== current) return;
          const enabled = status.enabled && status.keyConfigured;
          setProvider(enabled);
          if (enabled && value.searchTerm) void search(value, value.searchTerm);
        }, () => {});
      }
    } catch (failure) {
      setError(failureMessage(failure, t));
    } finally {
      setBusy(false);
    }
  }

  async function pickFolder(kind: Parameters<ManualApi['pickFolder']>[1]) {
    if (!picked) return;
    setBusy(true);
    setError(null);
    try {
      const folder = await api.manual.pickFolder(picked.pickRef, kind);
      if (folder) (kind === 'workingDir' ? setWork : setInstall)(folder);
    } catch (failure) {
      setError(failureMessage(failure, t));
    } finally {
      setBusy(false);
    }
  }

  async function submit() {
    if (!picked || busy || existingId || !title.trim()) return;
    setBusy(true);
    setError(null);
    try {
      const added = await api.manual.add({
        pickRef: picked.pickRef, title, args, workingRef: work?.pickRef ?? null,
        installRef: install?.pickRef ?? null, matchRef: confirmed?.matchRef ?? null,
      });
      onAdded(added);
    } catch (failure) {
      const id = (failure as { gameId?: string } | null)?.gameId;
      if (id) setExistingId(id);
      setError(failureMessage(failure, t));
    } finally {
      setBusy(false);
    }
  }

  return (
    <dialog ref={dialog} className="dialog manual-game-dialog" aria-labelledby="manual-game-title" onCancel={event => {
      event.preventDefault();
      if (!busy) onCancel();
    }}>
      <h2 id="manual-game-title">{t('Manuelles Spiel hinzufügen', 'Add a manual game')}</h2>
      <button type="button" disabled={busy} onClick={() => void pickExe()}>{t('EXE auswählen', 'Choose executable')}</button>
      {picked && <p className="path" dir="auto">{picked.displayPath}</p>}
      {error && <p className="inline-error" role="alert">{error}</p>}
      {existingId && <button type="button" onClick={() => onVisit(existingId)}>{t('Zum vorhandenen Eintrag', 'Go to existing entry')}</button>}
      <form onSubmit={event => { event.preventDefault(); void submit(); }}>
        {picked && !existingId && (
          <>
            <label>{t('Spieltitel', 'Game title')} <input value={title} onChange={event => setTitle(event.target.value)} required maxLength={160} /></label>
            <label>{t('Startparameter', 'Launch arguments')} <input value={args} onChange={event => setArgs(event.target.value)} maxLength={1024} /></label>
            <div>
              <button type="button" disabled={busy} onClick={() => void pickFolder('workingDir')}>{t('Arbeitsverzeichnis auswählen', 'Choose working directory')}</button>
              <p className="path" dir="auto">{work?.displayPath ?? picked.defaultFolder}</p>
            </div>
            <div>
              <button type="button" disabled={busy} onClick={() => void pickFolder('installDir')}>{t('Installationsverzeichnis auswählen', 'Choose installation directory')}</button>
              <p className="path" dir="auto">{install?.displayPath ?? picked.defaultFolder}</p>
            </div>
            {picked.check.state === 'reactivatable' && <p>{t('Der vorhandene Eintrag wird mit seiner Spielzeit und seinen Bildern reaktiviert.', 'Restoring the existing entry will keep its playtime and artwork.')}</p>}
            {provider && (
              <fieldset>
                <legend>{t('SteamGridDB-Zuordnung', 'SteamGridDB match')}</legend>
                <label>{t('Suchbegriff', 'Search term')} <input value={term} onChange={event => setTerm(event.target.value)} maxLength={160} /></label>
                <button type="button" disabled={waiting || busy || !term.trim()} onClick={() => void search(picked, term)}>{t('Suchen', 'Search')}</button>
                {waiting && <p role="status">{t('Suche und Cover-Vorschauen werden geladen …', 'Loading matches and cover previews …')}</p>}
                {searchError && <p className="sub">{searchError}</p>}
                {matches?.length === 0 && <p className="sub">{t('Keine Treffer.', 'No matches.')}</p>}
                {matches && matches.length > 0 && (
                  <>
                    <div className="sgdb-previews">
                      {matches.map(candidate => <label key={candidate.matchRef}>
                        {candidate.previewRef && <img src={artworkPreviewUrl(candidate.previewRef)} alt="" />}
                        <input type="radio" name="manual-match" checked={selected === candidate.matchRef} onChange={() => {
                          setSelected(candidate.matchRef);
                          setConfirmed(null);
                        }} />
                        {candidate.name}
                      </label>)}
                    </div>
                    <button type="button" disabled={busy || !selected} onClick={() => {
                      const choice = matches.find(candidate => candidate.matchRef === selected);
                      if (choice) { setConfirmed(choice); setTitle(choice.name); }
                    }}>{t('Zuordnung bestätigen', 'Confirm match')}</button>
                    {confirmed && <p role="status">{t(`${confirmed.name} ist zur Zuordnung ausgewählt.`, `Selected ${confirmed.name} as the match.`)}</p>}
                  </>
                )}
              </fieldset>
            )}
          </>
        )}
        <div className="buttons">
          <button type="button" disabled={busy} onClick={onCancel}>{t('Abbrechen', 'Cancel')}</button>
          <button type="submit" className="primary" disabled={!picked || !!existingId || busy || !title.trim()}>
            {picked?.check.state === 'reactivatable' ? t('Reaktivieren', 'Restore') : confirmed || !provider ? t('Spiel hinzufügen', 'Add game') : t('Ohne Zuordnung hinzufügen', 'Add without a match')}
          </button>
        </div>
      </form>
    </dialog>
  );
}

export function ManualGameActions({ game, manual, canEdit, onVisit, onChange }: {
  game: GameDto;
  manual: ManualApi;
  canEdit: boolean;
  onVisit: (gameId: string) => void;
  onChange: () => Promise<void>;
}) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  const [failure, setFailure] = useState<string | null>(null);
  const [pending, setPending] = useState(false);
  const [confirm, setConfirm] = useState(false);

  async function run(action: () => Promise<void>) {
    setFailure(null);
    setPending(true);
    try { await action(); await onChange(); } catch (error) { setFailure(failureMessage(error, t)); }
    setPending(false);
  }

  return (
    <section className="details" aria-label={t('Manueller Eintrag', 'Manual entry')}>
      {game.manualOverlaps.map(pair => (
        <div className="banner" key={pair.platformGameId}>
          <p>{t(`Dieselbe EXE wird jetzt auch von ${sourceName[pair.platform]} verwaltet.`, `${sourceName[pair.platform]} also manages this executable.`)}</p>
          <button type="button" disabled={!canEdit || pending} onClick={() => setConfirm(true)}>{t('Manuellen Eintrag entfernen', 'Remove manual entry')}</button>
          <button type="button" onClick={() => onVisit(pair.platformGameId)}>{t('Zum Plattform-Eintrag', 'Go to platform entry')}</button>
          <button type="button" disabled={!canEdit || pending} onClick={() => void run(() => manual.keepBoth(game.gameId, pair.platformGameId))}>{t('Beide behalten', 'Keep both')}</button>
        </div>
      ))}
      {game.manualOverlaps.length === 0 && !confirm && <button type="button" disabled={!canEdit || pending} onClick={() => setConfirm(true)}>{t('Manuellen Eintrag entfernen', 'Remove manual entry')}</button>}
      {confirm && <div>
        <p>{t('Der Eintrag wird ausgeblendet. Dateien, Spielzeit und Bilder bleiben erhalten.', 'This hides the entry and keeps its files, playtime and artwork.')}</p>
        <button type="button" disabled={pending} onClick={() => setConfirm(false)}>{t('Abbrechen', 'Cancel')}</button>
        <button type="button" disabled={pending} onClick={() => void run(() => manual.remove(game.gameId))}>{t('Entfernen bestätigen', 'Confirm removal')}</button>
      </div>}
      {failure && <p className="inline-error" role="alert">{failure}</p>}
    </section>
  );
}
