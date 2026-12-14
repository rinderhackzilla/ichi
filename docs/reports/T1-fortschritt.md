# T1 „Walking Skeleton Steam“: Fortschrittsbericht

Freigabe des PV: 2026-12-08, wirksam ab der verifizierten Dokumentationsübernahme auf master (`1f3d7c8`). Der Umfang umfasst nur AK1–AK9 (`docs/adr/README.md`). Änderungen am Umfang brauchen eine Freigabe des PV.

## Stand 2026-12-08

| Teil | Rolle | Branch (Basis `1f3d7c8`) | Schreibbereich | Stand |
|---|---|---|---|---|
| T1a | Core Developer | Joe/core-developer | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `src-tauri/`, `scripts/`, `.gitignore`/`.gitattributes` im Wurzelverzeichnis, `frontend/src/shared/ipc/generated/` (nur der Generator) | gestartet |
| T1b | Frontend Developer | Joe/frontend-dev | `frontend/` ohne `generated/` | gestartet; arbeitet bis zum Vertrag gegen ein Mock |
| QA | QA Engineer | Joe/QA-Engineer | `docs/qa/` | Prüfplan AK1–AK9 in Arbeit |
| Review | Code Reviewer | – | – | nach QA |

**Abhängigkeit:** T1a meldet den Meilenstein „Vertrag generiert“ mit Commit-Hash. Der Coordinator gibt ihn an T1b weiter und legt fest, wie T1b ihn übernimmt.

**Git:**
- Commits nur auf dem eigenen Rollen-Branch und nur im eigenen Schreibbereich.
- Merge von T1 nach master erst nach QA, Code Review und Freigabe des PV.
- Kein Push.

**Sperren:**
- Keine automatisierten GUI-Tests und keine simulierten Eingaben.
- `titlebar-probe.ps1` ist ausgeschlossen.
- S1, S2 und Epic-S4 laufen getrennt von T1.

## Offene Punkte beim PV

- **O-TC5:** Umstufung sperren, solange das Spiel läuft, und eine manuelle Wahl automatisch aufheben, wenn sie der automatischen Einstufung gleicht. Bis zur Entscheidung gilt „nein“. T1 betrifft das nicht.
- **M1:** manuelle Prüfung durch den PV.
- **Commit des Review-Berichts** `Code-Reviewer/docs/reviews/2026-12-08-doku-uebernahme.md`.
- **Auflagen F4 und F6** aus der Dokumentationsübernahme, als Folgecommits der Rollen.

## Entscheidungen des Coordinators im Rahmen der ADRs (2026-12-08)

- **T1a-Frage 1 (AK5):** Command `adapter_status_list()` und Event `adapter_status_changed{platform}` (Vorschlag A). Grundlage sind ADR-0003 und ADR-0006, wo beides schon angelegt ist; ohne sie lässt sich AK5 nicht erfüllen.
- **T1a-Frage 2 (AK4):** Command `app_status()` mit `dbReadOnly` und `dbReadOnlyReason`, dazu ein einfacher Hinweisbanner in T1b. Grundlage ist die AK4-Präzisierung „Nur-Lese-Modus mit Hinweis“ (ADR-0005).
- Beides ist **keine Erweiterung des Umfangs**, sondern die Umsetzung der Kriterien. Der Architect trägt die Commands später in der Command-Liste von ADR-0003 nach.
- **QA-Prüfplan:** `docs/qa/T1-pruefplan.md`, Commit `691f73c` auf Joe/QA-Engineer. Manuelle Schritte für den PV: M5 (Release-Exe, Liste ≤ 3 s, Sichtprüfung) und M9 (Start ohne Netzwerk).
- **Klarstellungen zum Umfang (Coordinator):**
  - Scan nur beim App-Start, kein Rescan-Command.
  - Keine Debug-Pfad-Überschreibung. Die Zustände „ohne Steam“ und „Adapterfehler“ werden automatisiert nachgewiesen: Core-Fixture-Tests und Frontend-Komponententests.
  - ES-3 ohne den Button „Technische Komponenten anzeigen“.
  - Fehlerbanner ohne Aktionen.
  - Der AK6-Check ist ein lokales Skript (`scripts/`, T1a), weil es kein Remote und keine CI gibt.
