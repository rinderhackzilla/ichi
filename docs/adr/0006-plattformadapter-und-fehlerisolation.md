# ADR-0006: Plattformadapter-Vertrag und Fehlerisolation

- Status: **Accepted** (2026-12-08)
- Bezug: E2, E3, E7; ADR-0004, ADR-0013 (R1/R2-Vermerke); ADR-0014 (Provider sind keine Plattformadapter)
- Präzisiert 2026-12-08 (Spike S4, `docs/spikes/S4-steam-fixtures.md`, ohne Änderung der Entscheidung): Snapshot-Inhalt, Steam-Scan-Semantik, VDF-Parser, Tool-Ausschluss, Testbasis.
- Präzisiert 2026-12-08 (Entscheidung C des Projektverantwortlichen): technische Komponenten werden klassifiziert statt gefiltert.
- Präzisiert 2026-12-08 (PV-Entscheidungen O-TC3/O-TC4, ADR-0004): nur explizite Merkmale; Adapter liefert nur die automatische Klassifizierung.
- Präzisiert 2026-12-08 (Stand T1, `Joe/core-developer` `f50885a`, Review): Bedeutung von `scanning`, Statusregeln, doppelte appid, Auflistungsfehler, Scan-Thread.
- Geändert 2026-12-10 (PO-Vorgabe hybrides Modell, E7 neu; ADR-0013, ADR-0015): Adapter bleiben offline. Konto-Funktionen liegen in eigenen Connectors. Das Freigabe-Gate R1/R2 entfällt, die Abschaltung je Plattform erfolgt zur Laufzeit. Weitere Plattformen (GOG, Ubisoft, Battle.net, EA) bekommen Adapter nach diesem Vertrag.

## Kontext
- Im MVP gibt es drei Quellen: Steam, Epic und lokale Spiele (E3). Ab 2026-12-10 kommen GOG, Ubisoft, Battle.net und EA hinzu (Reihenfolge README, P6: Stufe 0, dann Steam).
- Adapter lesen nur installierte Spiele, rein lokal und lesend, ohne Logins. Gekaufte, nicht installierte Spiele kommen nur über Konto-Connectors (ADR-0015) und werden angezeigt (P1, E2 neu).
- Die Formate der Launcher sind überwiegend undokumentiert. Die zulässigen Quellen stehen in ADR-0013 Teil A.
- Ein defekter oder hängender Adapter darf andere Quellen nicht beeinträchtigen.

## Optionen
1. **Synchroner Trait, der einen Snapshot liefert**; der Core berechnet die Differenz zentral.
2. Async-Trait mit Delta-Events. Komplexer, und lokales Dateilesen braucht kein Async.
3. Adapter als eigene Prozesse oder Plugins. Überdimensioniert.

## Entscheidung
Option 1.
```rust
pub trait PlatformAdapter: Send + Sync {
    fn platform(&self) -> Platform;
    fn detect(&self) -> Availability;                       // Available{root} | NotInstalled | Error(code)
    fn scan(&self) -> Result<ScanSnapshot, AdapterError>;   // lokaler Zustand, nur lesend (Inhalt siehe unten)
    fn launch_spec(&self, l: &ListingRef, i: &InstallationRef) -> Result<LaunchSpec, AdapterError>;
    fn process_hints(&self, i: &InstallationRef) -> ProcessHints;
}
pub enum LaunchSpec { Uri(String), Exe { path: PathBuf, args: Vec<String>, cwd: PathBuf } }
```

