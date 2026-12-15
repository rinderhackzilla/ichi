import { useEffect, useRef, useState } from 'react';
import type { Api, GameDto } from '../shared/ipc/api';
import { artworkPreviewUrl, artworkUrl } from '../shared/ipc/artwork';
import { useTranslation } from '../shared/locale';

type Sgdb = Api['sgdb'];
type Artwork = Awaited<ReturnType<Sgdb['artwork']>>;
type Candidates = Awaited<ReturnType<Sgdb['find']>>;
type Page = Awaited<ReturnType<Sgdb['assets']>>;
const states: Record<string, [string, string]> = {
  disabled: ['Deaktiviert', 'Disabled'],
  no_key: ['API-Key fehlt', 'API key missing'],
  unchecked: ['API-Key gespeichert', 'API key saved'],
  ok: ['Verbunden', 'Connected'],
  invalid_key: ['SteamGridDB hat den API-Key abgelehnt.', 'SteamGridDB rejected the API key.'],
  offline: ['SteamGridDB ist gerade nicht erreichbar.', 'SteamGridDB is currently unavailable.'],
  rate_limited: ['SteamGridDB begrenzt die Anfragen.', 'SteamGridDB is limiting requests.'],
  invalid_response: ['SteamGridDB hat eine unerwartete Antwort geliefert.', 'SteamGridDB returned an unexpected response.'],
  invalid_image: ['Dieses Bild konnte nicht verarbeitet werden.', 'Could not process this image.'],
  storage: ['Die Artwork-Daten konnten nicht gespeichert oder gelesen werden.', 'Could not save or load artwork.'],
  invalid_selection: ['Diese Auswahl ist abgelaufen. Lade die Treffer erneut.', 'This selection expired. Load the results again.'],
  selection_changed: ['Die gespeicherte Auswahl hat sich geändert. Lade sie erneut.', 'The saved selection changed. Load it again.'],
};

function errorText(error: unknown, t: ReturnType<typeof useTranslation>) {
  const state = states[(error as { code?: string } | null)?.code ?? ''];
  return state ? t(...state) : t('Die SteamGridDB-Aktion ist fehlgeschlagen.', 'The SteamGridDB action failed.');
}

export function SteamGridDbSettings({ sgdb, canEdit }: { sgdb: Sgdb; canEdit: boolean }) {
  const t = useTranslation();
  const [status, setStatus] = useState<Awaited<ReturnType<Sgdb['status']>> | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    let active = true;
    void sgdb.status().then(value => { if (active) setStatus(value); }, failure => { if (active) setError(errorText(failure, t)); });
    return () => { active = false; };
  }, [sgdb, t]);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError(null);
    try { await action(); } catch (failure) { setError(errorText(failure, t)); }
    try { setStatus(await sgdb.status()); } catch (failure) { setError(errorText(failure, t)); }
    setBusy(false);
  }

  return (
    <section className="group" aria-label="SteamGridDB">
      <h2>SteamGridDB</h2>
      <p className="sub">{t('Für Suche und Bilder erhält SteamGridDB deine IP-Adresse, den API-Key sowie den Spieltitel oder die Steam-App-ID.', 'For searches and artwork, SteamGridDB receives your IP address, API key and the game title or Steam app ID.')}</p>
      <p className="sub"><a href="https://www.steamgriddb.com/privacy" target="_blank" rel="noreferrer">{t('Datenschutz bei SteamGridDB', 'SteamGridDB privacy policy')}</a></p>
      <p className="sub">{t('Manuell ausgewählte Bilder haben Vorrang. SteamGridDB überschreibt sie nicht automatisch.', 'Manually selected images take priority and are kept when SteamGridDB fetches artwork.')}</p>
      <label className="switch">
        <input type="checkbox" checked={status?.enabled ?? false} disabled={!canEdit || busy || !status} onChange={(event) => {
          const checked = event.target.checked;
          void run(() => sgdb.setEnabled(checked));
        }} />
        {t('SteamGridDB aktivieren', 'Enable SteamGridDB')}
      </label>
      {status && <p className="sub" role="status">{states[status.status] ? t(...states[status.status]) : t('Providerfehler', 'Provider error')}{status.retryAfterSec ? t(` Erneut in etwa ${status.retryAfterSec} s versuchen.`, ` Try again in about ${status.retryAfterSec} s.`) : ''}</p>}
      {status?.enabled && (
        <form onSubmit={event => {
          event.preventDefault();
          const input = field.current;
          if (!input || busy || !canEdit) return;
          const key = input.value.trim();
          input.value = '';
          if (key) void run(() => sgdb.setKey(key));
        }}>
          <label>{t('SteamGridDB-API-Key', 'SteamGridDB API key')} <input ref={field} type="password" autoComplete="off" maxLength={256} required disabled={!canEdit || busy} /></label>
          <button type="submit" disabled={!canEdit || busy}>{t('Key speichern', 'Save key')}</button>
        </form>
      )}
      {status?.keyConfigured && <button type="button" disabled={!canEdit || busy} onClick={() => void run(sgdb.clearKey)}>{t('Key entfernen', 'Remove key')}</button>}
      {error && <p className="inline-error" role="alert">{error}</p>}
    </section>
  );
}

