# T1 „Walking Skeleton Steam“: Prüfplan

- Rolle: QA Engineer · Stand: 2026-12-08 · Basis: master `1f3d7c8`
- Maßstab: `docs/adr/README.md`, „T1: Aufteilung und Akzeptanzkriterien“. Es gilt der Wortlaut plus Präzisierung, bei Widerspruch die Präzisierung.
- Ergänzt um die Entscheidungen F1–F5 (Abschnitt 6). Sie gehen dem Wortlaut älterer Dokumente vor.
- Status aller Prüfungen: **NOT RUN** (T1a und T1b liegen noch nicht vor).
- Vorab geprüft (Ausgangsbasis): `python -I spikes/s4-steam-fixtures/check_fixtures.py` → 11 × PASS, `ANONYMIZATION PASS`, Exit 0.

Befehle laufen im Repo-Wurzelverzeichnis in Git Bash. Namen mit `<…>` stehen erst mit der Lieferung fest und werden im Bericht durch den tatsächlichen Wert ersetzt (Testnamen, Paketmanager, Skripte, Exe-Pfad).

## 1. Regeln

- **Testdaten nur aus den S4-Fixtures**, kopiert in ein Temp-Verzeichnis (Token `{{FIXTURE_ROOT}}` wie in `check_fixtures.py::materialize`). Veränderte Fälle (Manifest entfernen, Bibliothek umbenennen) nur an der Kopie.
- **Die echte Steam-Installation und die Registry werden nie geändert.** AK5 und AK9 lesen sie beim PV nur.
- **Keine automatisierten GUI-Tests, keine simulierten Eingaben.** `titlebar-probe.ps1` bleibt ausgeschlossen. Fensterzeit und Sichtprüfung macht der PV.
- QA ändert nichts in `crates/`, `src-tauri/`, `frontend/`. Fehler gehen mit Reproduktion an den zuständigen Entwickler.
- Ergebnisse: PASS / FAIL / BLOCKED / NOT RUN. Behoben erst nach erneutem Lauf.
- Berichte enthalten keine Spieltitel, SteamIDs oder Nutzerpfade des PV, nur Anzahlen.

## 2. Gemeinsame Prüfung von T1a und T1b

master wird nicht verändert. **Gemergt wird erst nach Anweisung des Coordinators**, nur auf `Joe/QA-Engineer`.

1. Je Teil vorab, ohne Merge: Lieferstand notieren und Schreibbereich prüfen.
   ```
   git rev-parse Joe/core-developer Joe/frontend-dev master
   git diff --name-only master...Joe/core-developer
   git diff --name-only master...Joe/frontend-dev
   ```
   Erwartet: T1a nur `Cargo.toml`, `Cargo.lock`, `crates/`, `src-tauri/`, `scripts/`, `rust-toolchain.toml`, `.gitignore` (Wurzel), generierte Typen; T1b nur `frontend/` ohne `shared/ipc/generated/`. Alles andere wird als Finding gemeldet.
2. Nach Anweisung, bei sauberem `git status`: `git rev-parse HEAD` notieren, dann `git merge --no-ff Joe/core-developer`, dann `git merge --no-ff Joe/frontend-dev`.
3. Bei einem Konflikt: `git merge --abort`, Meldung an den Coordinator. QA löst keine Konflikte.
4. Prüfungen aus Abschnitt 3 auf dem integrierten Stand ausführen; geprüfte SHAs im Bericht nennen. Nach Nachbesserungen erneut mergen und die betroffenen AK sowie AK1, AK6, AK8 wiederholen.
5. **Achtung:** Danach enthält `Joe/QA-Engineer` ungeprüften Rollencode. Der Branch darf nicht nach master gemergt werden; nur die Commits unter `docs/qa/` werden übernommen (cherry-pick), sonst wird das Code-Review umgangen.

Vorbereitung des integrierten Stands (braucht einmalig Netz):
```
cargo fetch --locked
(cd frontend && npm ci)          # bzw. pnpm install --frozen-lockfile
```