**Regeln**
- **Erkennung und Wurzel (ADR-0016, 2026-12-10):** `detect()` liefert Vorschläge (`source_suggestions`) und aktiviert nie etwas. Der Scan bekommt als Wurzel den vom Nutzer angegebenen Pfad (`root_override`) oder den erkannten Pfad. `detect_at(path)` prüft einen manuell angegebenen Pfad.
- **Nur lesen, offline.** Kein Adapter schreibt in Dateien, Registry oder Konfiguration eines Launchers. Kein Netzwerk, keine Zugangsdaten. Online-Funktionen gehören in Provider (Artwork, ADR-0014) bzw. Konto-Connectors (ADR-0015), nie in Plattformadapter. Ein Adapter funktioniert immer ohne Konto.
- **Snapshot statt Delta:** `library::reconcile` ist die einzige Stelle, die Adapterdaten in die DB schreibt (Zustandsregeln siehe ADR-0004).
- **Fehlerisolation und Timeout (Befund B4):**
  - Jeder Scan (`detect` + `scan`) läuft in einem eigenen `std::thread` und wird mit einem Timeout von 30 s abgewartet [A]. (Umsetzung T1 statt ursprünglich `spawn_blocking`; vom Code Reviewer akzeptiert. Die Eigenschaften unten gelten unverändert.)
  - **Ein Timeout bricht den Thread nicht ab.** Der Thread ist nicht abbrechbar. Der Core verwirft nur das Warten, setzt den Adapter-Status auf `error{SCAN_TIMEOUT}` und lässt den Thread auslaufen. Ein Ergebnis, das danach noch eintrifft, wird verworfen.
  - **Kein paralleler Scan desselben Adapters:** Ein Flag pro Adapter (z. B. `AtomicBool scan_in_progress`) wird erst zurückgesetzt, wenn der Thread tatsächlich endet. Solange ein hängender Scan läuft, wird ein neuer Scan dieses Adapters übersprungen (Status bleibt `error{SCAN_TIMEOUT}`). Andere Adapter laufen normal.
  - Panics im Scan-Thread werden gefangen und führen zu `error{INTERNAL}`.
  - Ein fehlgeschlagener Scan oder ein Timeout **ändert keine** Installationen.
  - Der Status pro Adapter steht in `adapter_status` und geht per `adapter_status_changed` an die UI.
  - Präzisierung 2026-12-08 (CD RQ-ES1, RQ-ES4): Das Status-DTO enthält `state` (`ok`/`not_installed`/`error{code}`), `scanning: bool` und `lastSuccessAt | null`. Die IPC-Form (`AdapterStatusDto` mit getrenntem `errorCode`) und der Command `adapter_status_list()` stehen in ADR-0003, Command-Liste T1.
  - **Bedeutung von `scanning`** (Präzisierung 2026-12-08, Stand T1): „ein Scan-Ergebnis wird erwartet“, also vom Start des Startscans bis zur Anwendung des Ergebnisses oder bis zum Timeout. Es ist **nicht** dasselbe wie das interne `scan_in_progress`: Dieses verhindert nur parallele Scans und bleibt nach `SCAN_TIMEOUT` gesetzt, bis der Thread endet; das späte Ergebnis wird verworfen, `scanning` ist dann bereits `false`.
  - **Statusregeln:** Der Status ist nie `ok` mit `scanning = false` und `lastSuccessAt = null`. Scheitert das Speichern eines Scan-Ergebnisses, wird der Status `error{INTERNAL}`. Im Nur-Lese-Modus (ADR-0005) wird nicht gescannt; es gilt der gespeicherte Status, ohne gespeicherten Status `error{ADAPTER_UNAVAILABLE}`.
- **Quellen im Build** (Präzisierung 2026-12-08, CD RQ-ES5): Command `sources_available() -> Platform[]` liefert die im Build einkompilierten Quellen (Release ohne Feature `epic` → kein `epic`). Die UI blendet nicht enthaltene Quellen aus.
  - Geändert 2026-12-10: Da kein Release-Build mehr ausgeliefert wird, sind alle Quellen einkompiliert. ~~Maßgeblich ist der Laufzeitschalter `integration.<p>.local` (ADR-0015).~~ Maßgeblich ist die Plattformquelle `platform_source` (ADR-0016): Nur hinzugefügte Plattformen mit `local_enabled` werden gescannt; nicht hinzugefügte haben weder Status noch Meldungen. `sources_available` geht in `source_list()` auf (ADR-0016).