- **CD:** ergänzt Fehlertexte für `LIBRARYFOLDERS_MISSING` und `LIBRARYFOLDERS_INVALID` in `empty-states.md`. Noch nicht committet; der Commit braucht eine Freigabe.
- **Meilenstein „Vertrag generiert“ (T1a):** Commit `2da9362` mit `frontend/src/shared/ipc/generated/bindings.ts` (`libraryList`, `adapterStatusList`, `appStatus`, beide Events, `ErrorCode`). Die Command-Rümpfe liefern noch leere Daten. T1b übernimmt die Datei unversioniert per `git show`; versioniert ist sie nur auf dem Core-Branch, damit beim Merge kein Konflikt entsteht. `tauri.conf.json`: `devUrl http://localhost:5173`, `frontendDist ../frontend/dist`.
- **Folgecommits** (warten auf die Freigabe des PV):
  - Architect: ADR-0003 Command-Liste, README-Klarstellungen, F4
  - CD: Fehlertexte `LIBRARYFOLDERS_*`, F4
  - Reviewer: Prüfbericht zur Dokumentationsübernahme
  - Coordinator: Übernahmebericht, dieser Bericht, F6
- **T1b geliefert:** Commit `8355c44` auf Joe/frontend-dev, nur `frontend/`, 20 Dateien.
  - `npm ci`, `tsc`, 21 Tests und Build ohne Fehler.
  - AK6 und AK7 sind im Frontend-Teil erfüllt. AK5 ist nur gegen Mocks geprüft.
  - `bindings.ts` liegt unversioniert im Worktree.
- **Entscheidungen zu T1b (Coordinator):**
  - `missing` bekommt einen Hinweis „Installation nicht gefunden“ ohne Aktionen. Grundlage: der Umfang „Bibliotheksstatus korrekt behandeln“ und ADR-0004.
  - ES-1 wird nicht gebaut, solange O-ES1 offen ist.
  - Nicht in T1: ESLint-Import-Boundary (ADR-0002), Schrift Inter, englischer Sprachkatalog, Listenvirtualisierung, `sources_available`. Sie kommen in die Liste offener Punkte.
- **An T1a gegeben:**
  - Der Startscan setzt `scanning` und `lastSuccessAt` und sendet ein Event.
  - Werte für `tauri.conf.json` und `devCsp` (nur Dev, die Produktions-CSP bleibt nach ADR-0011).
- **An den CD gegeben:** Text für den Schreibschutz-Banner.
- **T1a geliefert:** `2da9362` (Vertrag) und `eb30946` (Core und App) auf Joe/core-developer.
  - Tests: `cargo test -p ichi-core --locked` 25/25 grün, darunter alle 11 Fixtures mit Prüfung der CR- und BOM-Bytes; `ichi-app` 3/3.
  - `cargo tree -p ichi-core` ohne tauri, clippy und rustfmt sauber.
  - Der AK6-Check erkennt Drift.
  - Nachgewiesen per Test: AK1–AK4, AK6 (Rust-Teil), AK8. AK7 per Konfiguration, AK9 über den Abhängigkeitsbaum.
  - Offen für QA: AK5, AK6 (`tsc`), AK7 und AK9 zur Laufzeit.
  - M1-Ablauf im Code geprüft (Coordinator): `unminimize` → `show` → `set_focus`, danach `request_user_attention`; keine verbotenen APIs.
- **Hinweise aus T1a** (Bewertung durch QA und Review):
  - Eine leere `libraryfolders.vdf` gilt als `LIBRARYFOLDERS_INVALID`.
  - Schlägt das Öffnen des Stores fehl, beendet sich die App ohne UI-Hinweis.
  - Ein Platzhalter-Icon von 121 Byte ist als Binärdatei im Commit; es ist für den Windows-Build nötig.
  - Kein Logger nach ADR-0012 (nicht T1).
  - `tauri dev` und `devCsp` sind ungeprüft.
- **QA-Prüfung** (Bericht `docs/qa/T1-pruefbericht.md`, Commit `5f1ace6` auf Joe/QA-Engineer; Integration `2b1fea1` und `968e44d` ohne Konflikt):
  - PASS: AK1, AK2, AK3, AK4, AK6, AK7, AK8.
  - MANUELL beim PV: AK5 (M5) und AK9 (M9).
  - Gesamturteil: **FAIL wegen B-01.**
