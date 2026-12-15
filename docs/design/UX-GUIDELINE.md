# ICHI · UX-Guideline

## Management-Zusammenfassung

ICHIs stärkster gemeinsamer Kern steht bereits: eigene Spiele prägen Start und Bibliothek, Artwork macht sie wiedererkennbar, und Desktop und Big Picture greifen auf dieselben Daten und Startaktionen zu. Konzept A („Fenster zur Welt“) gibt dem Desktop eine klare Richtung: horizontale Glasleiste, ruhige Bedienelemente, bündige Inhalte. Die Spielseite und „Weiterspielen“ führen diese Richtung am überzeugendsten fort. Quellen und Einstellungen dürfen dichter sein. Vergleichbare Aktionen brauchen dort dieselben Formen und Rückmeldungen wie im Rest der App.

Zuerst müssen Zurück-Navigation und Fokus verlässlich werden, Lade- und Fehlerzustände eine gemeinsame Bedeutung bekommen und die alten Glas-, Karten- und Pillenstile auf gemeinsame Bausteine zurückgeführt werden. Danach folgen weniger Verwaltungsdichte und eine bessere Abstimmung von Start, Store und sozialen Inhalten.

**Produktrichtung.** ICHI wird keine weitere Launcher-Sammlung mit Plugins, sondern **die persönliche Spielchronik**: ein ruhiger, lokaler Ort, der die eigenen Spiele aller Plattformen zeigt, das tatsächliche Spielen misst und den nächsten Schritt erleichtert. Wettbewerber verkaufen Statistik-Tiefe, Anpassung und den Vollbildmodus als Premium (§ 8). ICHI hat Big Picture, Themes und Statistik bereits eingebaut, lokal und ohne Pflichtkonto, und kann die Statistik zu einem echten Rückblick ausbauen. Die fünf wertvollsten neuen Funktionen stehen in § 9.3. Neue Funktionen kommen erst nach M1–M3 aus § 5.

**Lesehilfe.** Abschnitt 1 dokumentiert den Ist-Zustand. Abschnitte 2 bis 4 setzen die Soll-Regeln. Abschnitt 5 priorisiert die Umsetzung. Abschnitt 6 beschreibt die Produktidentität, Abschnitt 7 den Wettbewerbsvergleich, Abschnitt 8 die Premium-Angebote anderer Anbieter. Abschnitt 9 ist die verbindliche Feature-Matrix mit bewerteten neuen Ideen, Abschnitt 10 nennt die Quellen. Die Soll-Regeln beschreiben die künftige UI und sind keine Aussage darüber, was schon implementiert oder getestet ist.

**Prüfstand.** `Joe/duet-integration` auf `2ad9fc1` vom 15.12.2026, einschließlich `1534389`, Konzept A (`aeff990`) und der späteren Shop-Links. Grundlage sind Quellcode, CSS-Kaskade, Tests und versionierte Design-Dokumente. Kontrast je Theme, Darstellung in WebView2, Bedienung mit echter Controller-Hardware und Laufzeitverhalten wurden hier nicht gemessen.

## 1. Bestandsaufnahme · Ist

### 1.1 Gemeinsames System

- **Shell.** Das native Fenster hat eine Titelleiste und eine Mindestgröße von 960 × 600. Der Desktop zeigt Start, Bibliothek, Store und Freunde in der schwebenden oberen Leiste, rechts Suche sowie Icons für Statistik, Vollbild und Einstellungen. Quellen liegen in den Einstellungen. Bei einem Quellenproblem markiert das Warnzeichen das Einstellungs-Icon und ändert dessen Ziel zu Quellen. Big Picture hat Uhr, obere Navigation, „Zum Desktop“, eine Steuerungsleiste und Artwork als Umgebungshintergrund. Die sichtbare Reihenfolge und der LB/RB-Wechsel weichen ab. Quellen ist sichtbar, fehlt aber in der Schulterreihenfolge. [App](../../frontend/src/desktop/App.tsx) · [Big Picture](../../frontend/src/desktop/BigPicture.tsx) · [Fensterkonfiguration](../../src-tauri/tauri.conf.json)
- **Visuelle Identität.** Graphite und Blau sind Standard. Weitere Themes sind Midnight, Black, Aurora, Catppuccin und Rosé Pine. Weitere Akzente sind Amber, Grün und Pink. Das Signet und das Artwork prägen den Auftritt. Die CSS-Kaskade lädt Tokens, Desktop-Basis, Design-Overrides und Big-Picture-Overrides. Konzept A reduziert Glas in der Shell auf die obere Leiste. Palette, Bühnenaktionen, Badge-Flächen und weitere Elemente nutzen weiterhin Glasfarben, teils auch Unschärfe. Einstellungen behalten pillenförmige Kategorien und rundere Karten, die Bibliothek verwendet bereits ruhige Segmente und Textmenüs. [Tokens](../../frontend/src/shared/tokens.css) · [CSS-Einstieg](../../frontend/src/main.tsx) · [Desktop](../../frontend/src/desktop/desktop.css) · [Design-Overrides](../../frontend/src/desktop/design.css) · [Big-Picture-CSS](../../frontend/src/desktop/bigpicture.css)
- **Typografie und Dichte.** Es gibt Text-, Display-, Heading- und Daten-Fontstacks. Inter ist laut Token-Kommentar nicht gebündelt. Die Auflösung hängt von Systemfonts ab. Abschnittsüberschriften wurden mit `1534389` ruhiger. Lokale Gewichte, Abstände und Radien sind noch uneinheitlich. Großzügige Bühnen eignen sich für Spiele; kompakte Zeilen passen zu Verwaltung. Reibung entsteht, wenn gleichrangige Aktionen dabei unterschiedliche Formen annehmen. [Tokens](../../frontend/src/shared/tokens.css) · [Design-Overrides](../../frontend/src/desktop/design.css)
- **Interaktion.** Spielkarten, Kontextmenü, Toasts, Schnellsuche, native und eigene Dialoge haben eigene Fokuslogiken. Die Schnellsuche fokussiert das Eingabefeld und stellt den früheren Fokus wieder her. Die Spielseite fokussiert „Zurück“ und versucht anschließend, Auslöser bzw. aktiven Bereich wiederzufinden. In Big Picture arbeitet B schrittweise zur Startseite zurück, während Escape an der Wurzel den Modus verlassen kann. Für Palette, Menü, Toast und Dialog bestehen unterschiedliche lokale Ebenenwerte. [App](../../frontend/src/desktop/App.tsx) · [Palette](../../frontend/src/desktop/Palette.tsx) · [Overlays](../../frontend/src/desktop/Overlays.tsx) · [Räumliche Navigation](../../frontend/src/desktop/spatial.ts)
- **Defaults und Sprache.** Marktdaten, Gratis-Spiele, Freunde-Hinweise und UI-Klänge starten aus, Store und Sammlungsregale an. Reduzierte Transparenz, Bewegung und größere Schrift werden über Attribute am Dokument umgesetzt. Das Systemsignal für reduzierte Bewegung und der App-Schalter werden in mehreren CSS-Schichten behandelt. DE und EN sind vorhanden. Katalogtexte und inline übersetzte Texte stehen nebeneinander, ebenso lokalisierte Beschriftungen und feste Texte wie `Strg K` in der Navigation. [Einstellungsdefaults](../../frontend/src/shared/settings.ts) · [Persistenz](../../src-tauri/src/settings.rs) · [Appearance](../../frontend/src/shared/appearance.ts) · [Lokalisierung](../../frontend/src/shared/locale.tsx)

### 1.2 Ansichten und Komponenten

