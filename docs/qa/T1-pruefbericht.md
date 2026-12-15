# T1 „Walking Skeleton Steam“: Prüfbericht

- Rolle: QA Engineer · Stand: 2026-12-08 · Plan: `docs/qa/T1-pruefplan.md`
- Windows 11 Pro 10.0.26200 · rustc/cargo 1.97.0 · Node v25.8.0

## QA-Status: PARTIAL (automatisiert PASS, M5/M9 beim PV offen)

Zweiter Nachtest vom 2026-12-08: die Review-Befunde **R-01 und R-02 sind behoben** (erneut geprüft), die volle Regression ist grün. B-01 und B-02 bleiben behoben, B-10 (Minor) ist weiter offen. Offen sind M5 und M9.

Verlauf: erste Prüfung (`968e44d`) FAIL wegen B-01; erster Nachtest (`d9a9009`) PARTIAL.

## Geprüfter Stand

| Was | Commit |
|---|---|
| master (unverändert) | `1f3d7c84b1a6c21ec749a663cb22bbb3da97247c` |
| `Joe/core-developer` | `eb30946e9eb752fad3ba1d3bedaf255278851df7` |
| `Joe/frontend-dev` | `8bee09f3a6a1feb39e64ed84f4b2803d5b116133` |
| Merge 1 auf `Joe/QA-Engineer` (T1a) | `2b1fea1b90c702f69e3dce741725f439e3e01a36` |
| Merge 2 auf `Joe/QA-Engineer` (T1b), Stand der ersten Prüfung | `968e44d31d260f03f82cc057f5ef08b1b105faed` |
| Fix B-01/B-02 auf `Joe/core-developer` | `98d992eb8ff92ea2958eb66552b9865a8138b564` |
| Merge 3 auf `Joe/QA-Engineer` (erster Nachtest) | `d9a9009f2aaf443869c19110d86fb0fe6932ce60` |
| Fix R-01/R-02 auf `Joe/core-developer` | `f50885a0e50c229c7cff4593abc91cac7c163ed5` |
| Merge 4 auf `Joe/QA-Engineer`, **aktueller geprüfter Stand** | `667aa15909d40611277f20b3a971f8fc58bf9eac` |

Alle Merges ohne Konflikt. `Joe/QA-Engineer` darf nicht nach master gemergt werden. Schreibbereiche eingehalten; zusätzlich hat T1a eine `.gitattributes` im Wurzelverzeichnis angelegt (nötig für die Fixtures).

## Ergebnis je AK

| AK | Status | Kurz |
|---|---|---|
| 1 | **PASS** | Core-Tests grün, 11 Fixtures, ohne Registry |
| 2 | **PASS** | zweiter Scan ohne neue Datensätze |
| 3 | **PASS** | `removed`/`missing`/unverändert nach Präzisierung |
| 4 | **PASS** | Migration, Backup, Nur-Lese-Modus |
| 5 | **MANUELL beim PV** (M5) | automatisierter Anteil PASS |
| 6 | **PASS** | Check grün, Negativprobe rot |
| 7 | **PASS** | nur `core:default`, CSP nach ADR-0011 |
| 8 | **PASS** | kein `tauri` im Core |
| 9 | **MANUELL beim PV** (M9) | statischer Anteil PASS |

## Zweiter Nachtest auf `667aa15` (R-01, R-02)

| Prüfung | Ergebnis |
|---|---|
| `cargo test --workspace --locked` | Exit 0; `5` + `9` + `14` + `2` + `5` = 35 passed, `0 failed`, `0 ignored` |
| `scan_timeout_is_reported_and_late_result_discarded` | grün, zusätzlich 5 × wiederholt grün |
| `listing_error_never_removes` | grün |
| `cargo clippy … -D warnings`, `cargo fmt --all --check` | Exit 0 |
| `npm ci`, `npm test`, `npm run build` | Exit 0; `Tests 25 passed (25)` |
| `scripts/check-ipc-types.ps1` (mit `tsc`) | `up to date`, `tsc --noEmit: OK`, Exit 0; Bindings unverändert |
| `cargo tree -p ichi-core`, Plugins, HTTP-Clients, URLs | `tauri` 0; nur `single-instance`; 0; 0 |
| Capabilities, `tauri.conf.json`, Manifeste, Lockfiles, Frontend, Skript, Fixtures | seit `d9a9009` unverändert |