Zusätzlich vor AK1: Wurden die Fixtures kopiert, müssen sie bytegleich zu `spikes/s4-steam-fixtures/fixtures/` sein (`diff -r`), und `git check-attr text -- <Pfad einer kopierten .acf>` muss `unset` liefern. Auf diesem Rechner ist `core.autocrlf=true`; ohne `-text` gehen die CRLF/BOM-Fälle nach einem Checkout verloren.

## 3. Prüfschritte je AK

### AK1: Core-Tests ohne Tauri und ohne Steam (QA, automatisiert)
**Befehle**
```
cargo test -p ichi-core --locked -- --list
cargo test -p ichi-core --locked
grep -rniE "winreg|windows_registry|windows-registry|CurrentVersion|Valve" crates/ichi-core
grep -rn "#\[ignore" crates/ichi-core
```
**Erwartet**
- Exit 0, `0 failed`, `0 ignored`, Testanzahl > 0.
- Alle 11 S4-Fälle sind durch Tests abgedeckt: `normal`, `two_libraries`, `broken_acf`, `missing_libraryfolders`, `steam_not_installed`, `steam_path_dangling`, `unicode_and_spaces`, `non_c_drive_parse_only`, `stale_library`, `legacy_libraryfolders`, `field_variants`.
- `broken_acf`: 1010–1013 in `unreadable_ids`, kein neues Listing, bestehendes Listing unverändert.
- `missing_libraryfolders` → `LIBRARYFOLDERS_MISSING`, defekte Datei → `LIBRARYFOLDERS_INVALID` (eigener Test nötig, kein Fixture vorhanden); kein Rückfall auf den Steam-Root, keine Zustandsänderung.
- `steam_not_installed`, `steam_path_dangling` → `NotInstalled`, kein Fehler.
- Bis zum `AdapterStatus` (F2): `steam_not_installed` → `state = not_installed`, `errorCode = null`; `missing_libraryfolders` → `state = error`, `errorCode = LIBRARYFOLDERS_MISSING`; erfolgreicher Scan → `ok`, `errorCode = null`, `lastSuccessAt` gesetzt. Ein fehlgeschlagener Scan ändert `lastSuccessAt` nicht; nach dem Scan ist `scanning = false`.
- `field_variants`: `228980` ist Listing mit `classification = technical`, alle anderen `game`; 1030/1031 in `unreadable_ids`.
- Reconcile-Tests „Abwesenheit belegt“ (siehe AK3) und Invariante manuelle Klassifizierung in drei Fällen: Override `game` auf `228980`, Override `technical` auf einem Spiel, Override `NULL`; nach Re-Scan jeweils unverändert.
- Parser-Grenzen aus ADR-0006 (Größe, Tiefe) enden als „defekt“, nie als Panic. `LastPlayed = 0` → `null`. `LastOwner` wird nicht übernommen.
- Kein Test liest die echte Registry (Steam-Pfad wird injiziert). Registry-Zugriff nur im Produktionspfad von `detect`.

**Zusatz:** QA liest die Testassertions gegen `expected.json`; ein grüner Lauf allein zählt nicht. Jede Abweichung der übernommenen Erwartungen außer der `228980`-Anpassung ist ein Finding.
**Nachweis:** Testliste, Zeile(n) `test result: …`, Tabelle Fixture → Testname, grep-Ausgaben.

### AK2: Zweiter Scan ohne neue Datensätze (QA, automatisiert)
**Befehl:** `cargo test -p ichi-core --locked <name_rescan_test> -- --exact --nocapture` und Lesen des Tests.
**Erwartet:** Nach zweimaligem Scan + Reconcile desselben Fixtures sind die Zeilenzahlen von `game`, `edition`, `platform_listing`, `installation` gleich; je Listing bleiben `gameId`, `classification`, `classification_override` gleich. Der Test muss genau diese Werte vergleichen (nicht nur `library_list().len()`). Abgedeckt mindestens für `two_libraries` und `field_variants`.
**Nachweis:** Testausgabe und Fundstelle der Assertions (`Datei:Zeile`).

### AK3: `removed` / `missing` / unverändert (QA, automatisiert)
**Befehl:** `cargo test -p ichi-core --locked <filter_reconcile>` und Lesen der Tests.
**Erwartet** (gilt statt des Wortlauts „wird `missing`“):