| Bereich | Tatsächlicher Aufbau | UX-Befund |
| --- | --- | --- |
| **Erststart und Quellen** | Onboarding mit erkannten Vorschlägen. Quellen gruppiert nach hinzugefügt, erkannt, weitere Plattformen und manuell. Lokale Erkennung, Pfad, Scan und Konto sind getrennte Teile einer Quellenzeile. Manuelle Spiele haben einen eigenen Datei- und Formulardialog, optional mit SteamGridDB-Zuordnung. | Lokale Erkennung und Konto sind fachlich sauber getrennt. Pfade, Status, Warnungen und mehrere Aktionen konkurrieren pro Karte. Bei mehreren Quellen wirkt die Seite wie eine technische Konsole. [Quellen](../../frontend/src/desktop/Sources.tsx) · [Konten](../../frontend/src/desktop/PlatformAccount.tsx) · [Manuelle Spiele](../../frontend/src/desktop/ManualGame.tsx) |
| **Start** | Bühne mit bis zu drei zuletzt gespielten Titeln oder Spielen mit Hero-Artwork. Standardmäßig danach „Weiterspielen“, Bibliothekszugang, Sammlungen, Gratis-Spiele, Angebote, Store. Sichtbarkeit hängt von Daten, Einstellungen und Seitenlayout ab. | Die Bühne gibt der App Identität, der Bibliothekszugang ist klar. Angebote können mit eigenen Bildformaten und Aktionen die persönliche Bibliothek übertönen. Der CTA „Ganze Bibliothek · … Spiele“ hat eine eigene Zähllogik. [Start](../../frontend/src/desktop/Start.tsx) · [Abschnittslogik](../../frontend/src/shared/layout.ts) |
| **Bibliothek und Weiterspielen** | Cover-Raster und Liste; Bibliothekstitel und Anzahl. Installiert und Favoriten im Segment, Plattformen per Mehrfachauswahl, Sammlung und Sortierung über Textmenüs. „Weiterspielen“ verwendet 16:9-Heros mit Spiellogo, das Raster 2:3-Cover mit Favoritenmarke und Plattform-Badge. Nicht installierte Titel treten gedämpft mit gestrichelter Markierung zurück. | Zwei sinnvolle Kartentypen mit weitgehend gemeinsamer Bedienung. Der Plattformfilter erscheint erst bei mehr als einer verfügbaren Plattform; bei gespeicherten alten Filtern kann diese Schwelle eine aktive Einschränkung schwer erkennbar machen. [Raster und Liste](../../frontend/src/desktop/GameGrid.tsx) · [Filter](../../frontend/src/desktop/LibraryControls.tsx) · [Selektoren](../../frontend/src/shared/library/select.ts) |
| **Spielseite** | Vollbreite Bühne mit Hero, Titel oder Logo, Herkunft, weiteren Versionen, Startaktion, Favorit und Menü für Aus-/Einblenden. Fakten zu Spielzeit, letztem Spiel und Bibliotheksdatum. Danach umstellbare Abschnitte für Sammlungen, Verlauf, Markt, Store-Infos und Werkzeuge einschließlich Artwork und manuellem Eintrag. | Bühne und Fakten bilden eine klare Hierarchie. Markt und Verwaltung können mit dem Start konkurrieren, wenn alle Bereiche sichtbar sind. [Spielseite](../../frontend/src/desktop/GameDetails.tsx) · [Abschnitte](../../frontend/src/desktop/App.tsx) · [Artwork](../../frontend/src/desktop/CoverArt.tsx) |
| **Store und Markt** | Steam Store für Angebote, Neuheiten und Bestseller. Eigene Produktseite mit Medien, Beschreibung, Preisen und externer Öffnung. Spielseite kann Steam-Infos, Spielerzahl, Steam-Preis, beste Angebote, historisches Tief und verlinkte Shops anzeigen. Shop-Links laufen über CheapShark. Gratis-Spiele sind ein eigenes Modul. | Kapseln, Preis-Kacheln und Tabellen passen zu unterschiedlichen Aufgaben. Die Herkunft und das Ziel der Aktion wirken weniger einheitlich. Fehler beim Öffnen externer Ziele landen teils nur in der Konsole; die Store-Ladehilfe führt fehlende Antwort und Request-Fehler als `null`. [Store](../../frontend/src/desktop/Store.tsx) · [Marktdaten](../../frontend/src/desktop/Market.tsx) · [Gratis-Spiele](../../frontend/src/desktop/Modules.tsx) |
| **Freunde** | Eigene Ansicht mit Suche, Aktualisieren, Quellstatus, Avatar, Präsenz und Gruppen. Spielverweis bei bekanntem Bibliotheksbezug. Steam liefert derzeit die Freundesliste. Optionale Hinweise sind vorhanden. `FriendsDock` existiert als Komponente, ist in der geprüften Shell aber nicht eingebunden. | Präsenz hat Farbe und Text. „Nicht verbunden“, privat/fehlgeschlagen und „nicht unterstützt“ bedeuten Verschiedenes und sollten getrennte Wege anbieten. [Freunde](../../frontend/src/desktop/Friends.tsx) · [App](../../frontend/src/desktop/App.tsx) · [ADR-0020](../adr/0020-kombinierte-freundesliste.md) |
| **Sammlungen** | Lokale Bestände als Regale auf Start und Big Picture, Filter in der Bibliothek, Mitgliedschaft und Neuanlage auf der Spielseite, Umbenennen und Löschen unter Module. | Mehrere Einstiege teilen denselben Bestand. Es fehlt eine einheitliche Regel für den Weg vom Regal in die gefilterte Bibliothek und zur Verwaltung. [Sammlungen](../../frontend/src/desktop/Modules.tsx) · [Filter](../../frontend/src/desktop/LibraryControls.tsx) |
| **Einstellungen** | Acht Kategorien: Allgemein, Darstellung, Bibliothek, Seiten, Module, Quellen, Artwork, Steuerung. Gruppen in breiten Fenstern teils zweispaltig. Änderungen werden gespeichert und bei Fehlschlag gemeldet. Seiten steuert Sichtbarkeit und Reihenfolge. Soundpakete, Vorhören und Menümusik liegen bei Modulen. | Gruppierung und Fehlerrückmeldung tragen. Plugin-Vorbilder, Abhängigkeiten, lange Hilfetexte und verschiedene Control-Stile geben Verwaltung zu viel visuelles Gewicht. „Seiten“ fehlt im älteren Absatz zu sieben Einstellungsbereichen. [Einstellungen](../../frontend/src/desktop/Settings.tsx) · [Seiten](../../frontend/src/desktop/PageLayoutSettings.tsx) · [Sound](../../frontend/src/desktop/SoundSettings.tsx) |
| **Big Picture** | Eigene Startseite mit Bühne, „Weiterspielen“, Favoriten-, Sammlungs- und „Alle Spiele“-Regalen. Bibliothek, Spielseite, Store, Freunde, Statistik und Einstellungen teilen Inhalte mit Desktop. Fokus, Hintergrund und Eingabehinweise unterscheiden sich. | Die Inhalte sind näher am Desktop als die Bedienung. Der anfängliche Fokus sucht im Regalcontainer. Eine davor gerenderte Bühne liegt außerhalb, und bei ausgeblendeten oder leeren Regalen kann dort ein Ziel fehlen. [Home](../../frontend/src/desktop/Home.tsx) · [Big Picture](../../frontend/src/desktop/BigPicture.tsx) · [App](../../frontend/src/desktop/App.tsx) |
| **Statistik, Spielverlauf und Schnellsuche** | Statistik mit Kennzahlen, Plattformverteilung, Rankings, Ideen für ungespielte Spiele und Aktivität über 28 Tage. Spielverlauf mit ICHI-Sitzungen des letzten Jahres und bis zu sechs jüngsten Sitzungen. Schnellsuche verbindet Spiele und globale Befehle. | Statistik darf dichter sein, braucht aber klare Zeiträume und Bezugsgrößen. Verlauf und Plattform-Spielzeit sind verschiedene Datensichten. Die Suche hat eigenen Overlay-Stil und Tastaturvertrag. [Statistik](../../frontend/src/desktop/Stats.tsx) · [Verlauf](../../frontend/src/desktop/History.tsx) · [Suche](../../frontend/src/desktop/Palette.tsx) |

### 1.3 Widersprüche mit Auswirkung

