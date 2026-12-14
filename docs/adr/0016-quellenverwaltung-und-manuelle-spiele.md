# ADR-0016: Nutzerkontrollierte Quellenverwaltung und manuelle Spiele

- Status: **Accepted** (2026-12-10), nach den PO-Entscheidungen Q0–Q6 vom 2026-12-10. Kein Architekturblocker. O-16-1 ist mit O-SM2 entschieden (Abschnitt „Abgleich mit dem Design“). Noch keine Implementierung und keine Migration; Konflikte mit dem Ist-Stand siehe K1–K14.
- Grundlage: die verbindlichen Anforderungen A1–A8 des PO vom 2026-12-10.
- Bezug: E1, E2 (neu), E3, E5, E7 (neu); ADR-0003, ADR-0004, ADR-0005, ADR-0006, ADR-0007, ADR-0010, ADR-0011, ADR-0013, ADR-0014, ADR-0015
- Ersetzt: die Laufzeitschalter `integration.<p>.local`/`.account` in `setting` (ADR-0015) und `sources_available()` (ADR-0006).

## Kontext
**Anforderungen des PO (2026-12-10):**
- A1: Nutzer wählen frei, welche unterstützten Plattformen sie hinzufügen. Keine ist Pflicht. Nicht konfigurierte Plattformen erzeugen weder Warnungen noch Fehler.
- A2: ICHI erkennt installierte Launcher und schlägt sie vor, aktiviert aber nichts ungefragt. Manuelles Hinzufügen und manuelle Pfadangabe sind immer möglich.
- A3: Jeder Adapter ermittelt installierte Spiele und Installationsorte aus den plattformspezifischen Daten.
- A4: Lokale Erkennung und Kontoanbindung sind unabhängig konfigurierbar. Der Konto-Sync ergänzt nicht installierte Spiele.
- A5: Launcherunabhängige Spiele (insbesondere DRM-freie) lassen sich manuell hinzufügen; Startziel, Parameter und Installationspfad sind verwaltbar.
- A6: SteamGridDB spielt für manuelle Spiele eine zentrale Rolle bei Identifikation und Artwork; mehrdeutige Treffer wählt der Nutzer.
- A7: eine einheitliche Bibliothek; keine Duplikate innerhalb einer Quelle; kein ungefragtes Zusammenführen über Quellen.
- A8: Entfernen oder Deaktivieren einer Plattform löscht weder installierte Dateien noch synchronisierte Daten unbeabsichtigt.

**Ist-Stand (master `65dab87`):** Steam wird beim Start immer gescannt. Der Launcher wird nur über die Registry gefunden. `adapter_status` enthält `not_installed`, und die UI zeigt dafür einen Leerzustand („Steam wurde auf diesem PC nicht gefunden“). Manuelle Spiele, Epic und SteamGridDB sind noch nicht umgesetzt.

## Optionen
1. **Explizite Quellenkonfiguration in einer eigenen Tabelle**; Erkennung nur als Vorschlag.
2. Schalter in `setting` (Stand ADR-0015). Kein Platz für Pfad, Zeitpunkte und den Zustand „nie hinzugefügt“, und „nicht konfiguriert“ lässt sich nicht von „aus“ unterscheiden. **Abgelehnt.**
3. Alles erkannte automatisch aktivieren und nur das Abschalten erlauben. Widerspricht A2. **Abgelehnt.**

## Entscheidung
Option 1.

**PO-Entscheidungen vom 2026-12-10**
- **Q0:** Bestehende Steam-Daten gelten beim Upgrade als hinzugefügte Plattform.
- **Q1:** Ein eindeutiger SteamGridDB-Treffer ist vorausgewählt, muss aber bestätigt werden.
- **Q2:** Nach der bestätigten Zuordnung wird Artwork automatisch geladen; eine manuelle Auswahl hat Vorrang.
- **Q3:** Manuelle Spiele starten ausschließlich über `.exe`-Dateien.
- **Q4:** „Nicht jetzt“ blendet Vorschläge nur vorübergehend aus. Beim Entfernen einer Plattform wird das Löschen der Zugangsdaten ausdrücklich bestätigt, Standard „Ja“. Synchronisierte Bibliotheksdaten bleiben erhalten.
- **Q5:** Erneutes Hinzufügen eines entfernten manuellen Spiels reaktiviert den bestehenden Eintrag samt ICHI-Spielzeit.
- **Q6:** Eine Exe darf nicht zugleich als manuelles und als plattformverwaltetes Spiel geführt werden. Verglichen wird das konkrete Startziel, nicht der gesamte Spielordner der Plattform.

### Plattformquelle (`platform_source`, konzeptionell)
| Feld | Bedeutung |
|---|---|
| `platform` (PK) | `steam`, `epic`, `gog`, `ubisoft`, `battlenet`, `ea` |
| `local_enabled` | lokale Erkennung an/aus |
| `root_override?` | vom Nutzer angegebener Launcher- bzw. Datenpfad; `NULL` = automatisch erkannter Pfad |
| `added_at`, `removed_at?` | hinzugefügt bzw. entfernt (Soft-Delete) |