- **Befunde und Zuordnung (Coordinator):**
  - B-01 (Critical): Dieselbe appid in zwei Bibliotheken bricht den Scan ab. **Fix in T1.** Regel: Der Eintrag mit vorhandenem Installationsordner gewinnt, sonst der erste in der Reihenfolge von `libraryfolders.vdf`. Der Architect trägt die Regel nach.
  - B-02 (Major): Fehler beim Speichern werden verschluckt, die UI hängt bei „wird eingelesen“. **Fix in T1** (AK5: Hinweis bei Fehler, App bleibt bedienbar).
  - B-03 (Major): Ein Store-Öffnungsfehler beendet die App still. **Nicht T1**, weil kein AK das verlangt. Zur Entscheidung beim PV.
  - B-04 Logging (ADR-0012) und B-05 (altes VDF-Format vor 2021): **nicht T1**, Backlog.
  - B-06: Die CD-Texte liegen nicht auf master. Wird mit den Folgecommits zur Dokumentation gelöst, sobald der PV sie freigibt.
  - B-07 (Icon) und B-09 (lange Fixture-Pfade): Kosmetik.
  - B-08 (Testlücken): Tests zu B-01/B-02 in T1, der Rest geht ins Backlog.
- **Fix B-01/B-02:** Commit `98d992e` (Core) mit 5 Regressionstests.
- **QA-Nachtest:** Integration `d9a9009`, Bericht `08bb249`.
  - Automatisiert PASS: AK1–AK4 und AK6–AK8. cargo test 33/33, npm test 25/25.
  - B-01 und B-02 sind behoben.
  - Neu ist B-10 (Minor, kein Blocker): Scheitern bei vorhandenem Status sowohl das Speichern als auch das Schreiben des Status, bleibt der alte Status `ok` stehen.
- **Release-Exe:** `%USERPROFILE%\orca\workspaces\ICHI\QA-Engineer\target\release\ichi.exe`, SHA-256 `aff4ac4e6d13f24b86fdde86fa37fae6ea1f672ca96bbf1b8c3371bb745ee088`. Für M5/M9 durch den PV.
- **Code Review T1:** beauftragt.
- **Code Review T1** (Bericht `b6377c4` auf Joe/Code-Reviewer): T1a und T1b jeweils FREIGABE MIT AUFLAGEN, kein Blocker. Merge-Reihenfolge: T1a vor T1b.
  - Vor dem Merge behoben (Entscheidung des Coordinators, weil die Befunde AK5 bzw. die AK3-Präzisierung berühren):
    - R-01 (Major): SCAN_TIMEOUT ohne Hinweis
    - R-02 (Minor): verschluckte Lesefehler können zu einem falschen `removed` führen
  - Backlog mit Frist laut Reviewer:
    - R-03 (`installdir`, vor Nutzung von `install_path`)
    - R-04 (Backup-Rotation, vor Migration 0002)
    - R-05 (CI-Jobs) und R-06 (Hinweise)
    - B-03 (Pflicht vor Beta)
  - Der Reviewer akzeptiert `std::thread`; ADR-0005/0006 werden nachgezogen.
- **Fix R-01/R-02:** Commit `f50885a` (Core).
- **QA-Nachtest:** Integration `667aa15`, Bericht `8541774`.
  - Automatisiert PASS: AK1–AK4 und AK6–AK8, cargo test 35/35.
  - R-02 mit eigener Reproduktion bestätigt.
  - Minor offen: Die Verdrahtung von R-02 in `scan_root` hat keinen eigenen Test; B-10 besteht weiter.
- **Neue Release-Exe für M5/M9** (ersetzt alle früheren): SHA-256 `f764e0996a5e9971f3c94ae7adac251c03f6c04380f95e7c76fa9d4ca5a44a63`.
- **Nachprüfung durch den Code Reviewer** (`85ab277`): T1a FREIGABE MIT AUFLAGEN; R-01 und R-02 sind erledigt, der Merge ist nicht blockiert. Danach T1b (`8bee09f`). Offen sind R-03, R-04 und R-05. Der Hinweis des Reviewers, QA habe `f50885a` noch nicht getestet, ist überholt: Der QA-Nachtest `667aa15` mit der Exe `f764e099…` erfolgte parallel.

## Merge-Vorlage T1 (wartet auf M5/M9 und die Freigabe des PV)

| Schritt | Quelle | Commits | Inhalt |
|---|---|---|---|
| 1 | `Joe/core-developer` @ `f50885a` | `2da9362`, `eb30946`, `98d992e`, `f50885a` | `Cargo.*`, `rust-toolchain.toml`, `.gitignore`, `.gitattributes`, `crates/`, `src-tauri/`, `scripts/`, `frontend/src/shared/ipc/generated/` |
| 2 | `Joe/frontend-dev` @ `8bee09f` | `8355c44`, `ee4b8a6`, `bce8080`, `8bee09f` | `frontend/` ohne `generated/` |