| Thema | Befund |
| --- | --- |
| **Seitenleiste, Glas, Store** | Die ältere [Creative Foundation](creative-foundation.md) beschreibt eine andere Shell und schließt Store und Freunde aus. [ADR-0017](../adr/0017-design-desktop-und-vollbild.md) öffnet den Umfang, nennt aber Desktop-Seitenleiste und mehr Glas. Konzept A legt horizontale Desktop-Leiste und begrenztes Glas fest. Die CSS-Kaskade enthält Spuren beider Richtungen. |
| **Plattformlogo oder Punkt** | Ältere Unterlagen und Token-Kommentare nennen Punkte bzw. keine Herstellerlogos. [ADR-0022](../adr/0022-spieldauer-sounds-seiten-logos.md) und die Implementierung verwenden Plattformlogos. `1534389` reduziert die doppelte Anzeige auf der Kachel. |
| **Online als Standard** | ADR-0017 nennt Freunde-Hinweise an. [ADR-0020](../adr/0020-kombinierte-freundesliste.md) und Code nennen aus. [ADR-0019](../adr/0019-marktdaten.md) enthält für Marktdaten beide Aussagen. Im geprüften Default sind Marktdaten und Hinweise aus, der Steam Store ist an. |
| **Benennung und Bedienung** | Start, Home, Vollbild und Big Picture bezeichnen abwechselnd Seite und Modus. Escape und B unterscheiden sich an der Wurzel. Die visuelle Tabfolge und LB/RB weichen ab. „Ausblenden“, „Entfernen“, „Trennen“ und „Löschen“ haben verschiedene Folgen, erscheinen aber oft im selben Stil. |
| **Übergreifende Lücke** | Keine durchgängige Regel ordnet Fokus und Ebenen von Shell, Palette, Menü, Modal und Toast. Lade- und Fehlerrückmeldungen sind teils gut sichtbar, teils still. Dieselbe Aktion kann als Pille, Rechteck, Text oder Icon ohne erkennbaren Hierarchiegrund auftreten. |

## 2. Produktprinzipien und visuelle Identität · Soll

1. **Eigene Spiele zuerst.** Start, Bibliothek und Spielseite führen schnell zu einem Spiel oder zur nächsten sinnvollen Handlung. Markt und soziale Informationen ergänzen diesen Weg. Quellen und Konten werden dort gepflegt, wo sie verwaltet werden.
2. **Artwork trägt den Charakter.** Bühne und Covers machen Spiele wiedererkennbar. Ein Bereich hat höchstens eine dominante Bühne. Das Signet, echte Spielbilder und ruhige, gut lesbare Bedienelemente geben ICHI seine Identität.
3. **Ein Spielmodell und ein Aktionsvertrag.** Desktop und Big Picture teilen IDs, Status, Favoriten, Sammlungen, Datenquellen und Startregeln. Größe, Eingabe und Fokus dürfen sich unterscheiden. Verschiedene Plattformversionen bleiben getrennte Einträge.
4. **Datenherkunft und Folgen sind sichtbar.** Preis, Besitz, Quelle, Konto und Spielzeit sind unterschiedliche Fakten. Null, unbekannt, deaktiviert und noch nicht geladen haben jeweils eine eigene Bedeutung. Online-Schalter nennen Anbieter und Folge.
5. **Konzept A ist die Desktop-Referenz.** Für widersprüchliche Gestaltungsdetails gelten diese UI-Regeln. Technische und fachliche Verträge aus den ADRs gelten weiter. Die anderen Design-Dokumente dienen der Vertiefung ihrer jeweiligen Abläufe.

| Baustein | Verbindliche Regel |
| --- | --- |
| **Farbe und Themes** | Farben aus `tokens.css`: Canvas als Grund, Surface für Sektionen, Raised für Bedienelemente, Overlay für Menüs und Dialoge. Theme und Akzent bleiben getrennt. Akzent bedeutet Orientierung oder Auswahl, Statusfarben bedeuten einen Zustand. Warnung und Fehler brauchen zusätzlich Text oder ein beschriftetes Symbol. Prüfziel: 4,5:1 für normalen Text und 3:1 für wesentliche grafische Konturen. Prüfe alle Themes vor hellem und dunklem Artwork. |
| **Glas und Ebenen** | Desktop-Glas gehört in die Hauptleiste. Big Picture darf dekoratives Ambient-Artwork und eine getönte Leiste haben. Formulare, Kartenmetadaten und Dialoge verwenden deckende Theme-Flächen. Scrims sichern Text auf Artwork. Reduzierte Transparenz macht die Lesbarkeit unabhängig vom Bild. Ebenen semantisch ordnen: Umgebung, Inhalt, feste Leisten, Popover, Modal. Toasts verdecken keine aktive Bestätigung und erhalten keinen Fokus. |
| **Typografie** | `--font` für Controls und Text, `--font-display` für Seiten- und Abschnittstitel, `--font-heading` gezielt für Marke und Ersatzbild-Titel, `--font-data` für Tastenkappen und technische Details. Richtwerte am Desktop: Seitentitel 28–36 px, Abschnittstitel 18–22 px, Kartentitel und Text 14–16 px, Nebeninformationen 12–14 px. Bühnen und Big Picture skalieren nach oben. Zahlen in Preisen, Fakten und Tabellen tabellarisch setzen. Lange Namen umbruchfähig und vollständig zugänglich halten. |
| **Abstände und Achsen** | Raster `4 / 8 / 12 / 16 / 24 / 32` px aus den vorhandenen Tokens. 8–12 innerhalb eines Controls, 16 innerhalb einer Karte oder Formulargruppe, 24–32 zwischen Abschnitten. Leiste, Überschrift, Toolbar und Raster folgen derselben Inhaltskante. Verwaltung darf kompakter sein; Big Picture vergrößert Kacheln und Freiraum entlang derselben Stufen. |
| **Radien** | `sm` 6 px für kleine Markierungen/Eingabeelemente, `md` 10 px für normale Controls, `lg` 14 px für Artwork und Karten, `xl` 22 px für größere überlagerte Flächen. Style-Varianten über Corner-Tokens. Pille für die primäre Aktion, Kreis für eigenständige Icon-Aktionen, flache Tabs und rechteckige Sekundäraktionen. Die Glasleiste hat ihre eigene Shell-Form. |
| **Bewegung und Sound** | Kurze Reaktionen am Auslöser. Lift und Glare unterstützen Fokus, ohne Layout oder Scrollposition zu ändern. Bei System- oder App-Wunsch nach weniger Bewegung fallen Lift, Scrollanimation und dekorative Übergänge weg; der statische Fokus bleibt. Töne ergänzen eine sicht- und lesbare Aktion. Menümusik pausiert beim Spielstart und während des Spiels. |

## 3. Gemeinsame Bedienregeln · Soll

### Navigation und Seitenaufbau

- Desktop-Hauptziele sind **Start**, **Bibliothek**, **Store**, **Freunde**. Suche, Statistik, Big Picture und Einstellungen sind Werkzeuge. Ausgeblendete Module verschwinden auch aus alternativen Einstiegen. Quellen bleiben unter Einstellungen. Eine Warnung verlinkt gezielt zur betroffenen Quelle. Der allgemeine Einstieg „Einstellungen“ behält sein Ziel.
- Big Picture bietet dieselben Kernabläufe. Visuelle Reihenfolge, Pfeilnavigation und Schulterwechsel folgen derselben Liste. Quellen gehören als Einstellungsbereich zu dieser Hierarchie. „Zum Desktop“ ist eine ausdrückliche Modusaktion. Back schließt zuerst Menü oder Modal, dann Details und führt danach zur Startseite des Modus. B und Escape haben dieselbe Priorität.
- Eine Seite erhält einen Titel, einen klaren Kontext und höchstens eine hervorgehobene Hauptaktion pro Entscheidung. Auf der Spielseite folgen auf Bühne und Startaktion Fakten, dann Zusatzbereiche. Unter „Seiten“ darf der Nutzer Abschnitte umordnen und ausblenden, während Titel, Kernnavigation und Spielaktionen erreichbar bleiben. Fehlende optionale Abschnitte lassen keine Löcher zurück.
- Beim Öffnen von Details oder eines Overlays Rückkehrpunkt festhalten. Beim Schließen Fokus und möglichst Scrollposition des Auslösers wiederherstellen. Ist er verschwunden, folgt das nächste passende Element oder die Leerzustandsaktion. Beim Moduswechsel sinnvolle Auswahl erhalten. Für Big Picture gilt auch bei umgeordneten oder leeren Regalen: ein sichtbares, erreichbares Startziel.