**R-01 (`SCAN_TIMEOUT` ohne Hinweis): behoben.** Der Test belegt nach dem Timeout zwei Status-Pushes, `error`/`SCAN_TIMEOUT`/`scanning=false`, den weiter gesperrten Parallelscan und ein verworfenes spätes Ergebnis. Die UI hat dafür einen Text (Komponententest „SCAN_TIMEOUT“). `scanning` bedeutet jetzt „ein Ergebnis wird noch erwartet“, nicht „der Thread läuft noch“; solange es nur den Startscan gibt, reicht das.

**R-02 (verschluckte Lesefehler → `removed`): behoben.** Eigene Reproduktion in einem Wegwerf-Klon mit Fixture `two_libraries` (nicht committet):

| Fehlerbild | Methode | Ergebnis |
|---|---|---|
| Fehler beim Auflisten, `1003` wirklich gelöscht | Fehlerinjektion in `scan_root` (nur im Klon) | `1001`, `1003`, `1004` bleiben `Installed` |
| nächster fehlerfreier Scan | ohne Injektion | `1003=Removed`, Rest `Installed` |
| Manifest exklusiv gesperrt | echte Sperre (`share_mode(0)`) | alle bleiben `Installed` |
| Verzeichnisliste verweigert | echte ACL (`icacls /deny`) auf dem Temp-Ordner | `1003`, `1004` → `Missing`, nicht `Removed` |

`listing_error_never_removes` prüft `manifest_ids` und `reconcile` getrennt, nicht die Verdrahtung in `scan_root`; die habe ich nur per Injektion geprüft (Testlücke, Minor, zu B-08). Ein echter Fehler mitten in der Verzeichnisauflistung (z. B. getrenntes Netzlaufwerk) ließ sich nicht erzeugen.

## Nachtest auf `d9a9009`

| Prüfung | Ergebnis |
|---|---|
| `cargo test --workspace --locked` | Exit 0; `4` + `9` + `13` + `2` + `5` = 33 passed, `0 failed`, `0 ignored` |
| `cargo clippy … -D warnings`, `cargo fmt --all --check` | Exit 0 |
| `npm ci`, `npm test`, `npm run build` | Exit 0; `Tests 25 passed (25)` |
| `scripts/check-ipc-types.ps1` (mit `tsc`) | `up to date`, `tsc --noEmit: OK`, Exit 0 |
| `cargo tree -p ichi-core` | `tauri`-Treffer `0` |
| Plugins, HTTP-Clients, URLs | nur `single-instance`; 0 Clients; 0 URLs |
| Capabilities, `tauri.conf.json`, Manifeste, Lockfiles, Fixtures | seit `968e44d` unverändert |
| Release-Build | Exit 0, Assets eingebettet |

Die AK6-Negativprobe wurde nicht wiederholt (Skript unverändert).

**B-01, eigene Reproduktion** (temporärer Test, nicht committet), je zwei Läufe auf leerer DB mit `1001` in beiden Bibliotheken:

| Ordner in Bibliothek 0 / 1 | Läufe | Listings / davon 1001 | Gewinner | Zustand | Status |
|---|---|---|---|---|---|
| ja / ja | `Ok(3)`, `Ok(0)` | 3 / 1 | Bibliothek 0 | `installed` | `ok` |
| ja / nein | `Ok(3)`, `Ok(0)` | 3 / 1 | Bibliothek 0 | `installed` | `ok` |
| nein / ja | `Ok(3)`, `Ok(0)` | 3 / 1 | Bibliothek 1 | `installed` | `ok` |
| nein / nein | `Ok(3)`, `Ok(0)` | 3 / 1 | Bibliothek 0 | `missing` | `ok` |