- Beide Merges mit `--no-ff`, in der Reihenfolge T1a vor T1b. Nach jedem Merge den Git-Status prüfen, danach auf master `cargo test --workspace --locked`, den AK6-Check und `npm ci/test/build` ausführen.
- Der Integrationsstand ist durch QA (`667aa15`) erprobt.
- Nicht nach master: `Joe/QA-Engineer` (Integrationsbranch) und der Spike-Code.
- QA-Prüfplan und -bericht (`docs/qa/`) sowie die Review-Berichte gehören zu den Dokumentations-Folgecommits, die eine eigene Freigabe brauchen.

## PV-Entscheidungen (2026-12-08, nach dem Review)

- M5/M9 sind nicht abgenommen; geprüft wird nur die Exe `f764e099…a44a63`.
- Der Merge von T1 ist erst nach bestandenem M5/M9 freigegeben: Core `f50885a`, danach Frontend `8bee09f`, jeweils mit `--no-ff`.
- **B-03 ist Backlog und verpflichtender Beta-Blocker.** Eine beschädigte Datenbank wird nie automatisch gelöscht oder überschrieben.
- Dokumentations-Commits sind inhaltlich freigegeben, nur Dokumentationsdateien und passend zum geprüften Stand.

## Vorbereitung der Dokumentations-Commits

| Rolle | Dateien | Stand |
|---|---|---|
| Architect | ADR 0001, 0003, 0004, 0005, 0006, 0011, README (geändert, nicht committet) | letzte Nachträge laufen (ADR-0006 `scanning`, Regel bei doppelter appid, `std::thread`, Backlog mit B-03) |
| CD | `creative-foundation.md`, `empty-states.md` (geändert, nicht committet) | fertig |
| Code Reviewer | `b6377c4`, `85ab277` (nur `docs/reviews/`) und `2026-12-08-doku-uebernahme.md` (untracked) | nur der Commit der untracked Datei fehlt |
| QA | `docs/qa/` auf Joe/QA-Engineer | Der Branch enthält Code-Merges, daher erst **nach** dem T1-Merge übernehmen. Vorher muss `git diff master Joe/QA-Engineer --stat` ausschließlich `docs/qa/` zeigen. |
| Coordinator | `docs/reports/2026-12-08-uebernahmebericht.md`, `T1-fortschritt.md` | fertig |

Reihenfolge: nach dem T1-Merge, mit Review des Code Reviewers und Prüfung des Diffs auf reine Dokumentationsdateien.

## Abnahme und Merge T1 (2026-12-08)

- **PV-Abnahme:**
  - M5 bestanden: 3 Starts jeweils unter 1 s, 64 Spiele, Titel und Steam-Kennzeichnung korrekt, Redistributables ausgeblendet, kein Banner, Bedienung in Ordnung, sauberes Beenden.
  - M9 bestanden.
  - Ein zunächst gemeldeter M5-Befund wurde vom PV zurückgezogen. Die Untersuchung des Core ist abgebrochen; die Kopie der Datenbank wurde gelöscht, das Original blieb unverändert.
- **Merges nach master:**
  - `fbfcb5462bbeab9d761c051c3f47f401ab20b408` (Core `f50885a`, `--no-ff`)
  - `98dd82a1ff1d4cc402841978e4faa1248f14ed88` (Frontend `8bee09f`, `--no-ff`)
  - Git-Status nach jedem Merge sauber.
  - Außerhalb von `docs/` ist der Code identisch mit dem von QA geprüften Stand `667aa15` (`git diff` leer).
- **Nachweis auf master `98dd82a`:**
  - `cargo test --workspace --locked`: alle grün (5+9+14+2+5)
  - `scripts/check-ipc-types.ps1`: Typen aktuell, `tsc --noEmit` OK
  - `npm ci` / `npm test` 25/25 / `npm run build` OK
  - `git status` danach leer
- Nicht übernommen: Joe/QA-Engineer und der Spike-Code.
- **Dokumentations-Commits:** laufen bei Architect, CD, Reviewer und Coordinator. Danach folgen das Review und die Merges; `docs/qa/` wird erst übernommen, wenn der Diff von Joe/QA-Engineer zu master nur `docs/qa/` zeigt.