### Komponenten und Begriffe

| Baustein | Verbindliche Regel |
| --- | --- |
| **Karten und Bilder** | 2:3 für Bibliotheks-Cover, 16:9 für „Weiterspielen“ und Screenshots. Store-Kapseln in ihrer passenden Proportion erhalten. Bühne als eigener breiter Ausschnitt mit Scrim. Keine verzerrten Bilder. Hero → geeigneter Cover-Ausschnitt → neutrale bzw. titelfarbige Fläche. Spiellogo mit stabilem zugänglichem Texttitel; ohne Logo sichtbarer Text. Titel zuerst, dann kompakte Metazeile. |
| **Buttons und Links** | „Spielen“ ist primär. Während einer Session übernimmt „Zum Spiel wechseln“ dieselbe Stelle. Externe Ziele benennen, etwa „Im Steam Store öffnen“ oder „Angebot bei … öffnen“. Sekundäraktionen als ruhige Rechtecke oder Text, Icon-Buttons mit zugänglichem Namen und Tooltip. Destruktive Aktionen eindeutig benennen und nur dort anbieten, wo ihre Folgen verständlich sind. |
| **Badges und Filter** | Plattform einmal gut sichtbar pro Karte und zugänglich benannt. In dichten Zeilen Logo plus Text. Ist das Cover-Badge ausgeschaltet, steht der Name in der Metazeile. Favorit als Stern plus zugänglichem Zustand. Statusbadge, Preisbadge und aktiver Filter brauchen unterscheidbare Rollen. Plattformfilter innerhalb der Gruppe per ODER, mit Installiert, Favoriten und Sammlung per UND. Aktive Filter und Zurücksetzen bleiben bei schrumpfender Treffer- oder Quellenzahl erreichbar. |
| **Menüs, Dialoge und Formulare** | Menüs für nahe Aktionen, Dialoge für Entscheidungen mit Folgen oder eingebettete Eingaben, Palette für Suche/Befehle. Ein Fokusvertrag für alle: sprechender Titel, Startfokus, geschlossene Tabfolge im Modal, Escape, Rückkehr zum Auslöser. Bei destruktiver Bestätigung sichere Aktion zuerst fokussieren. Native Selects und Textfelder behalten ihre üblichen Tasten. Persistente Feldlabels, Hinweise direkt beim Wert, Fehler beim Feld. Laufendes automatisches Speichern sichtbar machen. |
| **Sprache** | **Start** ist die Desktop-Seite, **Big Picture** der Modus, **Startseite** sein lokales Ziel, **Zum Desktop** die Rückkehr. **Bibliothek** ist der Bereich, **Alle Spiele** eine Liste/ein Regal, **Weiterspielen** die zeitbasierte Auswahl. **Plattform** ist die Herkunft, **Quelle** die Konfiguration, **Konto** die Online-Verbindung. **Spielseite** bezeichnet den gemeinsamen Detailort; **Details** kann die Aktion heißen. „Ausblenden“ für reversible Sichtbarkeit, „Quelle entfernen“ für eine Konfigurationsänderung, „Konto trennen“ für die Verbindung, „Sammlung löschen“ für die Gruppe. Texte, Zahlen, Plural, Tastenkürzel, Uhrzeit und Währungen in DE und EN konsistent formatieren. Technische Codes bleiben in Details. |

### Zustandsvertrag

| Zustand | Verbindliche Regel |
| --- | --- |
| **Hover, Fokus, aktiv** | Hover ändert Oberfläche oder Kontur. Kerninformationen und Aktionen bleiben ohne Hover erreichbar. Fokus bekommt einen sichtbaren Ring, Richtwerte 2 px am Desktop und 4 px bei Big-Picture-Karten. Aktiver Tab, Auswahl und Schalterzustand bleiben ohne Hover erkennbar. |
| **Deaktiviert und beschäftigt** | Mehrfachauslösung verhindern. Grund angeben, wenn er sonst unklar bleibt. Eine bewusst fokussierbare, nicht ausführbare Aktion hat `aria-disabled`, Erklärung und blockierte Aktivierung. Laufende Aktion im Kontext benennen, etwa „Startet …“ oder „Wird gespeichert …“. |
| **Laden** | Kurze Vorgänge ohne flackernde Ersatzfläche. Bei längerem Laden Platz in der endgültigen Kartenratio reservieren. Beim Aktualisieren bekannte Inhalte behalten und Fortschritt lokal anzeigen. Relevante Zustandswechsel ankündigen. |
| **Leer** | Frische Bibliothek, Filter ohne Treffer, fehlende Kontoverbindung, unsupported und leere Quelle getrennt erklären. Passende Aktion wie „Filter zurücksetzen“ oder „Konten verbinden“. Leere optionale Regale können entfallen. Eine explizit geöffnete Seite braucht Orientierung und eine erreichbare Folgeaktion. |
| **Fehler und offline** | Feldfehler inline, Ausfall am Bereich, globale Ladeprobleme als Banner. Schreibschutz sichtbar und Änderungen tatsächlich blockiert. Zuletzt bekannte nutzbare Inhalte mit Hinweis stehen lassen. Laufzeitfehler genau einmal zeigen. Ein Startfehler, nach dem die Karte verschwindet, bleibt als Toast sichtbar. Ein fehlgeschlagener externer Link erhält eine sichtbare Rückmeldung. |
| **Spielstatus** | Bereit → „Spielen“, Start läuft → „Startet …“, laufend → „Zum Spiel wechseln“, wiederholbarer Fehler → erklärter Retry. Fehlende Installation, nicht installiert und Quelle nicht verfügbar bleiben unterscheidbar. Steam/Epic starten über den Original-Launcher, manuelle Spiele über ihre gespeicherte EXE. Ein Versionswechsel ist eine ausdrückliche Auswahl. |

## 4. Regeln je Bereich · Soll

