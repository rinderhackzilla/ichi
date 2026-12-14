import type { ReactNode } from 'react';
import { useI18n } from '../shared/i18n';
import type { GameDto, UserPreferences } from '../shared/ipc/api';
import { languages, useTranslation } from '../shared/locale';
import type { useSettings } from '../shared/settings';

export type SettingsCategory = 'general' | 'appearance' | 'library' | 'sources' | 'artwork';

export function Settings({ category, onCategory, model, writable, sources, artwork, onQuit }: {
  category: SettingsCategory;
  onCategory: (category: SettingsCategory) => void;
  model: ReturnType<typeof useSettings>;
  writable: boolean;
  sources: ReactNode;
  artwork: ReactNode;
  onQuit: () => void;
}) {
  const t = useTranslation();
  const labels = {
    general: t('Allgemein', 'General'), appearance: t('Darstellung', 'Appearance'), library: t('Bibliothek', 'Library'),
    sources: t('Plattformen & Accounts', 'Platforms & accounts'), artwork: t('Artwork', 'Artwork'),
  };
  return (
    <div className="settings">
      <nav className="settings-categories" aria-label={t('Einstellungskategorien', 'Settings categories')}>
        {Object.entries(labels).map(([id, label]) => (
          <button key={id} type="button" aria-current={category === id ? 'page' : undefined} onClick={() => onCategory(id as SettingsCategory)}>{label}</button>
        ))}
      </nav>
      <section className="settings-content" aria-label={labels[category]}>
        <h2>{labels[category]}</h2>
        {(category === 'general' || category === 'appearance' || category === 'library') && (
          <>
            {model.error === 'load' && <p role="alert">{t('Die Einstellungen konnten nicht geladen werden.', 'Settings could not be loaded.')} <button type="button" onClick={() => void model.read()}>{t('Erneut versuchen', 'Try again')}</button></p>}
            {model.error === 'save' && <p role="alert">{t('Die Änderung konnte nicht gespeichert werden. Die bisherige Einstellung bleibt aktiv.', 'The change could not be saved. Your previous setting is still active.')}</p>}
            <fieldset disabled={!writable || !model.settings || model.saving} aria-label={labels[category]}>
              {category === 'general' ? <General preferences={model.preferences} onChange={model.update} />
                : category === 'appearance' ? <Appearance preferences={model.preferences} onChange={model.update} />
                  : <Library preferences={model.preferences} onChange={model.update} />}
            </fieldset>
          </>
        )}
        {category === 'general' && (
          <div className="settings-about">
            <h3>{t('Über ICHI', 'About ICHI')}</h3>
            <p>{t('ICHI bündelt deine PC-Spiele in einer lokalen Bibliothek.', 'ICHI brings your PC games together in a local library.')}</p>
            {model.settings && <p>{t('Version', 'Version')} {model.settings.version}</p>}
            <button type="button" onClick={onQuit}>{t('ICHI beenden', 'Quit ICHI')}</button>
          </div>
        )}
        {category === 'sources' && sources}
        {category === 'artwork' && artwork}
      </section>
    </div>
  );
}

type SectionProps = { preferences: UserPreferences; onChange: (changes: Partial<UserPreferences>) => void };