- Die Kontoanbindung steht weiter in `account_link` (ADR-0015), mit eigenem Schalter `account_enabled`. Lokal und Konto sind unabhängig (A4): Eine Plattform kann nur lokal, nur mit Konto oder mit beidem hinzugefügt sein.
- **Nicht konfiguriert** = keine Zeile bzw. `removed_at` gesetzt. Dann gibt es keinen Scan, keinen Sync, keinen Status in `adapter_status`, keinen Eintrag im Pfad-Index des Trackers und keine Meldung in der UI (A1).
- Manuelle Spiele sind keine Plattform. Die Quelle `local` existiert immer und braucht keine Konfiguration.

### Erkennung und Vorschläge (A2)
- `PlatformAdapter::detect()` wird nur noch für Vorschläge und zur Prüfung genutzt. `detect` schreibt nie Konfiguration.
- Command `source_suggestions()`: führt `detect()` für alle **nicht konfigurierten** Plattformen aus und liefert `{platform, detectedRoot}`. Keine Netzzugriffe, kein Scan der Spiele, kein Speichern.
- Vorschläge erscheinen beim Erststart (Onboarding) und in Einstellungen › Quellen. Der Nutzer bestätigt jeden Vorschlag einzeln.
- **„Nicht jetzt“ (Q4):** blendet den Vorschlag bis zum nächsten Start von ICHI aus. Gespeichert wird das nur im Speicher, nicht in der DB. In Einstellungen › Quellen bleibt die Plattform als „erkannt, nicht hinzugefügt“ jederzeit sichtbar. (Auslegung von „vorübergehend“ durch den Architect: bis zum Neustart; eine andere Dauer ist eine reine UI-Frage ohne Architekturfolge.)
- **Manuell:** Jede unterstützte Plattform lässt sich auch ohne Erkennung hinzufügen. Der Nutzer kann einen Pfad angeben (Ordnerdialog im Core, ADR-0011). Der Core prüft ihn mit `detect_at(path)`; ungültig → `SOURCE_PATH_INVALID`, nichts wird gespeichert.
- Ein hinzugefügter Launcher, der später nicht mehr gefunden wird, ist ein echter Fehler (`adapter_status` `not_installed`), weil der Nutzer die Plattform gewählt hat. Die UI zeigt ihn nur für hinzugefügte Plattformen.
- Je Plattform gibt es genau einen Launcher-Pfad. Mehrere Bibliotheken innerhalb eines Launchers (Steam) liest der Adapter wie bisher.

### Adapter (A3)
- Unverändert ADR-0006: lokal, nur lesend, Snapshot. Neu ist nur der Eingang `root: Option<PathBuf>`: `root_override`, sonst der erkannte Pfad. Der Steam-Adapter hat diese Injektion bereits für Tests (ADR-0006, `detect`).
- Die Quellen je Plattform stehen in ADR-0013 Teil A.