| Bereich | Verbindliche Anwendung |
| --- | --- |
| **Start und Erststart** | Quellen im Erststart vorschlagen und bewusst aktivieren lassen. Danach eigenes Spiel oder passende Einrichtungsaktion zuerst. „Bibliothek öffnen“ als eindeutiges Ziel. Angebote und Gratis-Spiele folgen persönlichen Inhalten in der Standardreihenfolge. Individuelles Seitenlayout respektieren. |
| **Bibliothek** | Titel und Anzahl gemeinsam, Toolbar am Raster ausrichten. Raster primär, Liste bewusst dichter, mit denselben Status- und Startregeln. Bei „Zuletzt gespielt“ neueste bekannte Zeit zuerst, unbekannte Zeiten am Ende, Gleichstand nach Titel. Filterergebnis als „n von N“ erklären. |
| **Weiterspielen** | Nur sichtbar installierte Spiele mit bekannter letzter Spielzeit, ohne technische Einträge. Nach letzter Spielzeit absteigend; Anzahl aus Einstellung. Desktop und Big Picture nutzen dieselben Kriterien und 16:9-Artwork. Bei fehlenden Einträgen entfällt das Regal. Unter aktiven Bibliotheksfiltern bleibt die Ergebnisliste im Mittelpunkt. |
| **Spielseite und Artwork** | Bühne mit Name, Version, Status und auffindbarem Start. Vorhandenes Hero, Cover und Logo nach Bildrolle nutzen. Fakten nennen Herkunft der Spielzeit; echte Plattform-Null als Wert, unbekannt als unbekannt. Sammlungen und Verlauf vor Pflegewerkzeugen im Standard. Artwork ändern zeigt wirksame Quelle und Auswirkung einer Ersetzung; Ausblenden bleibt reversibel. |
| **Quellen und manuelle Spiele** | Pro Plattform Name, lokaler Erkennungsstatus, Konto und letzte Aktualisierung in nachvollziehbarer Reihenfolge. Pfade, Sync-Details und seltene Aktionen nachrangig. „Ordner ändern“, „Erneut einlesen“, „Konto trennen“ und „Quelle entfernen“ getrennt halten. Bestätigungen nennen betroffene Daten und was erhalten bleibt. Keine Warnung für unkonfigurierte optionale Plattformen. Manuelles Hinzufügen erklärt Startdatei, Pfad und optionale Artwork-Zuordnung getrennt. |
| **Store und Markt** | Steam als Store-Bestand benennen. Besitz und Store-Verfügbarkeit getrennt darstellen. Preise mit Anbieter, Währung und ggf. Rabatt, historische Werte mit Datum und Quelle. Externe Ziele erkennbar machen. Marktdaten, Gratis-Spiele und Store-Infos folgen ihren jeweiligen Einstellungen; Zustand „aus“ löst für das betreffende Modul keinen Abruf aus. |
| **Freunde** | Status plus Text, lesbare Quellengruppen und eindeutige Verbindungshilfe. Private Daten, leere Liste, getrenntes Konto und fehlende Plattformunterstützung getrennt erklären. Hinweise bleiben opt-in, begrenzt und ohne Fokuswechsel. Spielbezug führt nur zu einem verfügbaren Bibliothekseintrag. |
| **Sammlungen** | Namen und Mitgliedschaft gehören zu einem lokalen Sammlungsmodell. Verwaltung unter Module, Mitgliedschaft auf der Spielseite, Auswahl in der Bibliothek. Ein expliziter Regalzugang übernimmt den zugehörigen Filter. Beim Löschen die Entfernung der Sammlung und den Fortbestand der Spiele erklären. |
| **Einstellungen** | Acht Kategorien beibehalten, bis sich Produktumfang ändert. Kategorie und thematische Gruppen klar trennen. Bezeichnung und aktuelle Auswahl zuerst; Hilfe kurz und am Control. Vorlagen-/Lizenzhinweise gehören in „Über ICHI“ oder den Lizenznachweis. Ein Schalter hat eine erkennbare Wirkung. „Seiten“ erklärt Modulabhängigkeiten und erlaubt Wiederherstellen pro Seite. |
| **Big Picture** | Große Fokusziele, klare Seitentitel und dieselben Kernabläufe. Uhr, Hintergrund und Hinweisleiste bleiben nachrangig zur Aufgabe. Hinweise passen zur aktuellen Ebene und Eingabe. Controller und Tastatur teilen Zurück-, Fokus- und Aktivierungsregeln. |
| **Statistik, Verlauf und Suche** | Zeiträume, Quelle und Bezugsgröße benennen. ICHI-Sitzungen und Plattform-Summen als verschiedene Daten markieren. Diagramme bekommen lesbare Werte auch ohne Farbe. Suche zeigt Spiele und Befehle erkennbar, öffnet Details standardmäßig und startet nur über eine explizite Startgeste. Escape schließt, Fokus kehrt zurück. |

## 5. Maßnahmen

### Muss vereinheitlicht werden

| Priorität | Maßnahme | Erfüllt, wenn |
| --- | --- | --- |
| M1 | Shell, Begriffe und Modusnavigation nach §§ 2–3 ausrichten. | Ziele bleiben stabil. In Big Picture stimmen sichtbare Reihenfolge, Schulterwechsel und Fokusweg überein. Escape und B folgen derselben Rückwärtskette. |
| M2 | Einen Fokus- und Overlay-Vertrag für Palette, Menüs, Dialoge und Details anwenden. | Öffnen, Schließen und Entfernen eines fokussierten Elements hinterlassen ein sichtbares, erreichbares Fokusziel, auch bei leeren oder umgeordneten Regalen. |
| M3 | Status- und Online-Rückmeldungen konsolidieren. | Lade-, Ausfall-, Leer- und Deaktiviertzustand sind unterscheidbar. Fehlgeschlagene Store-/Shop-Aktionen werden gemeldet. Schreibschutz blockiert Änderungen. Schalter, Defaults und Anbietertexte treffen denselben Vertrag. |
| M4 | Basis für Buttons, Filter, Tabs, Farbrollen und Ebenen festlegen und lokale Varianten abbauen. | Gleichrangige Aktionen in Spielseite, Store, Quellen und Einstellungen sehen erkennbar verwandt aus. Fokus und Status bleiben in allen Themes, bei größerer Schrift und reduzierten Effekten lesbar. |
| M5 | Sprache und Datenherkunft zusammenführen. | Jede Seite und Aktion hat einen konsistenten Namen. Preis und Besitz, Quelle und Konto, ICHI-Spielzeit und Plattformwert sind eindeutig. Beide Sprachen verwenden richtige Zahlen, Pluralformen und Tastenbeschriftungen. |

### Sollte verbessert werden

- Quellenzeilen auf Status, Hauptaktion und Konto verdichten. Pfade, Technik und seltene Befehle nachrangig anbieten. Einstellungs-Hilfetexte auf die konkrete Wirkung kürzen.
- Spielbühne und „Weiterspielen“ vor Angeboten stärken. Bibliothekszähler vereinheitlichen. Restriktive gespeicherte Filter und leere Regale auffindbar auflösen.
- Sammlungsregale mit der gefilterten Bibliothek verbinden. Statistik klarer mit Bezugsgröße, Quelle und Datum beschriften.
- Große Schrift, minimale Fenstergröße, mehrere Themes und reduzierte Effekte als feste Prüffälle behandeln. Big Picture zusätzlich mit Tastatur und echter Controller-Hardware prüfen. Offene Laufzeitprüfungen aus ADR-0017 bleiben offene Prüfpunkte.

### Ist bereits stimmig und bleibt bestehen

- Konzept A mit gemeinsamer Kante, horizontaler Desktop-Navigation und ruhiger Toolbar.
- 2:3-Bibliothekscover, 16:9-„Weiterspielen“, getönte Platzhalter und Spiellogos mit Textalternative.
- Gemeinsame Spiel-IDs, Startlogik, Bibliothek, Favoriten und Detailinhalte in Desktop und Big Picture. Andere Plattformversionen bleiben getrennt.
- Kürzere Abschnittsüberschriften und Fakten ohne zusätzliche Rahmen auf der Spielseite.
- Bewusste Steuerung optionaler Anbieter, anpassbare Abschnitte, Quellen-Onboarding und permanente Nur-Lese-Rückmeldung.

## 6. Produktidentität · Soll

ICHI (jap. „eins“) ist **ein Ort für alle eigenen Spiele, mit einem klaren nächsten Schritt**. Die Identität entsteht nicht aus der Zahl der Funktionen, sondern aus fünf Haltungen, die die Wettbewerber so nicht zusammen einnehmen:

1. **Gemessen statt erfasst.** ICHI zeichnet echte Sitzungen auf (ADR-0007) und trennt sie von Plattformwerten. Tracker wie Backloggd leben von Einträgen per Hand, Launcher zeigen nur ihre eigene Spielzeit. ICHI kann aus gemessenen Daten erzählen, was wirklich gespielt wurde.
2. **Lokal und ohne Pflichtkonto.** Erkennung, Bibliothek, Statistik und Big Picture funktionieren ohne Login. Konten sind optionale Verstärker (ADR-0015, ADR-0016). GOG GALAXY verlangt ein GOG-Konto, Tracker leben auf fremden Servern.
3. **Kuratiert statt konfiguriert.** Eingebaute Module statt Plugin-Laufzeit (ADR-0021). Playnite und LaunchBox erreichen ihre Wirkung erst über Themes und Erweiterungen. ICHI soll ohne Einrichtung stimmig aussehen und sich so bedienen (Konzept A).
4. **Desktop und Sofa als ein Produkt.** Big Picture ist eingebaut und teilt Daten und Startregeln mit dem Desktop (§ 2, Prinzip 3). Bei LaunchBox ist der Vollbildmodus Premium, bei Steam und Xbox gehört er zum jeweiligen Ökosystem.
5. **Neutral gegenüber Stores.** Gestartet wird immer über den Original-Launcher (ADR-0013, ADR-0015). Store, Preise und Gratis-Spiele sind abschaltbare Module, nie die Startseite eines Händlers.