| Lage nach vorherigem erfolgreichem Scan | Ergebnis |
|---|---|
| erreichbare Bibliothek, Manifest entfernt | `removed`, Datensätze bleiben |
| Bibliothek in `libraryfolders.vdf` entfernt | `removed` |
| gelistete Bibliothek nicht erreichbar (`stale_library`) | `missing` |
| Manifest vorhanden, Installationsordner fehlt (`field_variants` 1034) | `missing` |
| Manifest defekt oder nicht vollständig installiert (`broken_acf`) | keine Änderung |
| `unattributed_errors = true` (synthetischer Snapshot) | kein `removed` |
| Scan-Fehler (`LIBRARYFOLDERS_MISSING`/`_INVALID`) | keine Änderung |
| `detect` = `NotInstalled` oder `Error` | kein Scan, keine Änderung |
| danach wieder vorhanden bzw. neu installiert | `installed`, **gleiche** `gameId` |

Außerdem: `removed`-Einträge fehlen in `library_list`; Pfadvergleiche ignorieren Groß-/Kleinschreibung und `/` gegen `\`; nirgends hartes Löschen (`grep -rniE "DELETE FROM" crates/ichi-core`: keine Treffer auf diese vier Tabellen).
**Nachweis:** Tabelle Zeile → Testname → Ergebnis. Eine Zeile ohne Test ist ein Finding.

### AK4: Migration und Backup (QA, automatisiert)
**Befehl:** `cargo test -p ichi-core --locked <filter_migration>` und Lesen der Tests.
**Erwartet**
- Leere DB: Migration 0001 läuft einmal, `user_version = 1`; zweites Öffnen migriert nicht erneut; kein Backup für die leere DB.
- Schema 0001: `game`, `edition`, `platform_listing`, `installation`, `adapter_status`; `platform_listing` mit `platform_last_played_at`, `classification` (NOT NULL, Default `game`, CHECK), `classification_override` (nullable, CHECK). Keine Tabelle `setting`.
- Nicht leere DB + nur im Test vorhandene Zusatzmigration: Backup per `VACUUM INTO` in `backup/ichi-v<alt>-<zeitstempel>.db`; das Backup lässt sich öffnen, hat die alte Version und die Daten (auch aus dem WAL).
- Backup schlägt fehl → keine Migration, DB unverändert, Nur-Lese-Modus.
- Höchstens 3 Backups; die ältesten fallen weg.
- `user_version` größer als unterstützt → nur lesend, keine Änderung.
- Tests nutzen Temp-Verzeichnisse, nie `%APPDATA%\com.ichi.gaminghub`.

**Nur-Lese-Modus sichtbar (F3)**
- `app_status()` liefert normal `{dbReadOnly: false, dbReadOnlyReason: null}`, bei fehlgeschlagenem Backup `true` / `BACKUP_FAILED`, bei neuerer DB `true` / `DB_NEWER_VERSION` (Tests: `cargo test -p ichi-core --locked` bzw. `-p ichi-app --locked`).
- Im Nur-Lese-Modus schreibt auch der Start-Scan nichts in die DB.
- Frontend-Komponententest mit gemocktem `app_status` (`(cd frontend && npm test)`): Banner bei beiden Gründen, kein Banner bei `false`.

**Nachweis:** Testausgabe, Tabelle Punkt → Testname.

### AK5: Anzeige unter Windows 11 (PV manuell; QA automatisiert vorab)
**QA vorab** (Befehle: `(cd frontend && npm test)` und `npx tsc --noEmit -p frontend`)
- Selektor in `frontend/src/shared/library/` mit Tests: technische Einträge und `hidden` bei Standard aus; Zähler zählt nur Sichtbare; keine andere Komponente filtert selbst (`grep -rnE "isTechnical|\.hidden" frontend/src --include=*.ts --include=*.tsx`).
- Komponententests mit gemocktem Status (jsdom, keine Eingabesimulation):
  - Liste mit Titel und Plattform.
  - `not_installed` ohne Spiele → Leerzustand ES-3; nur technische Komponenten → ES-3. ES-3 nur mit Text, **ohne Buttons** (insbesondere ohne [Technische Komponenten anzeigen]); kein Text nennt Epic.
  - `error` (auch `LIBRARYFOLDERS_MISSING`/`_INVALID`) → Fehlerbanner **ohne Aktionen**, kein modaler Dialog; zuletzt bekannte Spiele bleiben sichtbar. Bis der CD eigene Texte liefert: „Unbekannter Fehler ({code}).“
  - `adapter_status_changed` und `library_changed` führen zum erneuten Abruf.
- Der Scan läuft nur beim App-Start und kann vor dem Abonnieren der Events fertig sein: Die UI muss nach dem Abonnieren `adapter_status_list` und `library_list` abrufen. Test bzw. Codestelle nachweisen, sonst Finding.
- Core/App: Scan wird beim Start ohne Nutzeraktion ausgelöst, `adapter_status_changed{platform}` wird gesendet, kein Rescan-Command (`grep -rniE "rescan|fn .*scan" src-tauri/src`).
- Release-Build: `<Build-Befehl aus T1a/T1b>`, laut S3 `cargo build --release --locked --features custom-protocol` nach dem Frontend-Build.

**PV (Schritt M5)** auf dem von QA genannten Commit und Exe-Pfad
1. Vorher notieren, ob `%APPDATA%\com.ichi.gaminghub` existiert (Erststart ja/nein). Nichts löschen.
2. Bildschirmaufnahme starten (Snipping Tool) oder Stoppuhr bereithalten.
3. Exe per Doppelklick im Explorer starten. Zeit von „Fenster sichtbar“ bis „Spieleliste sichtbar“ messen.
4. App schließen, noch zweimal starten und messen.
5. Sichtprüfung: Titel und Plattform je Eintrag; „Steamworks Common Redistributables“ fehlt; Anzahl passt zu den installierten Spielen in Steam; Liste scrollt, Fenster lässt sich verschieben, vergrößern, schließen.

**Erwartet:** jeder Lauf ≤ 3 s, auch der erste mit leerer DB; Punkte aus 5 erfüllt; weder Fehler- noch Nur-Lese-Banner; nach dem Schließen kein ICHI-Prozess im Task-Manager.
**Nachweis:** PV meldet drei Zeiten, Anzahl, Ja/Nein je Punkt aus 5, bei Abweichung einen Screenshot.

**Zustände „ohne Steam“ und „Adapterfehler“ (F2):** Der automatisierte Nachweis in zwei Teilen genügt: Core-Fixtures bis zum `AdapterStatus` (AK1) und die Komponententests oben. Keine Sichtprüfung durch den PV, kein Debug-Pfad-Override; taucht ein Override auf, ist das ein Scope-Finding.

### AK6: Generierte TS-Typen und Veraltet-Check (QA, automatisiert)
**Befehle** (integrierter Stand, sauberer Baum). Der Check ist das lokale Skript aus T1a (Export per `cargo test --locked`, `git diff --exit-code`, `tsc --noEmit`); ohne Remote gibt es keine CI, QA führt es aus. Die übrigen Zeilen sind QA-Zusatzprüfungen.
```
pwsh scripts/check-ipc-types.ps1; echo "exit=$?"
pwsh scripts/check-forbidden-apis.ps1; echo "exit=$?"              # ADR-0001 / R-05, siehe unten
pwsh scripts/check-forbidden-apis.ps1 -SelfTest; echo "exit=$?"
cargo test -p ichi-app --locked export_bindings
git diff --exit-code -- frontend/src/shared/ipc/generated
git status --porcelain -- frontend/src/shared/ipc/generated     # git diff übersieht neue Dateien
npx tsc --noEmit -p frontend
grep -nE "tauri-specta|specta|specta-typescript|^tauri|tauri-build|single-instance" src-tauri/Cargo.toml
grep -n "@tauri-apps/api" frontend/package.json
grep -rnE "\b(u64|i64|usize|isize|u128|i128)\b|serde_json::Value|flatten" src-tauri/src/ipc
grep -n channel rust-toolchain.toml; git ls-files Cargo.lock frontend/package-lock.json
```
**Negativprobe** (Check muss rot werden), in einem Wegwerf-Klon im Scratchpad: eine Zeile an die generierte Datei anhängen, `git add` (Index = „veralteter eingecheckter Stand“), dann das Skript aus `scripts/` ausführen → Exit ≠ 0.

**Verbotene APIs (ADR-0001 / R-05):** `scripts/check-forbidden-apis.ps1` (PowerShell 7) sucht im Quellcode nach Kill-, Fokus- und Eingabe-APIs und muss Exit 0 melden; `-SelfTest` muss `OK` melden. Ein fehlender Suchordner oder null gescannte Dateien sind ein Fehler (Exit 1). Das Skript erkennt zur Laufzeit zusammengesetzte Namen nicht; das bleibt Sache des Reviews.

**Erwartet:** Skript auf sauberem Stand Exit 0, Verbotene-APIs-Check Exit 0, `-SelfTest` `OK`, Export grün, Diff und Status leer, `tsc` Exit 0, Negativprobe Exit ≠ 0. Pins exakt (`tauri-specta =2.0.0-rc.29`, `specta =2.0.0-rc.28`, `specta-typescript =0.0.15`, `tauri =2.13.0`, `tauri-build =2.8.0`, `tauri-plugin-single-instance =2.5.5`, `@tauri-apps/api` `2.13.0`), Toolchain 1.97.0, Lockfiles eingecheckt, keine 64-Bit-Integer in DTOs. `shared/ipc/` re-exportiert die `*_Serialize`-Typen; Komponenten importieren nicht direkt aus `generated/`. `library_list`-DTO enthält `isTechnical` und `hidden`. Generiert sind außerdem `adapter_status_list() -> AdapterStatusDto[]` mit `platform`, `state` (`ok`/`not_installed`/`error`), `errorCode | null`, `scanning`, `lastSuccessAt | null`; `app_status()` mit `dbReadOnly`, `dbReadOnlyReason` (`BACKUP_FAILED`/`DB_NEWER_VERSION`/`null`); die Events `library_changed` und `adapter_status_changed`.
**Nachweis:** Exit-Codes und Ausgabe-Auszüge, inklusive Negativprobe.

### AK7: Nur `core:default` und App-Commands (QA, automatisiert)
**Befehle**
```
cat src-tauri/capabilities/*.json
grep -nE "capabilities|permissions|withGlobalTauri|csp|useHttpsScheme" src-tauri/tauri.conf.json
cargo tree -p ichi-app --locked --target x86_64-pc-windows-msvc --prefix none | grep -E "^tauri-plugin-" | sort -u
grep -nE "@tauri-apps/plugin-|tauri-plugin-" frontend/package.json
```
**Erwartet:** Berechtigungen nur `core:default` und App-Commands; App-Commands sind in T1 genau `library_list`, `adapter_status_list`, `app_status` (keine Fensterrechte in T1, kein `fs`, `shell`, `sql`, `http`, `opener`); als Plugin höchstens `tauri-plugin-single-instance`; keine `@tauri-apps/plugin-*`-Pakete.
**Zusatz (ADR-0011/0001, kein eigenes AK):** CSP `default-src 'self'; img-src 'self' ichi-img: http://ichi-img.localhost; connect-src ipc: http://ipc.localhost`; `useHttpsScheme` nicht gesetzt; Single-Instance als erstes Plugin registriert.
**Nachweis:** Dateiinhalt bzw. Befehlsausgaben.

### AK8: Core ohne Tauri (QA, automatisiert)
**Befehl**
```
cargo tree -p ichi-core --locked --all-features --target all > tree.txt; echo "cargo=$?"
grep -ci tauri tree.txt
```
(`tree.txt` ins Scratchpad.) **Erwartet:** `cargo=0`, Baum enthält `ichi-core`, Treffer `0`.
**Nachweis:** Exit-Code, Zeilenzahl, Trefferzahl.

### AK9: Start ohne Netzwerk (QA vorab; PV manuell)
**QA vorab**
```
cargo tree -p ichi-app --locked --target x86_64-pc-windows-msvc -e normal --prefix none | grep -E "^(reqwest|hyper|ureq|curl) "
grep -rnE "https?://" frontend/src frontend/index.html src-tauri/src crates
```
Erwartet: kein HTTP-Client (jeder Treffer wird mit `cargo tree -i` begründet), keine Remote-URL außer den lokalen `*.localhost`-Origins und Namensraum-/Kommentar-Links.

**PV (Schritt M9)**, mit dem Build aus M5
1. App schließen. Netzwerk vollständig trennen (Flugzeugmodus bzw. LAN-Kabel und WLAN aus). Agenten-Sitzungen verlieren dabei die Verbindung; Zeitpunkt vorher mit dem Coordinator abstimmen.
2. Exe aus dem Explorer starten, 30 s warten, scrollen, schließen.
3. Netzwerk wieder verbinden.

**Erwartet:** Fenster und Spieleliste wie online, keine Fehlermeldung, kein Absturz, kein Hänger.
**Nachweis:** PV meldet Ja/Nein, Anzahl der Einträge, ggf. Screenshot; QA ergänzt den Log-Auszug aus `app_log_dir` ohne Titel und Pfade (keine ERROR-Zeilen).

## 4. Manuelle Schritte für den PV (Zusammenfassung)

| Schritt | AK | Inhalt |
|---|---|---|
| M5 | 5 | Release-Exe dreimal starten, Zeit ≤ 3 s messen, Sichtprüfung der Liste und Bedienbarkeit |
| M9 | 9 | Netzwerk trennen, Exe starten, Liste und Fehlerfreiheit prüfen |

M1 (Single Instance, Vordergrund) ist kein T1-AK und blockiert T1 nicht; er lässt sich beim selben Build miterledigen.

## 5. Nicht Teil von T1 (wird nicht geprüft)

Epic, `librarycache`/Artwork, Overrides, SteamGridDB, eigene Titelleiste, Launch und Sessions (auch `LAUNCH_NOT_SUPPORTED`), `game_set_classification` und Korrektur-UI, Fullscreen, Tabelle `setting`, Controller, lokale Spiele, Rescan-Command, Aktionen am Fehlerbanner ([Erneut versuchen], [Details], [Quellen prüfen]), Buttons in ES-3, Debug-Pfad-Override. `classification_override` wird nur gelesen (Test setzt sie direkt in der DB).

Taucht davon etwas in der Lieferung auf, wird es als Scope-Finding gemeldet. Keine Controller-Livetests, da T1 keine Steuerung enthält. Ebenfalls nicht abgedeckt: Scan-Timeout und Panic-Isolation (ADR-0006) gehören zu keinem AK; QA meldet, ob Tests dafür vorhanden sind, ohne die Abnahme daran zu binden. `LastPlayed`-Semantik klärt S2.

## 6. Entscheidungen zu F1–F5 (vom Coordinator übermittelt)

| Nr. | Entscheidung |
|---|---|
| F1 | `adapter_status_list()` und Event `adapter_status_changed{platform}` gehören zu T1a. Scan nur beim App-Start, kein Rescan-Command. |
| F2 | „Ohne Steam“ und „Adapterfehler“: automatisierter Nachweis (Core-Fixtures bis `AdapterStatus`, Komponententests mit gemocktem Status). Kein Debug-Pfad-Override. PV prüft nur M5 und M9. |
| F3 | `app_status()` mit `dbReadOnly`, `dbReadOnlyReason` und ein einfacher Banner im Frontend gehören zu T1. |
| F4 | AK6-Check ist ein lokales Skript unter `scripts/` (T1a); QA führt es aus. `rust-toolchain.toml` und `.gitignore` der Wurzel gehören zu T1a. |
| F5 | ES-3 nur mit Text, Fehlerbanner ohne Aktionen. Texte für `LIBRARYFOLDERS_*` ergänzt der CD; bis dahin gilt „sonstige“. |

Noch offen: Die ADR-README bildet diese Entscheidungen noch nicht ab (Stand `1f3d7c8`); der Code Reviewer sollte denselben Maßstab bekommen.

## 7. Abschlussbericht

`docs/qa/T1-bericht.md` im Ausgabeformat des Rollenprofils: QA-Status, geprüfte SHAs, Tabelle Prüfung/Befehl/Ergebnis/Evidenz, Findings mit ID und Schweregrad, nicht geprüfte Bereiche, Empfehlung. Danach reviewt der Code Reviewer.