Entspricht der Vorgabe. Zusätzlich grün: `duplicate_appid_with_existing_record_keeps_game_id`, `reconcile_ignores_duplicate_ids_in_snapshot`. **Behoben.**

**B-02.** `failed_save_records_internal_error` und `status_after_startup_scan_is_never_ok_idle_without_success` (Erfolg, Adapterfehler, Speicherfehler, Speicher- und Statusfehler) sind grün. Codelesung `steam_status`: ohne gespeicherten Status und ohne laufenden Scan → `error`/`INTERNAL`; `ok` entsteht nur noch während des ersten Scans oder aus einer gespeicherten Erfolgszeile mit `lastSuccessAt`. Die Kombination `ok` + `scanning=false` + `lastSuccessAt=null` kann nicht mehr entstehen. In der UI führt `error` ohne Spiele zu „Spiele konnten nicht eingelesen werden“ (Komponententest „adapter error“). **Behoben**, Randfall siehe B-10.

## Ausgeführte Prüfungen und Evidenz (erste Prüfung, `968e44d`)

| Prüfung | Befehl / Methode | Ergebnis |
|---|---|---|
| Tests | `cargo test --workspace --locked` | Exit 0; 28 passed, `0 failed`, `0 ignored` |
| Lint, Format | `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check` | beide Exit 0 |
| Frontend | `npm ci`, `npm test`, `npm run build` | `Tests 25 passed (25)`, `✓ built`; `npm ci` mit Warnung `EBADENGINE` (Node 25.8.0) |
| IPC-Check | `pwsh -File scripts/check-ipc-types.ps1` (ohne `-SkipTsc`) | `up to date`, `tsc --noEmit: OK`, Exit 0 |
| Negativprobe | Wegwerf-Klon, Zeile an `bindings.ts` angehängt und `git add`, Skript | `generated IPC types are outdated …`, Exit 1 |
| Core-Baum | `cargo tree -p ichi-core --locked --all-features --target all` | Exit 0, 64 Zeilen, `tauri`-Treffer `0` |
| Release-Build | `npm run build`, dann `cargo build --release --locked -p ichi-app --features custom-protocol` | Exit 0 (`cargo tauri` ist nicht installiert) |
| Zusatztests | temporäre Tests in einem Wegwerf-Klon, nicht committet | siehe AK2, AK3, B-01, B-05 |

**AK1.** `all_s4_fixture_cases` prüft Titel, Pfad, Zustand, `LastPlayed`, Klassifizierung, `unreadable_ids`, `unavailable_roots` und fordert `cases == 11`. Kopierte Fixtures bytegleich zu S4 (`diff -r`: identical), `text: unset`. `expected.json` wurde gelesen: Abweichung zu S4 ist die `228980`-Anpassung (`technical`) plus `classification: game`. Tests nutzen `SteamAdapter::new(...)`; `from_registry` steht nur im Produktionspfad (`state.rs:21`). Parser: Größe, Tiefe, defekte Eingaben → Fehler; `LastOwner` wird verworfen (`keep_filter_drops_values`).

**AK2.** `second_scan_creates_no_records_and_keeps_ids` vergleicht Zeilenzahlen (`[3,3,3,3]`) und alle Listing-Zeilen inkl. IDs und Klassifizierung. QA-Zusatz: erneuter Scan für 9 Fixture-Fälle: `rescan unchanged` in allen.

**AK3.**