**Abgrenzung.** ICHI ist kein Store, kein Emulations-Frontend, kein soziales Netzwerk und kein Plugin-Baukasten. Neue Funktionen müssen mindestens eine der fünf Haltungen stärken und dürfen keine schwächen.

## 7. Wettbewerbsbenchmark

Stand der Recherche: 15.12.2026. Aussagen mit Quelle in § 10. „Nicht geprüft“ heißt, dass nur Sekundärquellen vorlagen.

| Kriterium | GOG GALAXY 2.0 | Playnite | LaunchBox / Big Box | Steam | Xbox-PC-App | Tracker (Backloggd, TrueAchievements, Exophase) |
| --- | --- | --- | --- | --- | --- | --- |
| **Modell** | Kostenlos, GOG-Konto nötig [G1] | Kostenlos, Open Source (MIT), Spenden [P1] [P2] | Freemium, Premium als Einmalkauf [L1] | Kostenlos, Store-Ökosystem | Kostenlos, Microsoft-Ökosystem [X1] | Web-Dienste mit Freemium-Abos [B1] [T1] [E1] |
| **Bibliothek** | Alle Plattformen in einer Sammlung, auch Konsolen; Spiele von Hand [G1] | Viele Stores plus Emulation, Plugins für Bibliotheken [P2] | Fokus Emulation und Arcade, automatischer Import [L1] | Nur eigene Steam-Spiele, Nicht-Steam-Spiele als Verknüpfung | Installierte Spiele anderer Stores seit 15.09.2025, Stores einzeln abschaltbar [X1] | Manuell gepflegte Listen bzw. Import aus Konten [B1] [T1] |
| **Navigation und UX** | Einheitliche Oberfläche, Integrationen der Community teils veraltet (Nutzermeinung) [A1] | Stark von Theme abhängig; UI-Urteile gehen auseinander [A1] | Desktop-Verwaltung plus Big Box für TV [L1] | Desktop-Client und Big Picture mit Startseite und globaler Suche [S1] | Vollbild-Erlebnis für Handhelds; Metadaten anderer Stores teils lückenhaft [X1] | Website/App, keine Startfunktion |
| **Personalisierung** | Ansichten mit Filtern, Sortierung, Tags, eigenen Hintergründen und Covers, synchronisiert [G1] | Themes und Erweiterungen; 40 Vollbild-Themes im Add-on-Katalog (nicht geprüft) [P3] | Themes, Farben, Schriften, Badges, eigene Felder nur Premium [L1] | Big Art Mode, eigene Bildschirmschoner (Oktober 2026) [S2] | Stores ein-/ausblenden [X1] | Profil-Banner und Widgets als Abo-Vorteil [B1] [T1] |
| **Entdeckung** | Neuerscheinungen, beliebt bei Freunden und Community [G1] | Über Erweiterungen | Nicht Schwerpunkt | Store, Empfehlungen, persönlicher Kalender [S2] | Game Pass und Store | Community-Listen, Reviews [B1] |
| **Statistik** | Erfolge, Spielzeit und Besitz plattformübergreifend [G1] | Spielzeit eingebaut; Erfolge und Spieldauer über Erweiterungen [P2] [P4] | Erfolge und Statistik in der freien Version [L1] | Steam Replay: Jahresrückblick mit Monaten, Serien, Genres, Geräten [S3] | Zuletzt gespielt | Kern des Angebots; tiefere Statistik und Jahresrückblick im Abo [B1] |
| **Sozial** | Gemeinsame Freundesliste, Aktivitätsfeed, Bestenlisten [G1] | Über Erweiterungen | Nicht Schwerpunkt | Freunde, Chat, Families mit geteilter Bibliothek [S4] | Xbox-Netzwerk | Profile, Reviews, Foren [B1] [T1] |
| **Big Picture** | Kein eigener Vollbildmodus belegt | Vollbildmodus mit eigenen Themes [P2] | Big Box, frei nur 30 Minuten ohne Spielstart [L1] | Big Picture, Controller-Konfigurator, Aufnahme mit Zeitleiste [S1] [S5] | Vollbild-Xbox-Erlebnis [X1] | Keins |

**Befunde für ICHI.**
- **Ganzheit ist kein Alleinstellungsmerkmal mehr.** Seit 2025 bündelt auch die Xbox-App installierte Spiele anderer Stores [X1]. ICHI gewinnt nicht mehr über das Bündeln allein, sondern über Qualität, Messung und Ruhe (§ 6).
- **Wer erweitert, verliert Konsistenz.** Playnite-Themes setzen teils mehrere Erweiterungen voraus [P3]. Das bestätigt ADR-0021 und Prinzip 5 aus § 2.
- **Rückblick und Statistik binden.** Steam Replay und die Abo-Vorteile von Backloggd zeigen, dass persönliche Auswertungen Nutzer emotional binden [S3] [B1].
- **Besitz ohne Installation ist eine Sackgasse.** Wettbewerber bieten Installieren oder mindestens einen Weg zum Launcher. ICHI zeigt nicht installierte Spiele, bietet aber keinen nächsten Schritt an (§ 1.2, Bibliothek). In einer realen Testbibliothek waren das 1 967 von 2 039 Einträgen.

## 8. Premium-Funktionen anderer Anbieter

ICHI ist ein privater PoC ohne Auslieferung (ADR-0013). Diese Analyse zeigt, wofür Menschen zahlen. Das ist ein Signal für Mehrwert, kein Geschäftsmodell für ICHI.

| Anbieter | Preis | Was bezahlt wird | Beleg |
| --- | --- | --- | --- |
| **LaunchBox Premium** | Regular 30 $ (ein Jahr Updates), Lifetime 75 $; Verlängerung 15 $, Upgrade 45 $ | Volles Big Box, Videowiedergabe, eigene Felder, Themes, Farben, Schriften, Plattform-Icons, Badges, Controller-Automatik, Pause-, Start- und Endbildschirme, Marquee-Zweitbildschirm, 3D-Modelle. Frei bleiben Import, Playlists, Emulatoren, Erfolge, Statistik, Controller | Verifiziert: Premium-Seite gelesen [L1]; Preise laut Lizenz-FAQ und Preisseite (Suchauszug) [L2] |
| **Backloggd Backer** | 3 $/Monat (Supporter 1 $) | Persönliche Allzeit-Statistik, jährlicher Statistik-Rückblick, werbefrei, anpassbare Startseiten-Widgets, 60 statt 14 Tage Aktivität, Beta-Zugang. Logging, Listen und Reviews bleiben unbegrenzt frei | Verifiziert: Backers-Seite gelesen [B1] |
| **TrueAchievements / TrueSteamAchievements Pro** | 3,99 $/Monat oder 39,99 $/Jahr | Werbefrei, Sync alle 30 Minuten und unbegrenzt auf Abruf, Profilgestaltung, größere Listen, **Export der Sammlung und aller Erfolge**, Community-Kanäle | Offizielle Go-Pro-Seite nur als Suchauszug, nicht direkt geöffnet [T1] |
| **Exophase Premium** | 12 $/Jahr, später auch Lifetime | Schnellere automatische Scans, unbegrenzte manuelle Scans, eigene Hintergründe, werbefrei | Forum-Ankündigung, rund drei Jahre alt; aktueller Stand nicht geprüft [E1] |
| **GOG Patrons** | 5 $/Monat | Kein Spiele-Abo: Discord, Namensnennung bei Restaurierungen, Profil-Badge, Mitsprache bei Projekten. GOG GALAXY selbst bleibt kostenlos | Ankündigung GOG, Sekundärberichte [G2] |
| **Playnite** | Freiwillig (Patreon, Ko-fi) | Keine gesperrten Funktionen; ab 5 $ Feature-Releases zwei Wochen früher und Abstimmung über Prioritäten | Patreon-Seite des Entwicklers (Suchauszug) [P1] |
| **Steam, Xbox-App, GOG GALAXY** | Kostenlos | Finanziert über Store bzw. Ökosystem. Steam Replay, Big Picture, Aufnahme und Families sind kostenlos | [S1]–[S5] [X1] [G1] |

