import type { ReactNode } from 'react';
import { useI18n } from '../shared/i18n';
import type { GameDto, UserPreferences } from '../shared/ipc/api';
import { languages, useTranslation } from '../shared/locale';
import type { useSettings } from '../shared/settings';

export type SettingsCategory = 'general' | 'appearance' | 'library' | 'online' | 'sources' | 'artwork' | 'controls';

/** Categories whose rows are user preferences (one save path, one disabled state). */
const PREFERENCE_CATEGORIES: SettingsCategory[] = ['general', 'appearance', 'library', 'online'];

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
  const labels: Record<SettingsCategory, string> = {
    general: t('Allgemein', 'General'), appearance: t('Darstellung', 'Appearance'), library: t('Bibliothek', 'Library'),
    online: t('Online & Hinweise', 'Online & notices'), sources: t('Plattformen & Accounts', 'Platforms & accounts'),
    artwork: t('Artwork', 'Artwork'), controls: t('Steuerung', 'Controls'),
  };
  const preferenceProps = { preferences: model.preferences, onChange: model.update };
  return (
    <div className="settings">
      <nav className="settings-categories" aria-label={t('Einstellungskategorien', 'Settings categories')}>
        {(Object.keys(labels) as SettingsCategory[]).map(id => (
          <button key={id} type="button" aria-current={category === id ? 'page' : undefined} onClick={() => onCategory(id)}>{labels[id]}</button>
        ))}
      </nav>
      <section className="settings-content" aria-label={labels[category]}>
        <h2>{labels[category]}</h2>
        {PREFERENCE_CATEGORIES.includes(category) && (
          <>
            {model.error === 'load' && <p role="alert">{t('Die Einstellungen konnten nicht geladen werden.', 'Settings could not be loaded.')} <button type="button" onClick={() => void model.read()}>{t('Erneut versuchen', 'Try again')}</button></p>}
            {model.error === 'save' && <p role="alert">{t('Die Änderung konnte nicht gespeichert werden. Die bisherige Einstellung bleibt aktiv.', 'The change could not be saved. Your previous setting is still active.')}</p>}
            <fieldset className="settings-groups" disabled={!writable || !model.settings || model.saving} aria-label={labels[category]}>
              {category === 'general' ? <General {...preferenceProps} />
                : category === 'appearance' ? <Appearance {...preferenceProps} />
                  : category === 'library' ? <Library {...preferenceProps} />
                    : <Online {...preferenceProps} />}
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
        {category === 'controls' && <Shortcuts />}
      </section>
    </div>
  );
}

type SectionProps = { preferences: UserPreferences; onChange: (changes: Partial<UserPreferences>) => void };

/** One titled card of settings rows (tvOS-style grouped list). */
function Group({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  return (
    <section className="settings-group" aria-label={title}>
      <h3>{title}</h3>
      <div className="settings-card">{children}</div>
      {note && <p className="settings-note">{note}</p>}
    </section>
  );
}

function General({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  return (
    <>
      <Group title={t('Sprache', 'Language')}>
        <Choice label={t('Sprache der Oberfläche', 'Interface language')} value={p.language} options={Object.entries(languages) as [UserPreferences['language'], string][]} onChange={language => onChange({ language })} />
      </Group>
      <Group title={t('Start und Fenster', 'Startup and window')}>
        <Choice label={t('Beim nächsten Start', 'On next launch')} value={p.startupMode} options={[[ 'windowed', t('Normales Fenster', 'Normal window')], ['fullscreen', 'Fullscreen']]} onChange={startupMode => onChange({ startupMode })} />
        <Choice label={t('Erste Seite im Desktop-Modus', 'First page in desktop mode')} value={p.startView} options={[[ 'home', 'Start'], ['library', t('Bibliothek', 'Library')]]} onChange={startView => onChange({ startView })} />
        <Choice label={t('Beim Minimieren im Fullscreen', 'When minimizing from fullscreen')} value={p.minimizeBehavior} options={[[ 'keepMode', t('Im Fullscreen wiederherstellen', 'Restore in fullscreen')], ['windowed', t('Als normales Fenster wiederherstellen', 'Restore as a normal window')]]} onChange={minimizeBehavior => onChange({ minimizeBehavior })} />
      </Group>
    </>
  );
}

function Appearance({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  const accents: [UserPreferences['accent'], string][] = [['blue', t('Blau', 'Blue')], ['amber', t('Bernstein', 'Amber')], ['green', t('Grün', 'Green')], ['pink', 'Pink']];
  return (
    <>
      <Group title={t('Farben', 'Colours')}>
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
      </Group>
      <Group title={t('Größe', 'Size')}>
        <Choice label={t('Schrift und Bedienelemente', 'Text and controls')} value={p.textScale} options={[
          ['normal', t('Normal', 'Normal')], ['large', t('Groß', 'Large')], ['larger', t('Sehr groß (Fernseher)', 'Larger (TV)')],
        ]} onChange={textScale => onChange({ textScale })} />
        <Choice label={t('Covergröße', 'Cover size')} value={p.coverSize} options={[[ 'comfortable', t('Normal', 'Regular')], ['compact', t('Kompakt', 'Compact')]]} onChange={coverSize => onChange({ coverSize })} />
      </Group>
      <Group title={t('Effekte', 'Effects')}>
        <Toggle label={t('Transparenz reduzieren', 'Reduce transparency')} hint={t('Ersetzt Glasflächen durch feste Flächen; spart Leistung auf schwachen Grafikkarten.', 'Replaces glass surfaces with solid ones; saves performance on weak graphics.')}
          value={p.reduceTransparency} onChange={reduceTransparency => onChange({ reduceTransparency })} />
        <Toggle label={t('Bewegung reduzieren', 'Reduce motion')} hint={t('Keine Animationen und Übergänge, auch wenn Windows sie erlaubt.', 'No animations or transitions, even when Windows allows them.')}
          value={p.reduceMotion} onChange={reduceMotion => onChange({ reduceMotion })} />
      </Group>
    </>
  );
}

const platforms: GameDto['platform'][] = ['steam', 'epic', 'gog', 'ubisoft', 'ea', 'battlenet', 'local'];

function Library({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  return (
    <>
      <Group title={t('Ansicht', 'View')}>
        <Choice label={t('Standardansicht', 'Default view')} value={p.libraryView} options={[[ 'grid', t('Raster', 'Grid')], ['list', t('Liste', 'List')]]} onChange={libraryView => onChange({ libraryView })} />
        <Choice label={t('Bevorzugte Sortierung', 'Default sort order')} value={p.librarySort} options={[[ 'name', t('Name', 'Name')], ['lastPlayed', t('Zuletzt gespielt', 'Last played')]]} onChange={librarySort => onChange({ librarySort })} />
      </Group>
      <Group title={t('Filter beim Öffnen', 'Filters when opening')} note={t('Die Bibliothek startet mit diesen Filtern; ändern kannst du sie dort jederzeit.', 'The library opens with these filters; you can change them there at any time.')}>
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
      </Group>
      <Group title="Start">
        <Toggle label={t('„Weiterspielen“ anzeigen', 'Show Continue playing')} value={p.continuePlaying} onChange={continuePlaying => onChange({ continuePlaying })} />
        <label className="settings-row"><span>{t('Maximale Spielezahl in „Weiterspielen“', 'Maximum games in Continue playing')}</span>
          <select disabled={!p.continuePlaying} value={p.continuePlayingLimit} onChange={event => onChange({ continuePlayingLimit: Number(event.target.value) })}>
            {Array.from({ length: 12 }, (_, index) => <option key={index + 1}>{index + 1}</option>)}
          </select>
        </label>
      </Group>
      <Group title={t('Ausgeblendetes', 'Hidden entries')}>
        <Toggle label={t('Ausgeblendete Spiele anzeigen', 'Show hidden games')} value={p.showHidden} onChange={showHidden => onChange({ showHidden })} />
        <Toggle label={t('Technische Komponenten im Desktop anzeigen', 'Show technical components in desktop mode')} value={p.showTechnicalComponents} onChange={showTechnicalComponents => onChange({ showTechnicalComponents })} />
      </Group>
    </>
  );
}

function Online({ preferences: p, onChange }: SectionProps) {
  const t = useTranslation();
  return (
    <>
      <Group title={t('Marktdaten', 'Market data')} note={t('Ohne Konto und ohne Schlüssel. Abgefragt wird nur, wenn du eine Spielseite öffnest.', 'No account and no key. Only requested when you open a game page.')}>
        <Toggle label={t('Marktdaten laden (Spielerzahl, beste Preise)', 'Load market data (player count, best prices)')}
          hint={t('Fragt Steam und CheapShark ohne Konto ab; dabei erfahren beide, welches Spiel du ansiehst.', 'Asks Steam and CheapShark without an account; both learn which game you are viewing.')}
          value={p.marketData} onChange={marketData => onChange({ marketData })} />
      </Group>
      <Group title={t('Freunde', 'Friends')}>
        <Toggle label={t('Hinweis, wenn Freunde online kommen oder ein Spiel starten', 'Notice when friends come online or start a game')}
          hint={t('Höchstens drei Hinweise auf einmal.', 'At most three notices at a time.')}
          value={p.friendAlerts} onChange={friendAlerts => onChange({ friendAlerts })} />
      </Group>
      <Group title="Store">
        <Toggle label={t('Store in der Navigation anzeigen', 'Show Store in the navigation')}
          hint={t('Steam-Angebote, Neuheiten und Bestseller als eigene Seite.', 'Steam deals, new releases and top sellers as a page of its own.')}
          value={p.showStore} onChange={showStore => onChange({ showStore })} />
      </Group>
    </>
  );
}

/** Keyboard and controller reference; `?` opens it from anywhere. */
export function Shortcuts() {
  const t = useTranslation();
  const keyboard: [string, string][] = [
    ['Strg K', t('Schnellsuche: Spiele und Befehle', 'Quick search: games and commands')],
    ['?', t('Diese Übersicht', 'This overview')],
    ['Strg ↵', t('Fokussiertes Spiel direkt starten', 'Start the focused game right away')],
    ['← ↑ → ↓', t('Im Raster und in Regalen bewegen', 'Move in the grid and shelves')],
    ['Esc', t('Detail schließen, zurück, Vollbild verlassen', 'Close details, go back, leave fullscreen')],
  ];
  const pad: [string, string][] = [
    ['A', t('Auswählen', 'Select')], ['B', t('Zurück zur Startseite', 'Back to Home')],
    ['LB RB', t('Vorheriger und nächster Bereich', 'Previous and next section')], ['☰', t('Zum Desktop-Modus', 'To desktop mode')],
    [t('Steuerkreuz, Stick', 'D-pad, stick'), t('Bewegen', 'Move')],
  ];
  return (
    <div className="settings-groups">
      <Group title={t('Tastatur', 'Keyboard')}><ShortcutRows rows={keyboard} /></Group>
      <Group title="Controller" note={t('Im Vollbild; Xbox-Belegung, andere Controller entsprechend.', 'In fullscreen; Xbox layout, other controllers accordingly.')}><ShortcutRows rows={pad} /></Group>
    </div>
  );
}

function ShortcutRows({ rows }: { rows: [string, string][] }) {
  return <dl className="shortcut-list">{rows.map(([key, label]) => <div key={key} className="settings-row"><dt>{label}</dt><dd><kbd>{key}</kbd></dd></div>)}</dl>;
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
