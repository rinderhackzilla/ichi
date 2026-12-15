import type { ReactNode } from 'react';
import { useI18n } from '../shared/i18n';
import type { GameDto, UserPreferences } from '../shared/ipc/api';
import { languages, useTranslation } from '../shared/locale';
import type { useSettings } from '../shared/settings';
import { PageLayoutSettings } from './PageLayoutSettings';
import { PlatformLogo } from './PlatformLogo';

export type SettingsCategory = 'general' | 'appearance' | 'library' | 'pages' | 'modules' | 'sources' | 'artwork' | 'controls';

/** Categories whose rows are user preferences (one save path, one disabled state). */
const PREFERENCE_CATEGORIES: SettingsCategory[] = ['general', 'appearance', 'library', 'pages', 'modules'];

export function Settings({ category, onCategory, model, writable, sources, artwork, collections, sounds, onQuit }: {
  category: SettingsCategory;
  onCategory: (category: SettingsCategory) => void;
  model: ReturnType<typeof useSettings>;
  writable: boolean;
  sources: ReactNode;
  artwork: ReactNode;
  /** Collection manager, shown under the module switches. */
  collections?: ReactNode;
  /** Sound pack settings (ADR-0022), shown in place of the module's sound switch. */
  sounds?: ReactNode;
  onQuit: () => void;
}) {
  const t = useTranslation();
  const labels: Record<SettingsCategory, string> = {
    general: t('Allgemein', 'General'), appearance: t('Darstellung', 'Appearance'), library: t('Bibliothek', 'Library'), pages: t('Seiten', 'Pages'),
    modules: t('Module', 'Modules'), sources: t('Plattformen & Accounts', 'Platforms & accounts'),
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
                    : category === 'pages' ? <PageLayoutSettings {...preferenceProps} />
                      : <Modules {...preferenceProps} sounds={sounds} />}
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
        {category === 'modules' && collections}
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
          ['catppuccin', 'Catppuccin Mocha'], ['rosePine', 'Rosé Pine'],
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
      <Group title={t('Stil-Patches', 'Style patches')} note={t('Kleine Anpassungen nach dem Vorbild der CSS-Loader-Patches; Catppuccin und Rosé Pine stehen unter MIT-Lizenz.', 'Small tweaks modelled on CSS Loader patches; Catppuccin and Rosé Pine are MIT licensed.')}>
        <Choice label={t('Ecken', 'Corners')} value={p.corners} options={[['standard', t('Standard', 'Standard')], ['square', t('Eckig', 'Square')], ['round', t('Rund', 'Round')]]} onChange={corners => onChange({ corners })} />
        <Toggle label={t('Leuchtender Fokus', 'Glowing focus')} hint={t('Cover und Store-Kacheln leuchten in der Akzentfarbe, wenn sie den Fokus haben.', 'Covers and store tiles glow in the accent color when focused.')}
          value={p.coverGlow} onChange={coverGlow => onChange({ coverGlow })} />
        <Toggle label={t('Plattform-Logo auf Covern', 'Platform logo on covers')} hint={t('Zeigt oben links auf jedem Cover, von welcher Plattform die Version stammt. In der Zeile unter dem Cover und auf der Spielseite steht die Plattform immer.', 'Shows in the top left of every cover which platform the version comes from. The line below the cover and the game page always name the platform.')}
          value={p.platformBadges} onChange={platformBadges => onChange({ platformBadges })} />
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
            }} /> <PlatformLogo platform={platform} />{sourceName[platform]}</label>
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