**Muster (Einschätzung, keine belegte Tatsache).**
1. **Kernfunktionen bleiben frei.** Bezahlt werden Tiefe und Komfort: Statistik-Tiefe, Rückblick, Synchronisierungsfrequenz, Export, Vollbild-Erlebnis.
2. **Gestaltung ist ein Kaufgrund.** Themes, Schriften, Badges, Start- und Pausebildschirme stehen bei LaunchBox hinter der Bezahlschranke. Ein stimmiges Erscheinungsbild ohne Zusatzaufwand hat also einen wahrgenommenen Wert.
3. **Daten gehören dem Nutzer.** Export ist bei TrueAchievements ein Pro-Vorteil. Für lokal arbeitendes ICHI ist er naheliegend und günstig.
4. **Werbefreiheit ist ein Hauptvorteil.** Das ist für ICHI ohnehin gegeben und kein Thema.

## 9. Feature-Matrix · verbindlich

**Einordnung.** *Implementiert* = im geprüften Stand nutzbar. *Beschlossen/geplant* = durch ADR, PO-Entscheidung oder Maßnahme M1–M5 gesetzt. *Neue Idee* = bewertet in § 9.2, keine Freigabe. *Ausgeschlossen* = durch ADR oder PO-Entscheidung, Grundlage genannt. Diese Matrix setzt keine Produktentscheidung: Neue Ideen brauchen eine PO-Freigabe und, wo nötig, ein ADR.

### 9.1 Bestehende und beschlossene Funktionen

| Funktion | Einordnung | Grundlage |
| --- | --- | --- |
| Lokale Erkennung Steam, Epic, GOG, Ubisoft Connect, EA app, Battle.net | Implementiert | ADR-0006, ADR-0016, ADR-0018 |
| Quellenverwaltung mit Onboarding, keine Pflichtplattform | Implementiert | ADR-0016 |
| Manuelle Spiele mit EXE und SteamGridDB-Zuordnung | Implementiert | ADR-0016, ADR-0014 |
| Nicht installierte Spiele in der Bibliothek | Implementiert | PO P1, ADR-0015 |
| Start über Original-Launcher, Session-Tracking, Spielstatus, Schnellstart | Implementiert | ADR-0007, ADR-0013 |
| Spielzeit von Plattform und ICHI getrennt | Implementiert | ADR-0015, P4 |
| Konten Steam, Epic, GOG mit Sync von Bibliothek und Spielzeit | Implementiert | ADR-0015 |
| Artwork-Cache, eigene Bilder, SteamGridDB, Plattform-Artwork | Implementiert | ADR-0010, ADR-0014, P3 |
| Favoriten, Ausblenden, Sammlungen, Filter, Sortierung, Raster/Liste | Implementiert | ADR-0021, Konzept A |
| Start, Weiterspielen, Spielseite, andere Versionen eines Spiels | Implementiert | ADR-0017, Konzept A |
| Statistik mit 28-Tage-Aktivität, Spielverlauf, Spielvorschläge („Überrasch mich“) | Implementiert | ADR-0021 |
| Schnellsuche mit Befehlen | Implementiert | ADR-0017 |
| Big Picture mit Controller, Ambient-Artwork, Hinweisleiste | Implementiert | ADR-0008, ADR-0009, ADR-0017 |
| Themes, Akzente, Stil-Patches, reduzierte Effekte | Implementiert | ADR-0017, ADR-0021 |
| Seitenlayout (Reihenfolge und Sichtbarkeit der Abschnitte) | Implementiert | ADR-0022 |
| Soundpakete und Menümusik im Vollbild | Implementiert | ADR-0022 |
| Steam Store, Marktdaten (Spielerzahl, Preise, Shop-Links), Gratis-Spiele | Implementiert | ADR-0019, ADR-0021 |
| Kombinierte Freundesliste (Steam), optionale Hinweise | Implementiert | ADR-0020 |
| Nur-Lese-Schutz, Backups vor Migrationen | Implementiert | ADR-0005 |
| **Erfolge anzeigen** | Beschlossen/geplant. Steam-Sync und Command `game_achievements` existieren, eine Oberfläche fehlt | ADR-0015 |
| Synchronisierte Metadaten aus Konten | Beschlossen/geplant (`listing_metadata`) | ADR-0015 |
| Vereinheitlichung von Navigation, Fokus, Zuständen, Bausteinen, Sprache | Beschlossen/geplant | § 5, M1–M5 |
| Controller-Prüfung mit echter Hardware | Beschlossen/geplant (S1 offen) | ADR-0017 |
| Discord-Status, Ludusavi-Sicherungen | In ADR-0021 ausdrücklich offen gelassen, keine Entscheidung | ADR-0021 |
| Plugin-Laufzeit, fremder Code | Ausgeschlossen | ADR-0021 |
| HowLongToBeat und Spieldauer | Ausgeschlossen | ADR-0022 |
| Direkter EXE-Start von Plattformspielen, auch DRM-frei | Ausgeschlossen | PO 2026-12-10, ADR-0013 |
| DRM-Umgehung, Schreiben in Launcher-Dateien | Ausgeschlossen | ADR-0013 |
| Fremde Client-Secrets und Tokens anderer Programme (damit Epic-/GOG-Freunde) | Ausgeschlossen | ADR-0013, ADR-0020 |
| Kontoanbindung Ubisoft, EA, Battle.net | Ausgeschlossen (keine offiziellen APIs) | ADR-0018 |
| SteamDB-Scraping, Währungsumrechnung bei CheapShark | Ausgeschlossen | ADR-0019 |
| Plattformübergreifende Zusammenführung zu einem Eintrag | Ausgeschlossen für das MVP | E1 |
| Tray, Autostart, Beenden laufender Spiele | Ausgeschlossen | E4 |
| Deck-spezifische Module (ProtonDB, Screenshot-Manager u. a.), YouTube-Spielmusik | Ausgeschlossen | ADR-0021 |
| Auslieferung an Dritte | Ausgeschlossen ohne neues ADR | ADR-0013 |

### 9.2 Neue Ideen, bewertet

Skala: ●●● hoch, ●● mittel, ● gering. Beim Aufwand bedeutet ● wenig Aufwand.