### Manuelle Spiele (A5)
- Daten: `platform_listing(platform='local', external_id=UUID)` und `installation` mit `install_path`, `launch_exe`, `launch_args?` sowie neu `working_dir?` (Standard: Ordner der Exe). `display_title` ist bearbeitbar.
- **Startziel (Q3):** ausschließlich eine `.exe`, gewählt per Dateidialog im Core (ADR-0011, Filter `*.exe`). Der Core prüft Endung **und** PE-Signatur (`MZ`). Verknüpfungen, Skripte, URIs und andere Dateitypen werden mit `LOCAL_TARGET_INVALID` abgelehnt.
- **Bearbeiten:** Startziel, Parameter, Arbeitsordner, Installationspfad und Titel lassen sich jederzeit ändern. `gameId`, Sessions und Artwork bleiben dabei erhalten.
- **Prüfungen im Core:** Exe existiert und ist eine Datei; Installationspfad existiert und ist ein Ordner; Parameter höchstens 1.024 Zeichen, ohne Zeilenumbrüche. Start immer detached ohne Rechteerhöhung (ADR-0007).
- **Session-Erkennung:** Der Pfad-Index enthält `install_path`. Liegt die Exe außerhalb, kommt zusätzlich ihr Ordner hinein (ADR-0007).
- **Keine Doppelführung mit Plattformspielen (Q6):** Eine Exe darf nicht zugleich manuelles und plattformverwaltetes Spiel sein. Verglichen wird das **konkrete Startziel**: der normalisierte Pfad der gewählten Exe (absolut, ohne Groß- und Kleinschreibung, aufgelöste `..`) gegen die bekannten Start-Exes der Plattform-Installationen (`installation.launch_exe` aus Adapterdaten). Treffer → `LOCAL_TARGET_PLATFORM_OWNED{gameId}`, die UI zeigt den vorhandenen Eintrag. Andere Exes im selben Spielordner (Editor, Server, Tools) sind erlaubt.
  - **Folge für Adapter:** Jeder Adapter, dessen Quelle das Startziel nennt, speichert es in `installation.launch_exe`: Epic `LaunchExecutable` (ADR-0013 #9), GOG `exe` (#20); Ubisoft, Battle.net und EA nach ihrem Spike.
  - **Grenze Steam:** `appmanifest` nennt keine Start-Exe (die Mindestfelder nach ADR-0006 enthalten keine, `appinfo.vdf` ist ausgeschlossen). Für Steam-Spiele ist die Prüfung daher nicht möglich; eine manuelle Exe in einem Steam-Ordner wird nicht abgelehnt. Das ist eine bekannte Grenze, kein Blocker. Q6 schließt den Vergleich über den ganzen Ordner ausdrücklich aus.
  - Die Prüfung gilt für alle Plattform-Installationen in der DB, auch für Plattformen, die gerade deaktiviert oder entfernt sind, solange die Installation nicht `removed` ist.
  - Die Launcher-Vorgabe (ADR-0007) bleibt eine Regel; diese Prüfung ist ihre Durchsetzung beim Hinzufügen bzw. Bearbeiten.
- **Entfernen:** setzt `installation.state = removed` (ADR-0004). Die Dateien auf dem Datenträger bleiben unberührt.

### SteamGridDB für manuelle Spiele (A6)
- **Ablauf „Spiel hinzufügen“:**
  1. Exe wählen.
  2. Der Core schlägt einen Suchbegriff vor: `ProductName` aus der Versionsressource der Exe, sonst den Ordner- bzw. Dateinamen.
  3. Ist SteamGridDB aktiv: Titelsuche. Der Nutzer sieht die Treffer mit Namen und Cover-Vorschau. Er kann den Begriff ändern und neu suchen.
  4. Bei mehreren Treffern wählt der Nutzer immer selbst. Bei genau einem Treffer ist dieser vorausgewählt; gespeichert wird erst nach Bestätigung (Q1). Es gibt keine Zuordnung ohne Nutzeraktion (`link_source = 'user'`).
  5. Nach der bestätigten Zuordnung (`provider_game_link`): Titel aus SteamGridDB übernehmen (bearbeitbar) und automatisch das bestbewertete Bild je Typ `cover`, `hero`, `logo`, `icon` laden (Q2). Die Bilder sind Rang 3 (`steamgriddb_auto`, `is_override = 0`). Ein Typ mit aktiver manueller Auswahl wird übersprungen; eine spätere manuelle Auswahl hat immer Vorrang. Ändert der Nutzer die Zuordnung, ersetzt der Core nur die automatischen Bilder, nie die manuellen.
  - Fehlt ein Bildtyp bei SteamGridDB oder scheitert der Download, bleibt für diesen Typ das Fallback. Das Hinzufügen gilt trotzdem als erfolgreich (kein Rollback).
  6. „Ohne Zuordnung fortfahren“ ist immer möglich. Das Spiel bekommt dann den eingegebenen Titel und das Fallback-Artwork.
- Ohne Key bzw. offline: Das Hinzufügen funktioniert vollständig, nur ohne Identifikation. Die Zuordnung lässt sich später nachholen.
- Automatisch geladene SteamGridDB-Bilder sind Rang 3 (automatisch, `is_override = 0`, ADR-0010). Eine manuelle Auswahl hat weiter Vorrang und wird nie überschrieben (T-INV aus ADR-0014).
- Die Zuordnung hängt am `game` und führt nichts zusammen (E1).
- Plattformspiele behalten den Ablauf aus ADR-0014. Die Zuordnung über die Plattform-ID ist vorgeschlagen und wird erst mit der Auswahl gespeichert.

### Einheitliche Bibliothek und Duplikate (A7)
- `library_list` liefert alle Listings aller hinzugefügten Quellen und aller manuellen Spiele in einer Liste mit `platform` als Quelle.
- **Innerhalb einer Plattform:** Der Anker `UNIQUE(platform, external_id)` (ADR-0004) bleibt. Lokaler Scan und Konto-Sync derselben Plattform landen dadurch im selben Listing (ADR-0015, ID-Abbildung).
- **Manuelle Spiele:** Eine Exe darf höchstens einmal unter den nicht entfernten manuellen Spielen vorkommen; Vergleich über den normalisierten Pfad ohne Groß- und Kleinschreibung. Ein zweiter Versuch ergibt `LOCAL_DUPLICATE{gameId}`, und die UI springt zum vorhandenen Eintrag. Für die Exe eines **entfernten** manuellen Spiels gilt Q5: `local_game_add` erkennt sie und reaktiviert den bestehenden Eintrag (`installation.state` → `installed`, dieselbe `gameId`). Sessions und damit die ICHI-Spielzeit, Favorit, Artwork und SteamGridDB-Zuordnung bleiben erhalten. Neue Eingaben aus dem Dialog (Parameter, Arbeitsordner, Installationspfad, Titel) überschreiben die gespeicherten Werte. Antwort `{gameId, reactivated: true}`, die UI meldet die Reaktivierung. Kommt dieselbe Exe in mehreren entfernten Einträgen vor (Altbestand), wird der zuletzt entfernte reaktiviert.
- **Über Quellen:** Es wird nie automatisch zusammengeführt (E1). Ein Hinweis „möglicherweise doppelt“ ist nicht vorgesehen; er wäre eine eigene Produktentscheidung.

### Entfernen und Deaktivieren (A8)
- **Deaktivieren** (`local_enabled = false` bzw. `account_enabled = false`): Es gibt keinen Scan bzw. Sync mehr. Daten bleiben gespeichert. Listings werden in der Bibliothek nur angezeigt, wenn noch eine aktive Seite (lokal oder Konto) sie trägt.
- **Entfernen** der Plattform: setzt `removed_at` und schaltet beide Seiten aus. Kein Datensatz wird gelöscht. Listings, Installationen, Sessions, Spielzeit, Erfolge, Metadaten und Artwork bleiben erhalten; ausgeblendet ist alles, was keine aktive Quelle mehr trägt. Wird die Plattform erneut hinzugefügt, kommen dieselben `gameId`s zurück.
- **Zugangsdaten beim Entfernen (Q4):** Ist ein Konto verbunden, fragt der Dialog ausdrücklich „Zugangsdaten löschen“ (Standard „Ja“). Bei „Ja“: Trennen nach ADR-0015 (Revoke best effort, Credential Manager, DPAPI-Datei und Login-Profil löschen). Bei „Nein“ bleiben die Zugangsdaten gespeichert, aber unbenutzt, bis die Plattform wieder hinzugefügt oder das Konto getrennt wird. Synchronisierte Bibliotheksdaten bleiben in beiden Fällen erhalten. `source_remove(platform, deleteCredentials: bool)`.
- **Kein Zustandswechsel durch Abschalten:** Ein nicht aktiver Adapter scannt nicht. Seine Listings werden deshalb weder `missing` noch `removed` (ADR-0004: kein Scan = keine Zustandsänderung). Eine nicht aktive Plattform ändert keine Daten.
- **Dateien:** ICHI löscht, verschiebt und schreibt nie Dateien außerhalb von `app_data_dir`, `app_cache_dir` und `app_log_dir` (ADR-0006, ADR-0011). Es gibt weder Deinstallation noch „Dateien löschen“.
- **Endgültiges Löschen** synchronisierter Daten ist nur als eigene, bestätigte Aktion denkbar („Synchronisierte Daten entfernen“, ADR-0015). Sie löscht nie Sessions.

### IPC (Skizze, endgültig mit dem Umsetzungsauftrag in ADR-0003)
- Commands:
  - `source_list()` (ersetzt `sources_available` und `integration_list`): `{platform, configured, localEnabled, accountEnabled, root, rootSource: 'detected'|'manual', adapterState?, accountState?}`
  - `source_suggestions()`, `source_pick_folder(platform) -> {pickRef, displayPath, valid}`, `source_add(platform, mode: 'local' | 'accountOnly', pickRef?)`, `source_set_root(platform, pickRef?)` (`null` = erkannten Ordner verwenden), `source_set_enabled(platform, part, on)`, `source_rescan(platform)`, `source_remove(platform, deleteCredentials)`. Pfade kommen nie als Text aus der UI, nur als `pickRef` aus dem Ordnerdialog im Core (ADR-0011). Einheitliche Signatur (Review 2026-12-10); sie gilt auch für ADR-0015 und AK-SM4.
  - `local_game_pick_exe()`, `local_game_add(input) -> {gameId, reactivated}`, `local_game_update(gameId, input)`, `local_game_remove(gameId)`
  - `sgdb_search(term)` ist schon in ADR-0014 vorgesehen; neu ist `sgdb_identify(gameId, remoteGameId)`, das Zuordnung, Titel und das Laden des Artworks auslöst.
- Events: `source_changed{platform}`, danach `library_changed`.
- Fehlercodes (neu): `SOURCE_PATH_INVALID`, `SOURCE_NOT_CONFIGURED`, `LOCAL_DUPLICATE{gameId}`, `LOCAL_TARGET_PLATFORM_OWNED{gameId}`, `LOCAL_TARGET_INVALID`.

## Konsequenzen
- Startscan und Tracker richten sich nach `platform_source`. Ohne hinzugefügte Plattform startet ICHI mit leerer Bibliothek und einem Onboarding statt einer Fehlermeldung.
- `adapter_status` gibt es nur für hinzugefügte Plattformen. `not_installed` bedeutet jetzt: „hinzugefügt, Launcher nicht gefunden“.
- Die Leerzustände des CD (ES-1 bis ES-3) müssen überarbeitet werden: Onboarding mit Vorschlägen, kein Hinweis auf nicht gewählte Plattformen.
- SteamGridDB wird für manuelle Spiele vom reinen Artwork-Werkzeug zum Teil des Hinzufügen-Ablaufs (ADR-0014 geändert).
- **Upgrade (Q0):** Die Migration, die `platform_source` einführt, legt für jede Plattform mit mindestens einem Listing eine Zeile an (`local_enabled = 1`, `root_override = NULL`, `added_at` = Zeitpunkt der Migration). Heute betrifft das nur Steam. Wird der Launcher danach nicht gefunden, zeigt der Status `not_installed` (hinzugefügt, nicht gefunden), Daten bleiben unverändert. Gezählt werden Listings in jedem Zustand (auch `removed`), `platform = 'local'` ist ausgeschlossen. Die Migration läuft mit Backup nach ADR-0005. Test: DB mit Steam-Listings → Steam hinzugefügt; DB nur mit entfernten Steam-Listings → Steam hinzugefügt; leere DB → keine Plattform.
- **Reverse-Fall zu Q6:** Wird eine Exe, die bereits als manuelles Spiel geführt ist, später von einem Plattform-Scan als Startziel gemeldet, ändert der Scan das manuelle Spiel nicht (Adapter schreiben nur ihre eigenen Listings). Beide Einträge bestehen dann, bis der Nutzer handelt: O-16-1.

## Abgleich mit dem Design (2026-12-10)
Quelle: `docs/design/sources-and-manual-games.md` (CD, Stand 2026-12-10, noch nicht committet) mit AK-SM1–AK-SM15 und RQ-SM1–RQ-SM5, dazu die Änderungen an `creative-foundation.md`, `empty-states.md`, `launch-states.md`, `artwork-change.md`.

**PO-Entscheidungen vom 2026-12-10 (Design)**
- **O-NI1:** Nicht installierte Spiele erscheinen im Fullscreen nur in der Bibliothek, nicht in der Home-Leiste „Alle Spiele“. Umsetzung nur im UI-Selektor (`status = notInstalled`), keine Core-Folge.
- **O-SM2:** „Beide behalten“ ist eine dauerhafte Nutzerentscheidung; kein erneuter Hinweis für dasselbe Paar. Damit ist auch **O-16-1 entschieden:** Hinweis am manuellen Eintrag mit den Aktionen „Manuellen Eintrag entfernen“, „Zum Plattformeintrag“, „Beide behalten“; nie automatisch entfernen.
- **O-SM3:** Plattformen bleiben mit Textlabels gekennzeichnet; keine Herstellerlogos.
- **O-NI2:** Nicht installierte Spiele erscheinen nicht in „Weiterspielen“ (Desktop-Leiste und Fullscreen-Shelf). Nur UI-Selektor.
- **O-SM4:** Quellenverwaltung, manuelle Spiele und SteamGridDB werden vor der Steam-Kontoanbindung umgesetzt (Reihenfolge README „Implementierungsreihenfolge“).
- **„Manuell“:** Die Quellenart heißt in der UI „Manuell“. Intern bleibt `platform = 'local'` (DB, IPC, Code); nur das Label im Frontend ändert sich, damit keine Migration der Werte nötig ist.

**Prüfung RQ-SM1 bis RQ-SM5**
| RQ | Ergebnis | Ergänzung |
|---|---|---|
| RQ-SM1 Prüfergebnis nach der Dateiwahl | konsistent, **unvollständig** | Die UI übergibt nie Pfade (ADR-0011). `local_game_pick_exe()` liefert daher `{pickRef, displayPath, searchTerm, check}` mit `check` = `ok` \| `invalid` \| `duplicate{gameId}` \| `platformOwned{gameId}` \| `reactivatable{gameId, title}` (Titel nötig, weil entfernte Spiele nicht in `library_list` stehen). `local_game_add`/`local_game_update` nehmen `pickRef` statt Pfad. Ebenso `local_game_pick_folder(kind: 'workingDir'\|'installDir') -> {pickRef, displayPath}`. Der Core prüft beim Speichern erneut (Datei kann sich geändert haben). `pickRef` gilt nur im Speicher und nur für diese Sitzung. |
| RQ-SM2 Cover-Vorschau je Treffer | konsistent mit ADR-0016, **Folge für ADR-0014** | Die Titelsuche liefert keine Bilder; je Treffer ist ein Grids-Request nötig. Vorschau daher **nachgeladen** über `sgdb_candidate_preview(remoteGameId) -> {previewUrl \| null}` (Schema `ichi-img` `preview/<token>`, ADR-0010), höchstens für die ersten 6 Treffer, gedrosselt wie alle Provider-Requests. Fehlende Vorschau → Platzhalter, kein Fehler. |
| RQ-SM3 O-16-1-Paar, einmalig, dauerhaft „Beide behalten“ | konsistent, **Datenmodell fehlte** | Tabelle `manual_platform_overlap` (unten), Event `manual_overlap_detected`, Feld im `GameDto`, Command `manual_overlap_keep_both`. |
| RQ-SM4 `source_list()` mit Gruppen, Reihenfolge, Spielanzahl | teilweise | Core liefert je Plattform des Builds in E3-Reihenfolge: `configured`, `localEnabled`, `accountEnabled`, `root`, `rootSource`, `detectedRoot?` (für „Erkannten Ordner verwenden“), `suggested` (erkannt, nicht hinzugefügt), `adapterState?`, `scanning`, `lastSuccessAt?`. **Gruppierung und Spielanzahl leitet das Frontend ab**: Gruppen aus `configured`/`suggested`, Anzahl aus `library_list` wie RQ-TC2 (gleicher Selektor, inklusive „+ n technische Komponenten“). Kein eigener Zähler im Core. |
| RQ-SM5 „Nicht jetzt“ | **bestätigt** | Zustand liegt nur im Frontend (Speicher des Fensters), kein Command, keine Persistenz. Ein Neuladen der WebView zählt wie ein Neustart. |

**Abgleich AK-SM1 bis AK-SM15**
| AK | Core-Grundlage | Lücke → Ergänzung |
|---|---|---|
| SM1 keine Warnung ohne Launcher | `adapter_status` nur für hinzugefügte Plattformen (K1, K2) | – |
| SM2 Vorschlag, Einlesen erst nach Klick | `source_suggestions`/`source_list.suggested`, `source_add` | – |
| SM3 „Nicht jetzt“ bis Neustart | RQ-SM5 | – |
| SM4 ungültiger Ordner | `source_add(platform, 'local', pickRef)`, `SOURCE_PATH_INVALID` | `source_pick_folder(platform) -> {pickRef, displayPath, valid}`, damit die UI vor dem Speichern prüfen kann |
| SM5 Erkennen aus, [Rückgängig] | `source_set_enabled`; kein Zustandswechsel ohne Scan | – |
| SM6 Entfernen mit Checkbox | `source_remove(platform, deleteCredentials)`; `accountState` in `source_list` | Konto-Teil erst mit ADR-0015 Stufe 0; bis dahin keine Checkbox (kein Konto möglich) |
| SM7 Upgrade Steam (Q0) | Migration legt `platform_source` an | Onboarding-Kennzeichen (RQ-ES6, `setting`) muss beim Upgrade **als abgeschlossen** gesetzt werden, wenn Daten vorhanden sind; sonst erschiene ES-1 |
| SM8 eindeutiger Treffer, dann Artwork | `sgdb_search`, `local_game_add(… remoteGameId?)` lädt Artwork | Ergebnis kommt asynchron: Event `artwork_changed{gameId, kind}` (ADR-0010) je geladenem Typ |
| SM9 mehrere Treffer, ohne Zuordnung | `remoteGameId = null` | – |
| SM10 ohne SteamGridDB | `provider_status` (ADR-0014) | – |
| SM11 `.lnk`/`.bat`/falsche Exe, Duplikat, Plattform-Startdatei | RQ-SM1 `check` | Q6 greift erst, wenn ein Adapter `launch_exe` speichert (Epic, GOG); mit nur Steam ist der Fall nicht testbar |
| SM12 Reaktivierung | `reactivated` | – |
| SM13 Bearbeiten, neue Zuordnung ersetzt nur Automatik | `local_game_update`, `sgdb_identify` | `game_get` liefert für manuelle Spiele `{exeDisplayPath, launchArgs?, workingDirDisplayPath?, installDisplayPath, sgdbLink?{remoteGameId, name}}` (Pfade nur zur Anzeige, ADR-0003) |
| SM14 O-16-1 einmaliger Toast, Hinweis | RQ-SM3 | siehe Datenmodell |
| SM15 Tastatur, Ctrl+N | Frontend | – |

**Datenmodell „Beide behalten“ (O-SM2, RQ-SM3)**
- Tabelle `manual_platform_overlap(manual_listing_id, platform_listing_id, detected_at, notified_at?, decision?, decided_at?)`, PK `(manual_listing_id, platform_listing_id)`, `decision` ∈ {`keep_both`}, FK `ON DELETE RESTRICT`.
- **Erkennung:** nach jedem erfolgreichen Scan, im selben Schritt wie `reconcile`: normalisierte `launch_exe` aller manuellen Installationen (nicht `removed`) gegen die gemeldeten Startziele der Plattform. Neues Paar → Zeile mit `detected_at`; existiert die Zeile schon, bleibt sie unverändert (keine erneute Meldung, auch nicht nach Entfernen und Reaktivieren).
- **Meldung:** Event `manual_overlap_detected{manualGameId, platformGameId}` nur, wenn `notified_at` leer ist; danach `notified_at` setzen. Der Toast erscheint damit einmal je Paar, auch über Neustarts.
- **Hinweis aktiv**, solange `decision IS NULL`, beide Listings sichtbar und das Startziel weiter übereinstimmt. `GameDto` des manuellen Eintrags erhält `overlap?: {platformGameId, platform}`.
- `manual_overlap_keep_both(manualGameId, platformGameId)` setzt `decision = keep_both` dauerhaft. Danach kein Hinweis und kein Toast mehr für dieses Paar.
- „Manuellen Eintrag entfernen“ nutzt `local_game_remove`; die Zeile bleibt (Historie). Nichts wird zusammengeführt (E1), Spielzeit nicht übertragen.

**Spielzeit-Texte (ADR-0015, ADR-0004)**
- Es gilt der **Spielzeit-Grundsatz des PO vom 2026-12-10** (ADR-0004, „Konto-Daten“): Plattformwert, wenn verwertbar; nur sonst ICHI-Spielzeit aus Sessions; nie addiert oder vermischt; ICHI ist kein paralleler Tracker.
- **DTO** (`GameDto`): `playtimeMinutes?` (der eine ausgewiesene Wert, auch für Sortierung), `playtimeSource: 'platform' | 'ichi' | null`, `playtimePlatform?: Platform`. `ichiPlaytimeMinutes` entfällt. `lastPlayedAt` bleibt die `max`-Regel.
- **Anforderungen an die Texte (CD):**
  1. Jeder angezeigte Spielzeitwert nennt seine Quelle, z. B. „47 h · laut Steam“ bzw. „47 h · in ICHI erfasst“ (Wortlaut CD).
  2. ~~ICHI-Spielzeit neben einem Plattformwert als eigene Zeile.~~ Geändert 2026-12-10 (Spielzeit-Grundsatz): Neben einem Plattformwert wird **keine** ICHI-Spielzeit ausgewiesen. Die CD-Faktenzeile „In ICHI erfasst“ in `empty-states.md` §4 entfällt (K14).
  3. `null` bzw. „Noch keine Spielzeit erfasst“ nur, wenn weder ein verwertbarer Plattformwert noch eine Session vorliegt (ES-7).
  4. Der ⓘ-Text „Frühere Spielzeit aus Steam oder Epic Games wird nicht übernommen“ ist falsch: Steam (lokal und Konto), GOG, Ubisoft und EA liefern Plattform-Spielzeit; Epic, Battle.net und manuelle Spiele haben nur ICHI-Spielzeit.
  5. `creative-foundation.md` „Plattform-Spielzeit: entfallen“ und der Bezug „ADR-0004 (Spielzeit nur aus ICHI-Sessions)“ in `empty-states.md` sind zu korrigieren.
  6. Texte zu Q5 (Reaktivierung) betreffen manuelle Spiele; dort ist die ICHI-Spielzeit immer der ausgewiesene Wert. Texte zu §4.7.1 (Umstufung) nennen den ausgewiesenen Wert mit seiner Quelle.
  7. Trenner und Hinweise bei der Sortierung (ES-8) zählen Spiele mit angezeigtem Wert, egal aus welcher Quelle.

**Kontoanbindung (O-SM1)**
- **Entwurf liegt vor** (`docs/design/account-connection.md`, CD, uncommittet), gebraucht ab Schritt 6/7 der Reihenfolge; Freigabe durch den PO steht aus. Abgleich RQ-AC1–AC5 in ADR-0015; O-AC1 und O-AC2 entschieden.
- Eingaben des Architect an den CD: Konto-Status `disconnected`/`connecting`/`connected`/`syncing`/`auth_expired`/`error{code}` mit `lastSyncAt`; Anmeldearten je Plattform (ADR-0015: Steam Key + OpenID bzw. SteamID von Hand; Browser-Login im eigenen Fenster für Epic, GOG, Battle.net, Ubisoft, EA); Fehlercodes `AUTH_REQUIRED`, `AUTH_EXPIRED`, `ACCOUNT_RATE_LIMITED{retryAfterSec}`, `ACCOUNT_UNREACHABLE`, `ACCOUNT_FORMAT_CHANGED`, `INTEGRATION_DISABLED`, `ACCOUNT_PROFILE_PRIVATE`, `AUTH_CANCELLED`, `AUTH_TIMEOUT`; „Konto trennen“ mit optionalem „Synchronisierte Daten entfernen“ (Standard aus, Umfang nach PO M2); feste Links zu den Widerrufsseiten; Key-Eingabe nur in Richtung Core; Sync beim Start höchstens einmal je 24 h plus manuell; der Platz in der Quellenzeile ist reserviert (§3.2 der CD-Spezifikation).

**Weitere Befunde in den Design-Dokumenten**
- `creative-foundation.md` E3-Zeile: „nur hinzugefügte Plattformen erscheinen“ gilt für Bibliothek und Filter, nicht für Einstellungen › Quellen (dort erscheinen alle). Konsistent mit `sources-and-manual-games.md` §3.
- `creative-foundation.md`: „Weiterspielen“ ohne nicht installierte Spiele ist seit O-NI2 entschieden (vom CD eingearbeitet).
- `empty-states.md` ES-1: Onboarding-Kennzeichen braucht die Tabelle `setting` (RQ-ES6), die es auf master noch nicht gibt.

## Konflikte mit dem Ist-Stand (master `65dab87`, Umsetzung erst mit Auftrag)
| # | Ist | Soll | Wirkung |
|---|---|---|---|
| K1 | `startup_scan` scannt Steam immer | nur hinzugefügte Plattformen mit `local_enabled` | Änderung in `src-tauri` und `library::run_scan` |
| K2 | `adapter_status` für Steam auch ohne Launcher (`not_installed`); Desktop-Leerzustand „Steam wurde auf diesem PC nicht gefunden“ und Banner „{Quelle} wurde nicht gefunden …“ (`App.tsx`, Test in `App.test.tsx`) | kein Status und keine Meldung ohne Konfiguration | Verstößt gegen A1; Frontend, Tests und Sprachkatalog betroffen; CD-Leerzustände neu |
| K3 | `detect` nur über die Registry | dazu `root_override` | kleine Änderung, die Injektion existiert |
| K4 | Pfad-Index des Trackers aus allen Steam-Listings | nur aktive Quellen | `sessions`, Tests T2 |
| K5 | `game_launch` prüft die Quelle nicht | `SOURCE_NOT_CONFIGURED` bei nicht aktiver Plattform | `launch`, ADR-0007 „Start erlaubt je Status“ |
| K6 | bestehende DB mit Steam-Daten, aber ohne `platform_source` | Steam gilt als hinzugefügt (Q0) | Teil der Migration der Stufe 0 |
| K7 | `GameStatus::NotInstalled` mit Kommentar „kommt im MVP nicht vor“ (`domain.rs`) | kommt vor (P1) | Kommentar, Schritt 1 |
| K8 | CD-Dokumente auf master: `creative-foundation.md` (E2 „keine UI für `notInstalled`“, E7 alt, Beispieltext „Steam wurde nicht gefunden.“), `empty-states.md` ES-1 bis ES-4 | Onboarding mit Vorschlägen, keine Meldung für nicht hinzugefügte Plattformen, `notInstalled` sichtbar, Dialoge für manuelle Spiele, SteamGridDB-Auswahl und Entfernen | aktualisierte CD-Dokumente (uncommittet) vor Schritt 2 auf master |
| K9 | `launch::allowed_schemes` lässt `com.epicgames.launcher://` nur im Dev-Build zu (Test `whitelist_steam_always_epic_only_in_dev_build`) | Sperre entfällt (ADR-0013 neu); Zulassung hängt an der aktiven Quelle | mit dem Epic-Adapter |
| K10 | kein Command zum erneuten Einlesen; nur Startscan | „Erneut einlesen“ je Plattform (`source_rescan(platform)`) | Schritt 1 |
| K11 | `launch::prepare` kennt nur URIs, kein Exe-Start | detached Exe-Start nach ADR-0007 für manuelle Spiele | Schritt 3 |
| K12 | Artwork-Pipeline (ADR-0010: Tabelle `artwork`, Schema `ichi-img`, Thumbs) fehlt ganz | Voraussetzung für SteamGridDB und Q2 | Schritt 4a |
| K13 | `0001_init.sql`: `CHECK (platform IN ('steam','epic','local'))` in `platform_listing` und `adapter_status` | weitere Plattformen; Neuaufbau beider Tabellen nach ADR-0005 (Review M1) | ~~Migration spätestens mit dem ersten Adapter bzw. Connector von GOG, Ubisoft, Battle.net oder EA~~ → erledigt 2026-12-14: Migration `0008_platforms.sql` |
| K14 | `GameDto.playtime_minutes` ohne Quelle; Hinweistext `noPlaytimeHint` in `frontend/src/shared/i18n.ts` („Frühere Spielzeit … wird nicht übernommen“); CD-Entwurf `empty-states.md` §4 mit Faktenzeile „In ICHI erfasst“ neben dem Plattformwert | Spielzeit-Grundsatz (ADR-0004): ein ausgewiesener Wert mit Quelle | Schritt 5; CD-Text vor Schritt 5 anpassen |
Bereits umgesetzte Sessions, Launch-Logik (T2) und Klassifizierung bleiben gültig.

## Offene Punkte (PO, kein Blocker)
- ~~**O-16-1:**~~ entschieden mit O-SM2 (2026-12-10). Ursprünglich: Umgang mit dem Reverse-Fall zu Q6 (manuelles Spiel, dessen Exe später eine Plattform als Startziel meldet). *Empfehlung Architect:* Hinweis am manuellen Eintrag „wird jetzt von {Plattform} verwaltet“ mit der Aktion „Manuellen Eintrag entfernen“ (Soft-Delete, Sessions bleiben); kein automatisches Entfernen. Bis zur Entscheidung bestehen beide Einträge.
- ~~**O-NI2**~~ → entschieden 2026-12-10: nicht in „Weiterspielen“.
- ~~**O-SM4**~~ → entschieden 2026-12-10: vor der Steam-Kontoanbindung.