- **Tolerante Parser:** Unbekannte Felder werden ignoriert. Eine defekte Einzeldatei wird übersprungen und protokolliert (ADR-0012).
- **Snapshot-Inhalt** (Präzisierung 2026-12-08 nach S4): `ScanSnapshot { listings, unavailable_roots, unreadable_ids, unattributed_errors: bool }`.
  - Steam (Präzisierung 2026-12-08, Stand T1): Ein I/O-Fehler beim Auflisten einer erreichbaren Bibliothek setzt `unattributed_errors = true`; in diesem Scan wird kein Listing `removed` (ADR-0004).
  - Steam: Liegt dieselbe appid in zwei Bibliotheken, liefert der Snapshot **ein** Listing: das mit vorhandenem Installationsordner, sonst das aus der ersten Bibliothek in `libraryfolders.vdf`.
  - `unavailable_roots`: gelistete, aber nicht erreichbare Bibliotheken bzw. Ordner.
  - `unreadable_ids`: IDs, deren Quelldatei vorhanden, aber nicht verwertbar ist (defekt, Pflichtfeld fehlt, nicht vollständig installiert).
  - `unattributed_errors`: Eine defekte Datei ließ sich keiner ID zuordnen.
  - Die Auswertung (`removed` nur bei belegter Abwesenheit) steht in ADR-0004.
  - Ein Scan mit unerreichbaren Bibliotheken oder defekten Einzeldateien ist **erfolgreich** (Status `ok`); die Teilausfälle werden protokolliert (ADR-0012, ohne Pfade und Titel auf INFO).