| Lage | Nachweis | Ergebnis |
|---|---|---|
| Manifest entfernt → `removed`, gleiche `gameId` nach Rückkehr | `reachable_library_without_manifest_removes_and_reinstall_keeps_game_id` | PASS |
| Bibliothek nicht erreichbar → `missing` und zurück | `unreachable_library_makes_missing_and_returns` | PASS |
| Installationsordner fehlt → `missing` | Fixture `field_variants` 1034 | PASS |
| defektes Manifest → keine Änderung | `defective_manifest_changes_nothing` | PASS |
| `LIBRARYFOLDERS_MISSING`/`_INVALID`, `NotInstalled` → keine Änderung, `lastSuccessAt` bleibt | `failed_scan_and_not_installed_change_nothing` | PASS |
| Timeout, Panic → keine Änderung | `timeout_and_panic_leave_library_unchanged` | PASS |
| Bibliothek aus `libraryfolders.vdf` entfernt → `removed` | nur QA-Zusatztest: `1003 Removed`, `1004 Removed`, `1001 Installed` | PASS (Test fehlt im Code) |
| `unattributed_errors` → kein `removed` | nur QA-Zusatztest: `changed=0` | PASS (Test fehlt im Code) |
| `detect = Error` | nur Codelesung (`run_scan`); Steam liefert den Fall nie | NOT RUN |

Manuelle Klassifizierung: `scan_never_overwrites_manual_classification` deckt alle drei Fälle ab. Kein `DELETE FROM` im Core.

**AK4.** `empty_db_migrates_exactly_once_without_backup`, `non_empty_db_is_backed_up_before_migration` (Backup `ichi-v1-…`, Version 1, Daten inklusive), `failed_backup_means_no_migration_and_read_only`, `newer_db_opens_read_only`, `keeps_at_most_three_backups`. Schema 0001 entspricht ADR-0005. Nur-Lese-Modus ohne Scan: `read_only_store_never_scans_and_is_not_scanning`. Banner ES-10: Komponententests für `BACKUP_FAILED`, `DB_NEWER_VERSION`, unbekannten Wert. Die Zuordnung in `app_status` selbst hat keinen Test (Codelesung: korrekt).

**AK5, automatisierter Anteil.** `startup_scan_status_sequence` (erst `scanning = true`, dann Erfolg bzw. `error` + Code). Komponententests: Liste mit Titel und Plattform, technische Einträge aus, `missing`-Hinweis, ES-3 (nicht installiert, nur technisch, keine Spiele), Adapterfehler mit Text und ohne Dialog, erneuter Abruf bei Events. Gefiltert wird nur in `shared/library/select.ts`; die UI lädt erst nach dem Abonnieren. ES-3 hat keine Buttons. Das Fehlerbanner hat nur „Schließen“ (laut Design schließbar). „Erneut versuchen“ erscheint nur, wenn der IPC-Abruf selbst scheitert, und löst keinen Scan aus.

**AK6.** Pins exakt (`tauri 2.13.0`, `tauri-build 2.8.0`, `single-instance 2.5.5`, `tauri-specta 2.0.0-rc.29`, `specta 2.0.0-rc.28`, `specta-typescript 0.0.15`, `@tauri-apps/api 2.13.0`), Toolchain 1.97.0, beide Lockfiles eingecheckt, keine 64-Bit-Integer in `src-tauri/src/ipc`, `generated/` wird nur in `shared/ipc/` importiert.

**AK7.** `capabilities/default.json`: `"permissions": ["core:default"]`. Einziges Plugin: `tauri-plugin-single-instance v2.5.5`. Keine `@tauri-apps/plugin-*`. `csp` wortgleich mit ADR-0011; `devCsp` (zusätzlich `style-src 'unsafe-inline'`, `ws://localhost:5173`) steht getrennt und gilt nur im Dev-Modus. `useHttpsScheme` und `withGlobalTauri` nicht gesetzt. Genau drei Commands.