export function SteamGridDbArtwork({ sgdb, game, canEdit }: { sgdb: Sgdb; game: GameDto; canEdit: boolean }) {
  const t = useTranslation();
  const kinds = { cover: 'Cover', hero: t('Hintergrund', 'Background'), logo: 'Logo', icon: 'Icon' };
  const sourceNames: Record<string, string> = {
    user_file: t('Eigene Datei', 'Custom file'), steamgriddb: t('SteamGridDB-Auswahl', 'SteamGridDB selection'),
    steam_librarycache: 'Steam', steamgriddb_auto: 'SteamGridDB',
  };
  const [artwork, setArtwork] = useState<Artwork | null>(null);
  const [provider, setProvider] = useState<Awaited<ReturnType<Sgdb['status']>> | null>(null);
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState(game.displayTitle);
  const [candidates, setCandidates] = useState<Candidates | null>(null);
  const [picked, setPicked] = useState('');
  const [kind, setKind] = useState<keyof typeof kinds>('cover');
  const [page, setPage] = useState<Page | null>(null);
  const [replacement, setReplacement] = useState<Page['assets'][number] | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const gameId = game.gameId;
  const current = artwork?.assets.find(value => value.kind === kind);
  const linked = artwork?.remoteGameId ?? null;

  useEffect(() => {
    let active = true;
    void sgdb.artwork(gameId).then(value => { if (active) setArtwork(value); }, failure => { if (active) setError(errorText(failure, t)); });
    return () => { active = false; };
  }, [sgdb, game, gameId, t]);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError(null);
    setNotice(null);
    try { await action(); } catch (failure) { setError(errorText(failure, t)); }
    setBusy(false);
  }

  async function find(term: string | null) {
    const matches = await sgdb.find(gameId, term);
    setCandidates(matches);
    setPicked(matches.length === 1 ? matches[0].matchRef : '');
  }

  async function loadPage(index: number) {
    setReplacement(null);
    setPage(await sgdb.assets(gameId, kind, index));
  }

  async function select(asset: Page['assets'][number], replaceId: string | null) {
    await sgdb.select(gameId, asset.assetRef, replaceId);
    setArtwork(await sgdb.artwork(gameId));
    setReplacement(null);
    setNotice(t(`${kinds[kind]} gespeichert.`, `${kinds[kind]} saved.`));
  }

  function showEditor() {
    setOpen(true);
    void run(async () => { setProvider(await sgdb.status()); });
  }

  return (
    <section className="details sgdb-artwork" aria-label="Artwork">
      {(artwork?.assets ?? []).filter(asset => asset.artworkId && asset.kind === 'icon').map(asset => (
        <img key={asset.kind} className={`sgdb-${asset.kind}`} src={artworkUrl(asset.artworkId!, 'w300')} alt={kinds[asset.kind as keyof typeof kinds]} />
      ))}
      {canEdit && <button type="button" aria-expanded={open} onClick={() => open ? setOpen(false) : showEditor()}>{t('Artwork ändern', 'Change artwork')}</button>}
      {open && (
        <>
          {error && <p className="inline-error" role="alert">{error}</p>}
          {notice && <p role="status">{notice}</p>}
          {busy && <p role="status">{t('SteamGridDB wird geladen …', 'Loading SteamGridDB …')}</p>}
          {provider && (!provider.enabled || !provider.keyConfigured) && <p className="sub">{t('SteamGridDB und den API-Key richtest du unter Einstellungen › Artwork ein.', 'Set up SteamGridDB and its API key under Settings › Artwork.')}</p>}
          {current?.source === 'steamgriddb' && current.artworkId && (
            <button type="button" disabled={busy} onClick={() => void run(async () => {
              if (!current.artworkId) return;
              await sgdb.removeSelection(gameId, current.artworkId);
              setReplacement(null);
              setArtwork(await sgdb.artwork(gameId));
              setNotice(t(`${kinds[kind]}-Auswahl entfernt.`, `${kinds[kind]} selection removed.`));
            })}>{t('SteamGridDB-Auswahl entfernen', 'Remove SteamGridDB selection')}</button>
          )}
          {provider?.enabled && provider.keyConfigured && (
            <>
              {linked !== null && <p className="sub">{t('SteamGridDB-Zuordnung', 'SteamGridDB match')} · {linked}</p>}
              <button type="button" disabled={busy} onClick={() => void run(() => find(null))}>
                {linked === null ? t('Spiel zuordnen', 'Match game') : t('Zuordnung ändern', 'Change match')}
              </button>
              <form onSubmit={event => { event.preventDefault(); void run(() => find(query)); }}>
                <label>{t('Spieltitel', 'Game title')} <input value={query} onChange={event => setQuery(event.target.value)} maxLength={120} required /></label>
                <button type="submit" disabled={busy}>{t('Suchen', 'Search')}</button>
              </form>
              {candidates?.length === 0 && <p className="sub">{t('Keine Treffer.', 'No matches.')}</p>}
              {candidates && candidates.length > 0 && (
                <fieldset disabled={busy}>
                  <legend>{t('Treffer bestätigen', 'Confirm match')}</legend>
                  {candidates.map(candidate => (
                    <label className="switch" key={candidate.matchRef}>
                      <input type="radio" name="sgdb-match" value={candidate.matchRef} checked={picked === candidate.matchRef} onChange={() => setPicked(candidate.matchRef)} />
                      {candidate.name}{candidate.platformMatch ? t(' · Steam-App-ID', ' · Steam app ID') : candidate.verified ? t(' · Verifiziert', ' · Verified') : ''}
                    </label>
                  ))}
                  <button type="button" disabled={!picked} onClick={() => void run(async () => {
                    await sgdb.link(gameId, picked, linked);
                    setArtwork(await sgdb.artwork(gameId));
                    setCandidates(null);
                    setPage(null);
                    setReplacement(null);
                    if (game.platform === 'local') {
                      try {
                        const count = await sgdb.fillLocal(gameId);
                        setNotice(t(`Zuordnung übernommen. ${count} Bilder ergänzt.`, `Match saved. Added ${count} images.`));
                      } catch (failure) {
                        setError(`${t('Zuordnung übernommen.', 'Match saved.')} ${errorText(failure, t)}`);
                      }
                      setArtwork(await sgdb.artwork(gameId));
                    }
                  })}>{t('Zuordnung übernehmen', 'Save match')}</button>
                </fieldset>
              )}
              {linked !== null && (
                <>
                  <label>{t('Bildtyp', 'Image type')} <select value={kind} disabled={busy} onChange={event => {
                    setKind(event.target.value as keyof typeof kinds);
                    setPage(null);
                    setReplacement(null);
                  }}>{Object.entries(kinds).map(([key, name]) => <option key={key} value={key}>{name}</option>)}</select></label>
                  {current?.source && <p className="sub">{sourceNames[current.source] ?? current.source}{current.author ? ` · ${current.author}` : ''}</p>}
                  <button type="button" disabled={busy} onClick={() => void run(() => loadPage(0))}>{t('Bilder anzeigen', 'Show images')}</button>
                  {page && (
                    <>
                      {page.assets.length === 0 && <p className="sub">{t('Auf dieser Seite sind keine Vorschauen verfügbar.', 'No previews on this page.')}</p>}
                      <div className="sgdb-previews">
                        {page.assets.map((asset, index) => (
                          <button key={asset.assetRef} type="button" disabled={busy} aria-label={t(`${kinds[kind]} ${index + 1} auswählen`, `Select ${kinds[kind]} ${index + 1}`)} onClick={() => {
                            if (current?.manual) setReplacement(asset);
                            else void run(() => select(asset, null));
                          }}>
                            <img src={artworkPreviewUrl(asset.assetRef)} alt="" />
                            {asset.author && <span>{asset.author}</span>}
                          </button>
                        ))}
                      </div>
                      {page.page > 0 && <button type="button" disabled={busy} onClick={() => void run(() => loadPage(page.page - 1))}>{t('Zurück', 'Previous')}</button>}
                      {page.hasMore && <button type="button" disabled={busy} onClick={() => void run(() => loadPage(page.page + 1))}>{t('Weiter', 'Next')}</button>}
                    </>
                  )}
                  {replacement && current?.artworkId && (
                    <div>
                      <p>{t(`Die manuelle Auswahl für ${kinds[kind]} ersetzen?`, `Replace the manually selected ${kinds[kind]}?`)}</p>
                      <button type="button" disabled={busy} onClick={() => setReplacement(null)}>{t('Abbrechen', 'Cancel')}</button>
                      <button type="button" disabled={busy} onClick={() => void run(() => select(replacement, current.artworkId))}>{t('Bild ersetzen', 'Replace image')}</button>
                    </div>
                  )}
                </>
              )}
            </>
          )}
        </>
      )}
    </section>
  );
}
