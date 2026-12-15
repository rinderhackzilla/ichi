// Settings → Module → Klänge im Vollbild (ADR-0022): built-in and folder sound packs, volume, menu music.
// Folder packs follow the Audio Loader layout (pack.json with Steam Deck file names or `mappings`) or ICHI's
// own `sounds` layout; see docs/adr/0022-hltb-soundpakete-modulare-seiten.md.
import { useCallback, useEffect, useState } from 'react';
import type { Api, SoundPacks, UserPreferences } from '../shared/ipc/api';
import { useTranslation } from '../shared/locale';
import { isBuiltinPack, playWith, UI_SOUNDS, type UiSound } from '../shared/sounds';

/** The packs in the sound folder; `active` = load now (fullscreen sounds on, or the settings open). */
export function useSoundPacks(api: Api, active: boolean) {
  const [packs, setPacks] = useState<SoundPacks | null>(null);
  const [failed, setFailed] = useState(false);
  const load = useCallback(async () => {
    try {
      setPacks(await api.modules.soundPacks());
      setFailed(false);
    } catch (error) {
      console.error(error);
      setFailed(true);
    }
  }, [api]);
  useEffect(() => {
    if (active) void load();
  }, [active, load]);
  return { packs, failed, reload: load };
}

export function SoundSettings({ api, preferences: p, onChange }: { api: Api; preferences: UserPreferences; onChange: (changes: Partial<UserPreferences>) => void }) {
  const t = useTranslation();
  const { packs, failed, reload } = useSoundPacks(api, true);
  const folderPacks = packs?.packs ?? [];
  const current = folderPacks.find(pack => pack.id === p.soundPack);
  const missing = !isBuiltinPack(p.soundPack) && packs !== null && !current;
  const moments: Record<UiSound, string> = {
    move: t('Bewegen', 'Move'), select: t('Auswählen', 'Select'), back: t('Zurück', 'Back'),
    open: t('Spiel öffnen', 'Open game'), launch: t('Spiel starten', 'Launch game'), toast: t('Hinweis', 'Notice'),
  };
  const preview = (moment: UiSound) => playWith(p.soundPack, moment, p.uiVolume, current?.events ?? []);
  const hasMusic = !!current?.events.includes('music');

  return (
    <section className="settings-group sound-settings" aria-label={t('Klänge im Vollbild', 'Sounds in fullscreen')}>
      <h3>{t('Klänge im Vollbild', 'Sounds in fullscreen')}</h3>
      <div className="settings-card">
        <label className="settings-row"><span>{t('Klänge beim Bewegen, Auswählen, Zurück und Starten', 'Sounds when moving, selecting, going back and launching')}</span>
          <input type="checkbox" role="switch" checked={p.uiSounds} onChange={event => onChange({ uiSounds: event.target.checked })} /></label>
        <label className="settings-row"><span>{t('Soundpaket', 'Sound pack')}</span>
          <select value={p.soundPack} onChange={event => onChange({ soundPack: event.target.value })}>
            <option value="builtin:ichi">{t('ICHI (eingebaut)', 'ICHI (built in)')}</option>
            <option value="builtin:retro">{t('Retro (eingebaut)', 'Retro (built in)')}</option>
            {folderPacks.map(pack => <option key={pack.id} value={pack.id}>{pack.author ? `${pack.name} · ${pack.author}` : pack.name}</option>)}
            {missing && <option value={p.soundPack}>{t(`${p.soundPack} (nicht gefunden)`, `${p.soundPack} (not found)`)}</option>}
          </select>
        </label>
        <label className="settings-row"><span>{t('Lautstärke der Klänge', 'Sound volume')}<small className="settings-hint">{p.uiVolume} %</small></span>
          <input type="range" min={0} max={100} step={5} value={p.uiVolume} onChange={event => onChange({ uiVolume: Number(event.target.value) })} /></label>
        <div className="settings-row sound-preview">
          <span>{t('Probehören', 'Preview')}</span>
          <span className="sound-preview-buttons">
            {UI_SOUNDS.map(moment => <button key={moment} type="button" onClick={() => preview(moment)}>{moments[moment]}</button>)}
          </span>
        </div>
        <label className="settings-row"><span>{t('Menümusik im Vollbild', 'Menu music in fullscreen')}
          <small className="settings-hint">{hasMusic ? t('Läuft in Schleife und pausiert, solange ein Spiel läuft oder ICHI nicht sichtbar ist.', 'Loops and pauses while a game runs or ICHI is not visible.')
            : t('Nur mit einem Soundpaket, das Musik mitbringt.', 'Only with a sound pack that brings music.')}</small></span>
          <input type="checkbox" role="switch" checked={p.menuMusic} onChange={event => onChange({ menuMusic: event.target.checked })} /></label>
        <label className="settings-row"><span>{t('Lautstärke der Musik', 'Music volume')}<small className="settings-hint">{p.musicVolume} %</small></span>
          <input type="range" min={0} max={100} step={5} value={p.musicVolume} disabled={!p.menuMusic} onChange={event => onChange({ musicVolume: Number(event.target.value) })} /></label>
        <div className="settings-row">
          <span>{t('Soundordner', 'Sound folder')}<small className="settings-hint">{packs?.folder ?? '…'}</small></span>
          <span className="sound-folder-buttons">
            <button type="button" onClick={() => void api.modules.openSoundFolder().catch(error => console.error(error))}>{t('Ordner öffnen', 'Open folder')}</button>
            <button type="button" onClick={() => void reload()}>{t('Neu einlesen', 'Rescan')}</button>
          </span>
        </div>
      </div>
      {failed && <p role="alert" className="settings-note">{t('Der Soundordner konnte nicht gelesen werden.', 'The sound folder could not be read.')}</p>}
      {current && (
        <p className="settings-note">
          {current.description ? `${current.description} · ` : ''}
          {t(`Enthält: ${current.events.map(event => event === 'music' ? 'Musik' : moments[event as UiSound] ?? event).join(', ')}. Fehlende Klänge kommen aus dem ICHI-Paket.`,
            `Contains: ${current.events.map(event => event === 'music' ? 'music' : moments[event as UiSound] ?? event).join(', ')}. Missing sounds come from the ICHI pack.`)}
        </p>
      )}
      <p className="settings-note">{t('Idee aus dem Decky-Plugin Audio Loader (MIT). Lege einen Ordner mit pack.json und Klangdateien (wav, ogg, mp3, flac) in den Soundordner. Audio-Loader-Pakete für das Steam Deck werden erkannt. ICHI lädt keine Pakete aus dem Netz.',
        'Idea from the Audio Loader Decky plugin (MIT). Put a folder with pack.json and sound files (wav, ogg, mp3, flac) into the sound folder. Audio Loader packs for the Steam Deck are recognised. ICHI downloads no packs.')}</p>
    </section>
  );
}