- **Mindestfelder je Quelle** (Datenminimierung nach ADR-0013):
  - **Steam:** appid, Name, installdir, `StateFlags`, `LastPlayed` (bestätigt durch S4, ADR-0004), Bibliothekspfade. **Nie gelesen bzw. übernommen:** `LastOwner` (SteamID64) und alle übrigen Felder. ~~`localconfig.vdf` wird nicht verwendet.~~ Seit 2026-12-10 (P4, ADR-0013 #1/#4): Der Steam-Adapter liest aus `userdata\<id>\config\localconfig.vdf` **ausschließlich** je appid `Playtime` (Minuten [A]) und `LastPlayed`. `<id>` kommt aus `HKCU\Software\Valve\Steam\ActiveProcess\ActiveUser` [A]; ist der Wert `0` oder fehlt er, wird die Datei nur gelesen, wenn es genau einen `userdata`-Ordner gibt, sonst nicht. Alle übrigen Werte liest der Minimalparser nicht aus. Die Konto-ID (`ActiveUser` bzw. `<id>`) wird wie `LastOwner` nie gespeichert, geloggt oder über IPC übertragen. **Bekannte Grenze:** Wechselt der Nutzer das Steam-Konto, überschreibt der nächste Scan `platform_playtime` (`local_file`) mit den Werten des neuen Kontos. Ein Fehler in dieser Datei setzt den Scan nicht auf `error`, sondern lässt nur die Spielzeit leer (protokolliert ohne Inhalt).
  - **Epic** (Ordner- und Scanregel, Präzisierung 2026-12-08; Format weiter [A] bis zum Epic-Teil von S4):
    - `detect`: Manifest-Ordner (`%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests`, Pfad über den Known Folder `ProgramData` ermittelt [A]) fehlt → `NotInstalled`, keine Zustandsänderung (ADR-0004).
    - Ordner existiert, ist aber nicht lesbar (Zugriff verweigert, I/O-Fehler) → Scan-Fehler `error{MANIFESTS_UNREADABLE}`, keine Zustandsänderung.
    - Ordner existiert, ist lesbar und leer → gültiger Snapshot ohne Listings; die Abwesenheit aller Epic-Listings gilt als belegt (`removed`, ADR-0004).
    - Eine `.item`-Datei, die nicht lesbar oder defekt ist und keiner ID zugeordnet werden kann → `unattributed_errors = true` (kein `removed` in diesem Scan).
  - **Epic-Felder:** AppName, CatalogNamespace, CatalogItemId, DisplayName, InstallLocation, LaunchExecutable [A]. Tool- und Engine-Einträge werden wie bei Steam als `technical` klassifiziert, nicht gefiltert (Entscheidung C); der Umgang mit DLC-Einträgen ist offen (S4 Epic-Teil) [A].
  - **Lokal:** Die Daten stammen vom Nutzer und liegen in der DB. `scan` prüft nur, ob Exe und Ordner existieren. Verwaltung (Startziel, Parameter, Arbeitsordner, Installationspfad, Duplikate) nach ADR-0016. Die Quelle `local` braucht keine Konfiguration.
  - **Startziel in Adapterdaten (ADR-0016, Q6):** Nennt die Quelle die Start-Exe (Epic `LaunchExecutable`, GOG `exe`, weitere nach Spike), speichert der Adapter sie als absoluten Pfad in `installation.launch_exe`. Sie dient nur der Duplikatprüfung gegen manuelle Spiele und der Session-Erkennung, **nie** einem Start (Launcher-Vorgabe, ADR-0007). Steam liefert keine Start-Exe.
- ~~**Freigabe-Gate R1/R2 (ADR-0013):**~~ **Gegenstandslos seit 2026-12-10** (keine Auslieferung, ADR-0013). Das Cargo-Feature `epic` darf als Entwicklungsschalter bleiben oder entfallen (Core Developer); der CI-Check wird nicht gebaut. Ursprünglicher Text:
  - Der Epic-Adapter hängt am Cargo-Feature `epic` von `ichi-core`. Es ist in den `default`-Features enthalten, Entwicklungs- und Test-Builds haben Epic also aktiv (R1).
  - Der **Distributions-Build** (CI-Release-Job bzw. `tauri build` für die Auslieferung) baut mit `--no-default-features` und einer expliziten Feature-Liste **ohne** `epic`.
  - Ein CI-Check im Release-Job schlägt fehl, wenn `epic` aktiv ist, solange in ADR-0013 kein R2-Vermerk für Epic (#9/#10) steht.
  - Dasselbe Muster gilt für jede weitere Quelle mit R1 ohne R2. Für Steam (#1–#3, #6) liegt R2 ebenfalls noch nicht vor; das betrifft die Auslieferung insgesamt (siehe ADR-0013, Release-Gate).
- ~~Bevorzugt wird ein vorhandenes Crate (`steamlocate`, ein Text-VDF-Parser), sofern Lizenz und Reife passen.~~ Ersetzt 2026-12-08 durch „Steam-Adapter nach S4“. **Ausgeschlossen:** binäre `appinfo.vdf`, binäre `appcache/librarycache/assetcache.vdf`.

**Steam-Adapter nach S4** (2026-12-08)

*Durch Spike nachgewiesen (S4, 65 echte Manifeste, 3 Bibliothekseinträge, 11 Fixture-Fälle):*
- `SteamPath` in `HKCU` ist kleingeschrieben und enthält `/`.
- Schlüssel in `appmanifest` sind uneinheitlich geschrieben (`lastupdated`, `LastPlayed`); ältere Clients schreiben anders [A].
- Echte Dateien: UTF-8 ohne BOM, LF. BOM und CRLF sind defensiv abgedeckt (Fixture `field_variants`).
- Ein veralteter Bibliothekseintrag (Ordner fehlt) kam real vor (`stale_library`).
- `libraryfolders.vdf` existiert im aktuellen Format; das ältere Format vor 2021 ist nur aus öffentlichen Quellen bekannt [A] und als Fixture abgebildet.
- `StateFlags` real: 4 (63×) und 6 (2×, spielbar).
- `steamlocate` 2.1.1: liest beim Deserialisieren alle Felder inklusive `LastOwner`, liest den nicht freigegebenen Registry-Wert `HKLM\…\InstallPath`, liefert kein `LastPlayed`, bricht beim alten `libraryfolders`-Format den ganzen Scan ab und scheitert an BOM.
- `keyvalues-parser` 0.2.4 (MIT/Apache-2.0): funktioniert, aber Schlüssel case-sensitiv, BOM nicht unterstützt, Abhängigkeit `pest_stack_guard` → `stacker`/`psm` mit C/ASM-Buildskript.

*Entscheidung Architect:*
- **`steamlocate` ist ausgeschlossen** (Datenminimierung nach ADR-0013 #3, nicht freigegebene Registry-Quelle nach #1, fehlendes `LastPlayed`, Totalausfall beim alten Format).
- **Parser: eigener Minimalparser für Text-KeyValues** in `ichi-core::adapters::steam` (Modul `vdf`), **nicht** `keyvalues-parser`.
  - Begründung: Dateien unter 10 KB, 5 benötigte Felder; BOM-Behandlung und Schlüssel ohne Groß-/Kleinschreibung bräuchten auch mit dem Crate eigenen Code; keine neue Abhängigkeit mit nativem Build-Schritt; volle Kontrolle über Datenminimierung.
  - Umfang: Tokenizer für Strings in Anführungszeichen und `{` `}`, Escapes `\\` und `\"`, Zeilenkommentare `//`, BOM entfernen, CRLF/LF, Schlüssel ohne Groß-/Kleinschreibung, Grenze für Rekursionstiefe (z. B. 32) und Dateigröße (z. B. 1 MB) [A: Werte]. Bei Verstoß: Datei defekt, nie Panic.
  - Der Parser liefert nur die angefragten Schlüssel; Werte anderer Schlüssel (insbesondere `LastOwner`) werden weder gespeichert noch geloggt.
  - Ausweichoption: `keyvalues-parser` (Lizenz und Reife passen), falls der eigene Parser die Fixture-Tests nicht hält. Ein Wechsel betrifft nur das Modul `vdf`.
- **Scan-Semantik:**
  - `detect`: `HKCU\Software\Valve\Steam\SteamPath` fehlt oder Ordner fehlt → `NotInstalled`. Den Pfad normalisieren (`/` → `\`); Pfadvergleiche ohne Groß-/Kleinschreibung. Die Registry-Abfrage ist injizierbar (`Option<PathBuf>`), damit Tests ohne Registry laufen.
  - `libraryfolders.vdf` fehlt oder ist defekt → **Scan-Fehler** (`error{LIBRARYFOLDERS_MISSING}` bzw. `error{LIBRARYFOLDERS_INVALID}`), also keine Zustandsänderung. **Kein** Rückfall auf „nur Steam-Root“, sonst würden alle Spiele anderer Bibliotheken fälschlich `removed`.
  - Altes Format: numerische Schlüssel mit String-Wert sind Bibliothekspfade, der Steam-Root ist implizit enthalten.
  - Bibliothek gelistet, aber `steamapps` nicht erreichbar → Eintrag in `unavailable_roots`.
  - Manifest: `appid` muss dem Dateinamen `appmanifest_<appid>.acf` entsprechen; Pflichtfelder `appid`, `name`, `installdir`. Sonst defekt → appid aus dem Dateinamen in `unreadable_ids`, protokolliert.
  - `StateFlags & 4` (FullyInstalled, also auch 6) → Listing; sonst appid in `unreadable_ids` [A: Bitbedeutung aus öffentlichen Quellen].
  - Installationsordner `steamapps\common\<installdir>` fehlt → `missing` (ADR-0004).
  - `LastPlayed` → `platform_last_played_at` nach ADR-0004.
- **Klassifizierung technischer Komponenten** (umgestellt 2026-12-08 nach Entscheidung C des PV; ersetzt die zuvor hier beschriebene Ausschlussliste):
  - Der Steam-Adapter **filtert nicht**. Jedes Listing im Snapshot trägt `classification` (`game`/`technical`, ADR-0004). Das ist die **automatische** Klassifizierung; die manuelle (`classification_override`) kennt der Adapter nicht, und `reconcile` überschreibt sie nie (PV-Entscheidung O-TC3).
  - `technical` ergibt sich im MVP nur aus einer statischen Liste bekannter appids im Adapter, Startwert `228980` (Steamworks Common Redistributables). Ohne `appinfo.vdf` (ausgeschlossen) gibt es keine Typinformation.
  - Die Liste liegt als Konstante im Adapter; Erweiterungen erfolgen per Review (Quelle z. B. Befund aus S2 oder Nutzermeldung).
  - **Nur explizite Merkmale** (PV-Entscheidung O-TC4, 2026-12-08): bekannte IDs oder ein Feld, das die Quelle selbst liefert. **Keine** Einstufung nach Namensmustern. Das gilt auch für den Epic-Adapter: Ein Typfeld im Manifest darf nur genutzt werden, wenn der Epic-Teil von S4 es nachweist.
  - Anzeige, Filter und Einstellung regelt ADR-0004 („Technische Komponenten“).
- **Testbasis T1:** Die Fixtures aus `spikes/s4-steam-fixtures/fixtures/` (11 Fälle) und `expected.json` werden 1:1 als Adaptertests übernommen; Token `{{FIXTURE_ROOT}}` wird wie in `check_fixtures.py::materialize` ersetzt. `expected.json` entspricht der Semantik oben, **mit einer Anpassung:** Der Fall `field_variants` muss `228980` als Listing mit `classification: "technical"` erwarten statt es auszulassen; alle übrigen Listings erhalten `classification: "game"`. Für ADR-0004 (Zustand nach Reconcile, Filterregel) kommen Reconcile- und Abfragetests dazu.
- `librarycache` (nicht T1, R2 offen): Hochformat `library_600x900*` vor `<sha1>/library_capsule*`, flache und Hash-Ordner gleichermaßen durchsuchen, Sprachvarianten als Fallback, `assetcache.vdf` ignorieren (ADR-0010).

## Konsequenzen
- Die Adapter sind reine Funktionen von Dateien auf einen Snapshot, testbar mit Fixture-Ordnern.
- Formatänderungen betreffen genau ein Modul und zeigen sich als Adapter-Status.
- Ein hängender Scan kostet höchstens einen eigenen Thread, bis er endet. Er blockiert weder die App noch andere Adapter.
- ~~Release-Builds ohne Epic sind ein bewusster, CI-gesicherter Zustand bis R2.~~ Gegenstandslos seit 2026-12-10 (ADR-0013).

## Offene Nachweise
- ~~S4: `LastPlayed` in `appmanifest`~~ → nachgewiesen 2026-12-08 (ADR-0004).
- S4 (Epic-Teil, offen): Feldvarianten der Epic-Manifeste, Format der `external_id`, explizite Felder zur Klassifizierung von DLC/Tools/Engine (nur explizite Merkmale, O-TC4; nicht filtern, sondern klassifizieren).
- Nicht-ASCII in Steam-**Pfaden** ist nur synthetisch geprüft (lokal 0 Fälle).

## Offene Entscheidungen (Projektverantwortlicher)
- ~~Nicht-Spiele ausblenden~~ → entschieden 2026-12-08 (Entscheidung C): standardmäßig ausblenden, nichts löschen oder ausschließen, Einstellung zum Einblenden (ADR-0004).
- ~~Weitere Klassifizierungskriterien neben der ID-Liste~~ → entschieden 2026-12-08 (O-TC4): nur explizite, bekannte Merkmale und IDs, keine Namensmuster (ADR-0004).