function General({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  return (
    <>
      <Choice label={t('Sprache', 'Language')} value={p.language} options={Object.entries(languages) as [UserPreferences['language'], string][]} onChange={language => onChange({ language })} />
      <Choice label={t('Beim nächsten Start', 'On next launch')} value={p.startupMode} options={[[ 'windowed', t('Normales Fenster', 'Normal window')], ['fullscreen', 'Fullscreen']]} onChange={startupMode => onChange({ startupMode })} />
      <Choice label={t('Beim Minimieren im Fullscreen', 'When minimizing from fullscreen')} value={p.minimizeBehavior} options={[[ 'keepMode', t('Im Fullscreen wiederherstellen', 'Restore in fullscreen')], ['windowed', t('Als normales Fenster wiederherstellen', 'Restore as a normal window')]]} onChange={minimizeBehavior => onChange({ minimizeBehavior })} />
      <Toggle label={t('Marktdaten laden (Spielerzahl, beste Preise)', 'Load market data (player count, best prices)')}
        hint={t('Fragt Steam und CheapShark ohne Konto ab; dabei erfahren beide, welches Spiel du ansiehst.', 'Asks Steam and CheapShark without an account; both learn which game you are viewing.')}
        value={p.marketData} onChange={marketData => onChange({ marketData })} />
    </>
  );
}

function Appearance({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  const accents: [UserPreferences['accent'], string][] = [['blue', t('Blau', 'Blue')], ['amber', t('Bernstein', 'Amber')], ['green', t('Grün', 'Green')], ['pink', 'Pink']];
  return (
    <>
      <Choice label={t('Farbschema', 'Theme')} value={p.theme} options={[
        ['graphite', t('Graphit', 'Graphite')], ['midnight', t('Mitternacht', 'Midnight')], ['black', t('Schwarz (OLED)', 'Black (OLED)')], ['aurora', 'Aurora'],
      ]} onChange={theme => onChange({ theme })} />
      <fieldset className="settings-row accent-picker">
        <legend>{t('Akzentfarbe', 'Accent color')}</legend>
        {accents.map(([accent, label]) => (
          <label key={accent} className="accent-swatch" data-swatch={accent}>
            <input type="radio" name="accent" value={accent} checked={p.accent === accent} onChange={() => onChange({ accent })} />
            <span>{label}</span>
          </label>
        ))}
      </fieldset>
      <Toggle label={t('Transparenz reduzieren', 'Reduce transparency')} hint={t('Ersetzt Glasflächen durch feste Flächen; spart Leistung auf schwachen Grafikkarten.', 'Replaces glass surfaces with solid ones; saves performance on weak graphics.')}
        value={p.reduceTransparency} onChange={reduceTransparency => onChange({ reduceTransparency })} />
    </>
  );
}

const platforms: GameDto['platform'][] = ['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'];

function Library({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  return (
    <>
      <Choice label={t('Standardansicht', 'Default view')} value={p.libraryView} options={[[ 'grid', t('Raster', 'Grid')], ['list', t('Liste', 'List')]]} onChange={libraryView => onChange({ libraryView })} />
      <Choice label={t('Bevorzugte Sortierung', 'Default sort order')} value={p.librarySort} options={[[ 'name', t('Name', 'Name')], ['lastPlayed', t('Zuletzt gespielt', 'Last played')]]} onChange={librarySort => onChange({ librarySort })} />
      <Choice label={t('Covergröße', 'Cover size')} value={p.coverSize} options={[[ 'comfortable', t('Normal', 'Regular')], ['compact', t('Kompakt', 'Compact')]]} onChange={coverSize => onChange({ coverSize })} />
      <fieldset className="settings-filter-platforms">
        <legend>{t('Standardfilter nach Plattform', 'Default platform filter')}</legend>
        {platforms.map(platform => (
          <label key={platform}><input type="checkbox" checked={p.defaultPlatforms.includes(platform)} onChange={event => {
            const defaultPlatforms = event.target.checked ? [...p.defaultPlatforms, platform] : p.defaultPlatforms.filter(item => item !== platform);
            onChange({ defaultPlatforms });
          }} /> {sourceName[platform]}</label>
        ))}
      </fieldset>
      <Toggle label={t('Nur installierte Spiele', 'Installed games only')} value={p.installedOnly} onChange={installedOnly => onChange({ installedOnly })} />
      <Toggle label={t('Nur Favoriten', 'Favorites only')} value={p.favoritesOnly} onChange={favoritesOnly => onChange({ favoritesOnly })} />
      <Toggle label={t('Ausgeblendete Spiele anzeigen', 'Show hidden games')} value={p.showHidden} onChange={showHidden => onChange({ showHidden })} />
      <Toggle label={t('Technische Komponenten im Desktop anzeigen', 'Show technical components in desktop mode')} value={p.showTechnicalComponents} onChange={showTechnicalComponents => onChange({ showTechnicalComponents })} />
      <Toggle label={t('„Weiterspielen“ anzeigen', 'Show Continue playing')} value={p.continuePlaying} onChange={continuePlaying => onChange({ continuePlaying })} />
      <label className="settings-row"><span>{t('Maximale Spielezahl in „Weiterspielen“', 'Maximum games in Continue playing')}</span>
        <select disabled={!p.continuePlaying} value={p.continuePlayingLimit} onChange={event => onChange({ continuePlayingLimit: Number(event.target.value) })}>
          {Array.from({ length: 12 }, (_, index) => <option key={index + 1}>{index + 1}</option>)}
        </select>
      </label>
    </>
  );
}

function Choice<T extends string>({ label, value, options, onChange }: { label: string; value: T; options: [T, string][]; onChange: (value: T) => void }) {
  return (
    <label className="settings-row"><span>{label}</span>
      <select value={value} onChange={event => onChange(event.target.value as T)}>
        {options.map(([key, title]) => <option key={key} value={key}>{title}</option>)}
      </select>
    </label>
  );
}

function Toggle({ label, hint, value, onChange }: { label: string; hint?: string; value: boolean; onChange: (value: boolean) => void }) {
  return <label className="settings-row"><span>{label}{hint && <small className="settings-hint">{hint}</small>}</span><input type="checkbox" role="switch" checked={value} onChange={event => onChange(event.target.checked)} /></label>;
}