**AK9, statischer Anteil.** Kein `reqwest`/`hyper`/`ureq`/`curl` im Windows-Baum, keine `http(s)://`-URL in den Quellen. Die Frontend-Assets sind in der Exe eingebettet. Die Zeichenkette `localhost:5173` steckt als Konfigurationswert (`devUrl`) in der Exe; mit `custom-protocol` wird sie nicht geladen (zur Laufzeit erst durch M5 bestätigt).

## Hinweise aus T1a

| Hinweis | Bewertung |
|---|---|
| Leere `libraryfolders.vdf` → `LIBRARYFOLDERS_INVALID` | **Korrekt** (ADR-0006: defekt → Scan-Fehler, keine Änderung). Randfall siehe B-05. |
| Store-Öffnungsfehler beendet die App ohne UI-Hinweis | **Befund B-03 (Major)** |
| Platzhalter-Icon als Binärdatei | **Akzeptabel für T1** (121 Byte, gültige 32×32-ICO); vor Release ersetzen (B-07) |
| Single-Instance-Callback | **PASS** (statisch): als erstes Plugin; nur `unminimize`, `show`, `set_focus`, nach 500 ms `is_focused` und `request_user_attention(Informational)`. Kein Treffer für verbotene Fokus-, Eingabe- oder Kill-APIs. |

## Findings

| ID | Schweregrad | Stand |
|---|---|---|
| B-01 | Critical | **behoben**, nachgetestet |
| B-02 | Major | **behoben**, nachgetestet (Randfall B-10) |
| B-03 | Major | Backlog, nicht T1 (Coordinator) |
| B-04 | Minor | Backlog, nicht T1 |
| B-05 | Minor | Backlog, nicht T1 |
| B-06 | Minor | offen, Lösung über Dokumentations-Folgecommits |
| B-07, B-09 | Cosmetic | offen |
| B-08 | Minor | teilweise: doppelte appid und Status nach Speicherfehler jetzt getestet; übrige Lücken offen |
| B-10 | Minor | neu, offen |

### B-10 · Minor · Doppelter Schreibfehler lässt den alten Status stehen
- **Voraussetzung:** Es gibt schon einen gespeicherten Status, und beim nächsten Start scheitern sowohl das Speichern der Bibliothek als auch das Schreiben des Status (z. B. Platte voll).
- **Reproduktion:** erfolgreicher Scan, danach Trigger, die Updates auf `installation` und `adapter_status` abweisen, erneuter `refresh`.
- **Erwartet:** `error`/`INTERNAL`.
- **Tatsächlich:** `scan=Err("full")`, gespeicherter Status weiter `ok` mit altem `lastSuccessAt`; die UI zeigt keinen Hinweis. Bibliothek und Daten bleiben unverändert.
- **Einordnung:** kein AK betroffen, kein Datenverlust, kein Dauer-Ladezustand. Behebbar, indem die App den Fehlschlag zusätzlich im Speicher merkt.

Die folgenden Beschreibungen B-01 bis B-09 sind der Stand der ersten Prüfung.

### B-01 · Critical · Core: dieselbe appid in zwei Bibliotheken lässt den ganzen Scan scheitern
- **Voraussetzung:** `appmanifest_<id>.acf` derselben appid liegt in zwei gelisteten Bibliotheken (z. B. Rest nach dem Verschieben eines Spiels), und die appid ist noch nicht in der DB.
- **Reproduktion:** Fixture `two_libraries` materialisieren, in `Other Drive/SteamLibrary/steamapps/` zusätzlich ein gültiges `appmanifest_1001.acf` anlegen, `library::refresh` auf leerer DB zweimal ausführen.
- **Erwartet:** Scan erfolgreich, ein Listing für 1001, übrige Spiele vorhanden.
- **Tatsächlich:** beide Läufe `Err("UNIQUE constraint failed: platform_listing.platform, platform_listing.external_id")`, `listings_in_db=0`, `adapter_status=None`.
- **Ursache (belegt durch Codelesung):** `reconcile` (`crates/ichi-core/src/library/mod.rs`) bildet `by_id` nur aus dem DB-Bestand; `scan_root` entfernt keine doppelten IDs. Der zweite Eintrag wird erneut eingefügt, die Transaktion rollt komplett zurück.
- **Folge:** Bei jedem Start derselbe Fehler; kein Spiel erscheint (Erststart) bzw. die Bibliothek wird nicht mehr aktualisiert.
- **Offen:** Welcher der beiden Ordner gewinnt, ist nicht festgelegt (Vorschlag: der mit vorhandenem Installationsordner). Ein Regressionstest fehlt.