/** Built-in modules (ADR-0021). Each card says what it does, what it talks to and which plugin inspired it. */
function Modules({ preferences: p, onChange, sounds }: SectionProps & { sounds?: ReactNode }) {
  const t = useTranslation();
  return (
    <>
      <Group title={t('Marktdaten', 'Market data')} note={t('Ohne Konto und ohne Schlüssel. Abgefragt wird nur, wenn du eine Spielseite öffnest.', 'No account and no key. Only requested when you open a game page.')}>
        <Toggle label={t('Marktdaten laden (Spielerzahl, beste Preise)', 'Load market data (player count, best prices)')}
          hint={t('Fragt Steam und CheapShark ohne Konto ab; dabei erfahren beide, welches Spiel du ansiehst.', 'Asks Steam and CheapShark without an account; both learn which game you are viewing.')}
          value={p.marketData} onChange={marketData => onChange({ marketData })} />
      </Group>
      <Group title="HowLongToBeat" note={t('Idee aus dem Decky-Plugin HLTB for Deck (MIT). HowLongToBeat hat keine offizielle Schnittstelle; ICHI fragt die Seite deshalb nicht selbst ab. Du öffnest sie von der Spielseite aus und trägst die Zeiten ein, sie bleiben lokal.', 'Idea from the HLTB for Deck plugin (MIT). HowLongToBeat has no official interface, so ICHI does not query the site itself. You open it from the game page and enter the times; they stay local.')}>
        <Toggle label={t('Spieldauer auf Spielseiten, in der Statistik und für Vorschläge', 'Game length on game pages, in stats and for suggestions')}
          hint={t('Hauptgeschichte, mit Extras und komplett; Fortschritt aus deiner Spielzeit.', 'Main story, with extras and completionist; progress from your playtime.')}
          value={p.howLongToBeat} onChange={howLongToBeat => onChange({ howLongToBeat })} />
      </Group>
      <Group title={t('Gratis-Spiele', 'Free games')} note={t('Idee aus dem Decky-Plugin Free Loader (BSD-3). Daten von GamerPower.com, höchstens einmal pro Stunde abgefragt.', 'Idea from the Free Loader Decky plugin (BSD-3). Data from GamerPower.com, requested at most once an hour.')}>
        <Toggle label={t('Aktuelle Gratis-Spiele auf der Startseite', 'Current free games on the start page')}
          hint={t('Steam, Epic, GOG und andere Shops; „Ansehen“ öffnet die Aktion im Browser.', 'Steam, Epic, GOG and other stores; “View” opens the offer in your browser.')}
          value={p.freeGames} onChange={freeGames => onChange({ freeGames })} />
      </Group>
      <Group title={t('Sammlungen', 'Collections')} note={t('Idee aus TabMaster und Deck-Shelves. Sammlungen bleiben lokal in ICHI.', 'Idea from TabMaster and Deck-Shelves. Collections stay local in ICHI.')}>
        <Toggle label={t('Sammlungen als Regale auf Start und im Vollbild', 'Collections as shelves on Start and in fullscreen')}
          value={p.collectionShelves} onChange={collectionShelves => onChange({ collectionShelves })} />
      </Group>
      <Group title={t('Spielvorschläge', 'Game suggestions')} note={t('Idee aus dem Decky-Plugin SuggestMe (BSD-3). Gilt für „Überrasch mich“. Backlog: nie oder kaum gespielt. Vergessen: 30 Tage und länger nicht gespielt. Kurz: Hauptgeschichte laut HowLongToBeat bis 10 Stunden und noch nicht durch. Gemischt: länger nicht gespielte Spiele kommen öfter.', 'Idea from the SuggestMe Decky plugin (BSD-3). Applies to “Surprise me”. Backlog: never or barely played. Forgotten: not played for 30 days or more. Short: main story up to 10 hours by HowLongToBeat and not finished yet. Mixed: games not played for a while come up more often.')}>
        <Choice label={t('Vorschlagsart', 'Suggestion mode')} value={p.suggestMode} options={[
          ['mixed', t('Gemischt', 'Mixed')],
          ['backlog', 'Backlog'],
          ['forgotten', t('Vergessen', 'Forgotten')],
          ['random', t('Reiner Zufall', 'Pure chance')],
          ...(p.howLongToBeat || p.suggestMode === 'short' ? [['short', t('Kurz', 'Short')] as ['short', string]] : []),
        ]} onChange={suggestMode => onChange({ suggestMode })} />
      </Group>
      {sounds ?? (
        <Group title={t('Klänge im Vollbild', 'Sounds in fullscreen')}>
          <Toggle label={t('Klänge beim Bewegen, Auswählen, Zurück und Starten', 'Sounds when moving, selecting, going back and launching')}
            value={p.uiSounds} onChange={uiSounds => onChange({ uiSounds })} />
        </Group>
      )}
      <Group title={t('Freunde', 'Friends')}>
        <Toggle label={t('Hinweis, wenn Freunde online kommen oder ein Spiel starten', 'Notice when friends come online or start a game')}
          hint={t('Höchstens drei Hinweise auf einmal.', 'At most three notices at a time.')}
          value={p.friendAlerts} onChange={friendAlerts => onChange({ friendAlerts })} />
      </Group>
      <Group title="Store">
        <Toggle label={t('Store in der Navigation und auf Start anzeigen', 'Show Store in the navigation and on Start')}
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