| # | Idee | Mehrwert | Vision (§ 6) | Aufwand | Abhängigkeiten und Daten | UX-Auswirkung und Regel | Empfehlung |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N1 | **Über den Launcher installieren:** Bei nicht installierten Spielen öffnet „Installieren“ den Original-Launcher an der richtigen Stelle | ●●● (in großen Bibliotheken die Mehrheit der Einträge) | 5 Neutral, 1 Ort | ● | Dokumentierte Launcher-URIs je Plattform; Prüfung im Sinne von ADR-0013 (nur Start-/Install-URI, kein Schreiben) | Spielstatus „nicht installiert“ bekommt eine Hauptaktion; externes Ziel benennen („In Steam installieren“) nach § 3 Buttons und Zustandsvertrag | Zuerst umsetzen |
| N2 | **Spielstatus und „Als Nächstes“:** Ungespielt, Spiele ich, Pausiert, Durchgespielt, Abgebrochen; dazu eine kurze, sortierbare Warteschlange | ●●● | 1 Gemessen (Vorschlag aus Sitzungen), 3 Kuratiert | ●● | Lokale Tabelle, Migration und ADR; Vorbelegung aus ICHI-Sitzungen und Plattformspielzeit | Filter als weiteres Segment bzw. Textmenü (§ 3 Badges und Filter); „Als Nächstes“ als Regal auf Start nach „Weiterspielen“ (§ 4 Start); Status nie als zusätzliche Pille | Umsetzen |
| N3 | **Jahres- und Monatsrückblick:** Chronik aus ICHI-Sitzungen mit Plattformwerten als getrennter Datensicht | ●●● (bei Backloggd Abo-Vorteil, bei Steam nur für Steam) | 1 Gemessen, 2 Lokal | ●● | Vorhandene Sitzungen und Plattformspielzeit; keine neuen Quellen | Ansicht in Statistik; Zeitraum, Quelle und Bezugsgröße benennen (§ 4 Statistik); auch in Big Picture lesbar | Umsetzen |
| N4 | **Intelligente Sammlungen und gespeicherte Ansichten:** Regeln wie „installiert, Steam, ungespielt“ als Regal oder Bibliotheksansicht | ●● | 3 Kuratiert | ●● | Bestehendes Sammlungsmodell (ADR-0021) um Regeln erweitern; ADR-Eintrag | Regal übernimmt den zugehörigen Filter (§ 4 Sammlungen); aktive Regeln sichtbar und zurücksetzbar (§ 3 Filter) | Umsetzen nach N2 |
| N5 | **Export und Sicherung der eigenen Daten:** Sammlungen, Favoriten, Status, Sitzungen als Datei | ●● (bei TrueAchievements Pro-Vorteil) | 2 Lokal | ● | Lesender Export aus der DB; Speicherort per Systemdialog | Unter Einstellungen → Allgemein; Folgen und Inhalt benennen (§ 3 Dialoge) | Umsetzen |
| N6 | **Erfolge-Übersicht** über alle Spiele (Fortschritt, zuletzt freigeschaltet, seltene Erfolge) | ●● | 1 Gemessen | ●● | Setzt die geplante Erfolge-Oberfläche voraus (§ 9.1); zunächst nur Steam | Statistik-Abschnitt und Spielseite; Herkunft je Plattform benennen (§ 2 Prinzip 4) | Nach geplanter Erfolge-UI |
| N7 | **Session-Notiz:** Nach Spielende optional ein Satz zur Sitzung, sichtbar im Verlauf | ● bis ●● | 1 Gemessen | ● | Sitzungen aus ADR-0007; lokale Notizspalte | Nur als ruhiges Angebot ohne Fokuswechsel, wie Toasts (§ 2 Glas und Ebenen) | Später, mit N3 |
| N8 | **Trailer und Screenshots** auf der Spielseite (bei LaunchBox Premium) | ● bis ●● | 2 Artwork trägt | ●● | Steam-Shop-Medien nur über verbundenes Konto (ADR-0015, PO M4) | Höchstens eine Bühne pro Bereich (§ 2 Prinzip 2); Wiedergabe nur auf Wunsch; reduzierte Bewegung beachten | Später |
| N9 | **Bildschirmschoner bzw. Kunstmodus** in Big Picture nach Leerlauf | ● | 4 Sofa | ● | Vorhandenes Artwork | Fällt bei reduzierter Bewegung weg; jede Eingabe kehrt zum Fokus zurück (§ 3 Fokus) | Später |
| N10 | **Freunde-Aktivität und Bestenlisten** wie bei GOG GALAXY | ● | Schwach (Abgrenzung: kein soziales Netzwerk) | ●●● | Nur Steam verfügbar (ADR-0020) | Würde Start mit fremden Inhalten füllen und Prinzip 1 aus § 2 schwächen | Nicht verfolgen |
| N11 | **Emulation und Retro-Systeme** wie bei Playnite und LaunchBox | ● für die Zielgruppe | Schwach (Abgrenzung) | ●●● | Neue Quellenart, Emulatorprofile, ROM-Verwaltung | Neuer Bereich mit eigener Logik | Nicht verfolgen; wäre eine PO-Entscheidung über E3 |
| N12 | **Zweitbildschirm, Start- und Pausebildschirme** (bei LaunchBox Premium) | ● | Schwach | ●● | Fenster- und Moduslogik (ADR-0009) | Zusätzliche Ebene ohne Bezug zum Kernablauf | Nicht verfolgen |

### 9.3 Die fünf Funktionen mit dem größten Mehrwert

1. **N1 Über den Launcher installieren.** Schließt die größte Lücke im Kernablauf mit wenig Aufwand.
2. **N2 Spielstatus und „Als Nächstes“.** Macht aus einer Besitzliste eine persönliche Bibliothek mit Richtung.
3. **N3 Jahres- und Monatsrückblick.** Zeigt am deutlichsten, was nur ICHI kann: gemessene Sitzungen über alle Plattformen.
4. **N4 Intelligente Sammlungen.** Ordnet große Bibliotheken ohne Pflegeaufwand.
5. **N5 Export und Sicherung.** Löst das Versprechen „lokal und deins“ sichtbar ein.

**Reihenfolge.** Erst M1–M3 aus § 5, damit neue Funktionen auf stabiler Navigation, Fokus und Zuständen aufsetzen. Danach N1, dann N2 mit N4, dann N3 und N5. Jede Funktion folgt den Regeln aus §§ 2–4; neue Bausteine entstehen nur, wenn kein bestehender passt.

## 10. Quellen

Abgerufen am 15.12.2026. [A] = Seite selbst gelesen, [S] = nur Suchauszug bzw. Sekundärbericht.

- [G1] GOG GALAXY 2.0, offizielle Seite: https://www.gogalaxy.com/en/ [A]
- [G2] GOG Patrons: https://www.gog.com/forum/general/introducing_gog_patrons_an_optional_way_to_support_game_preservation_c3c55 · https://www.gamingonlinux.com/2025/10/gog-asking-for-more-donations-from-gamers-with-the-new-gog-patrons-program/ [S]
- [P1] Playnite auf Patreon: https://www.patreon.com/cw/playnite [S]
- [P2] Playnite, offizielle Seite: https://playnite.link/ · https://kotaku.com/download/playnite [S]
- [P3] Playnite-Add-ons und Theme-Anforderungen: https://playnite.link/addons.html · https://github.com/Mike-Aniki/Aniki-Remix [S]
- [P4] SuccessStory und HowLongToBeat für Playnite: https://www.joeysretrohandhelds.com/guides/playnite-setup-guide/ [S]
- [L1] LaunchBox Premium: https://www.launchbox-app.com/premium [A]
- [L2] LaunchBox-Lizenz-FAQ und Preise: https://feedback.launchbox-app.com/help/articles/8736968-launchbox-licensing-faq · https://www.launchbox-app.com/premium?t=windows [S]
- [S1] Steam Big Picture: https://www.makeuseof.com/steam-big-picture-features-i-wish-id-known-about-sooner/ [S]
- [S2] Big Art Mode, Bildschirmschoner, persönlicher Kalender: https://mixed-news.com/en/steam-client-october-13-big-art-mode-screensavers-custom-folder/ [S]
- [S3] Steam Replay: https://www.gamespot.com/articles/steam-replay-2025-is-now-live-letting-players-look-back-at-their-gaming-year/1100-6537030/ · https://www.pcgamesn.com/steam/replay-2024-roundup [S]
- [S4] Steam Families: https://store.steampowered.com/news/app/593110/view/4605582245626919823 [S]
- [S5] Steam Game Recording: https://www.gamespot.com/articles/steam-game-recording-is-now-live-for-all-pc-and-steam-deck-users/1100-6527599/ [S]
- [X1] Xbox-PC-App, gebündelte Bibliothek: https://www.trueachievements.com/news/xbox-on-pc-update-september-2025 · https://www.gamespot.com/articles/xbox-app-now-launches-games-from-steam-and-other-game-stores/1100-6534775/ [S]
- [B1] Backloggd Backers: https://backloggd.com/backers/ [A]
- [T1] TrueAchievements Pro: https://www.trueachievements.com/gopro · https://truesteamachievements.com/gopro [S]
- [E1] Exophase Premium: https://forums.exophase.com/threads/introducing-exophase-premium-subscription-12-year.41842/ [S]
- [A1] Nutzermeinungen zu Playnite und GOG GALAXY: https://alternativeto.net/software/playnite [S, Meinungen]

**Detailreferenzen.** [Leerzustände](empty-states.md) · [Startzustände](launch-states.md) · [Artwork-Wechsel](artwork-change.md) · [Eingabe](interaction-press-hold.md) · [Titelleiste](titlebar.md) · [ADR-0021](../adr/0021-module.md)