### B-02 · Major · App/UI: Fehler beim Speichern des Scans wird verschluckt
- **Reproduktion:** B-01, oder jeder andere DB-Fehler während `refresh` (Platte voll, Sperre > 5 s).
- **Erwartet:** Adapter-Status `error`/`INTERNAL` und Hinweis in der UI.
- **Tatsächlich:** `startup_scan` (`src-tauri/src/state.rs`) verwirft den Fehler mit `unwrap_or_default()`. Ohne früheren Status meldet `adapter_status_list` dann `ok`, `scanning = false`, `lastSuccessAt = null`; `Empty` in `App.tsx` wertet das als „erster Scan steht aus“ und zeigt ohne Spiele dauerhaft „Quellen werden eingelesen …“. Mit früherem Status bleibt still der alte stehen.
- **Evidenz:** `adapter_status=None` aus B-01; Rest per Codelesung (App nicht gestartet).

### B-03 · Major · App: Store-Öffnungsfehler beendet ICHI still
- **Reproduktion (Hypothese, nicht ausgeführt):** `ichi.db` ist beschädigt oder keine SQLite-Datei.
- **Erwartet:** sichtbarer Hinweis; Daten bleiben unangetastet.
- **Tatsächlich laut Code:** `Store::open(...)?` in `setup` führt zu `expect("error while running ICHI")`. Mit `windows_subsystem = "windows"` sieht der Nutzer nichts; jeder weitere Start verhält sich gleich.
- Kein AK verlangt das Gegenteil. Coordinator entscheidet, ob das noch zu T1 gehört.

### B-04 · Minor · Es gibt keinerlei Logging
Weder `log` noch `tracing`. ADR-0006 verlangt, übersprungene Manifeste zu protokollieren; ADR-0001 sieht Logging beim Start vor. B-01 bis B-03 sind beim Nutzer dadurch nicht diagnostizierbar. Logging steht nicht in der T1a-Inhaltsliste: Zuordnung entscheiden.

### B-05 · Minor · Altes `libraryfolders`-Format ohne Zusatzbibliothek wird abgelehnt
`parse_libraryfolders` liefert für eine Datei nur mit `TimeNextStatsReport`/`ContentStatsID` `Err(ParseError)`; laut ADR-0006 ist der Steam-Root im alten Format implizit enthalten. Im Code als `shortcut:` dokumentiert; betrifft nur Clients vor 2021.

### B-06 · Minor · Texte beruhen auf nicht committeter Design-Fassung
ES-10 (§3.7) und die Texte für `LIBRARYFOLDERS_*` stehen nur uncommittet im Worktree `creative-director`. Die Frontend-Texte stimmen damit wortgleich überein, auf `Joe/QA-Engineer` und master fehlt die Grundlage. Der Code Reviewer braucht denselben Stand.

### B-07 · Cosmetic · Platzhalter-Icon
`src-tauri/icons/icon.ico` vor dem Release ersetzen.

### B-08 · Minor · Testlücken
Ohne Test im Code: Bibliothek aus der VDF entfernt, `unattributed_errors`, `detect = Error`, doppelte appid, `app_status`-Zuordnung, `not_installed` bis zum DTO. Der in ADR-0001 genannte Grep-Check auf Kill- und Fokus-APIs existiert nicht (QA hat manuell gegrept: keine Treffer).

### B-09 · Cosmetic · Lange Fixture-Pfade
Ein Klon in ein tiefes Verzeichnis scheitert ohne `core.longpaths=true` mit `Filename too long`.

## Release-Exe

`target\release\ichi.exe`
11 732 992 Byte · gebaut 2026-12-08 22:46 · SHA-256 `f764e0996a5e9971f3c94ae7adac251c03f6c04380f95e7c76fa9d4ca5a44a63` · Stand `667aa15`

Ersetzt alle früheren Exen. Die App wurde nicht gestartet. `%APPDATA%\com.ichi.gaminghub` und `%LOCALAPPDATA%\com.ichi.gaminghub` existierten nach dem Build nicht.

## Manuelle Schritte für den PV

Mit der oben genannten Exe. Bleibt die Anzeige bei „wird eingelesen“ oder erscheint „Spiele konnten nicht eingelesen werden“, bitte Screenshot und Text melden.

### M5 (AK5): Anzeige mit Steam
1. Prüfen, ob `%APPDATA%\com.ichi.gaminghub` existiert, und notieren (nein = echter Erststart). Nichts löschen.
2. Bildschirmaufnahme starten (Snipping Tool) oder Stoppuhr bereithalten.
3. Die Exe oben im Explorer per Doppelklick starten. Zeit von „Fenster sichtbar“ bis „Spieleliste sichtbar“ messen.
4. Fenster schließen, im Task-Manager prüfen, dass kein `ichi.exe` mehr läuft. Noch zweimal starten und messen.
5. Sichtprüfung: je Eintrag Titel und „Steam“; „Steamworks Common Redistributables“ fehlt; Überschrift „Alle Spiele · n“ passt zu den installierten Spielen in Steam; kein Fehler- oder Nur-Lese-Banner; Liste scrollt, Fenster lässt sich verschieben und vergrößern.

Erwartet: jeder Lauf ≤ 3 s. Zurückmelden: drei Zeiten, Anzahl n, Ja/Nein je Punkt, bei Abweichung ein Screenshot. Hinweis: Nur `228980` gilt als technisch; andere Werkzeuge erscheinen als Spiele (so vorgesehen).

### M9 (AK9): Start ohne Netzwerk
1. ICHI schließen. Flugzeugmodus an bzw. LAN-Kabel ziehen und WLAN aus (Agenten-Sitzungen verlieren die Verbindung).
2. Dieselbe Exe aus dem Explorer starten, 30 s warten, scrollen, schließen.
3. Netzwerk wieder verbinden.

Erwartet: Fenster und Liste wie in M5, keine Fehlermeldung, kein Absturz, kein Hänger. Zurückmelden: Ja/Nein, Anzahl n. Ein Log-Auszug entfällt (B-04).

Optional M1 (kein T1-AK): bei laufender, verdeckter bzw. minimierter App die Exe erneut doppelklicken; sie kommt nach vorn oder blinkt in der Taskleiste.

## Nicht geprüfte Bereiche
- Verhalten der laufenden App (nicht gestartet): Fenster, Zeit ≤ 3 s, Offline-Start, Single Instance, CSP zur Laufzeit, Events zwischen Rust und WebView.
- Echte Steam-Daten und Registry-Zugriff.
- Zustände „ohne Steam“/„Adapterfehler“ in der App (laut F2 nur automatisiert).
- Alles unter „Nicht Teil von T1“.

## Regressionseinschätzung
Die Fixes (B-01, B-02, R-01, R-02) berühren `scan_root`, `reconcile`, `refresh`, `steam_status` und die Bedeutung von `scanning`. AK1–AK3, die Statusfolge (AK5) und AK6 wurden erneut geprüft und sind grün.

## Empfehlung
M5 und M9 durch den PV mit der Exe oben. B-03 bis B-05 ins Backlog, B-06 mit den Dokumentations-Folgecommits schließen, B-10 und die Testlücke zu R-02 dem Core Developer zur Entscheidung (keine Blocker).
