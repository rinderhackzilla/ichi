# ICHI – Freigabebericht Grundlagen (Architektur und Design)

Stand 2026-12-08 · Project Coordinator · Status: **zur abschließenden Freigabe**

Grundlage:
- Entscheidungen E1–E8 (E6 präzisiert), D1–D4
- ADR-0013-Vermerke des Projektverantwortlichen
- Freigabe der Press-and-Hold-Spezifikation

Geprüfte Dateien (unversioniert, kein Commit):
- `%USERPROFILE%/orca/workspaces/ICHI/architect/docs/adr/` mit README, 0001–0014
- `%USERPROFILE%/orca/workspaces/ICHI/creative-director/docs/design/interaction-press-hold.md`

Git-Stand, geprüft mit `git status` und `git log`:
- Alle Worktrees und `master` stehen auf `84c6443`.
- Die neuen Dokumente sind nur untracked.
- Keine Commits, Merges oder Branch-Wechsel.

---

## 1. ADR-Statusübersicht

| ADR | Titel | Status | Begründung (Kern) | Abhängigkeiten | Bedingung / Spike | Prüfung Coordinator |
|---|---|---|---|---|---|---|
| 0001 | Architekturstil, Prozessmodell, Lifecycle | Accepted | Tauri-Monolith, Logik nur in Rust. Schließen beendet ICHI (E4), Sessions enden mit `ichi_closed`. Recovery nach Absturz. Kein Kill-Pfad. Basisbetrieb ohne Netz. | 0005, 0007, 0011 | S3: Single Instance | vollständig |
| 0002 | Repository- und Crate-Struktur | Accepted | `ichi-core` ohne Tauri plus `ichi-app`. Frontend `shared/desktop/fullscreen` mit Import-Grenzen. Feste Schreibbereiche je Rolle. | 0001, 0009 | – | vollständig |
| 0003 | IPC-Vertrag und Typ-Sharing | Accepted | Commands mit stabilen Fehlercodes ohne Texte. Events tragen IDs, mit definierten Ausnahmen. `T \| null`. CI-Check auf generierte Typen. | 0007, 0008 | S3: Generator `ts-rs` oder `tauri-specta` | vollständig |
| 0004 | Domänenmodell und Identität | Accepted | Kanonisches Modell mit 1 Listing = 1 Game (E1). Nie hart löschen (`removed`, FK `RESTRICT`). Spielzeit nur aus ICHI-Sessions. | 0006, 0013 | S4: `LastPlayed` in `appmanifest` (nur dann `platform_last_played_at`) | vollständig, Befunde B1/B2 umgesetzt |
| 0005 | Persistenz und Migrationen | Accepted | `rusqlite` bundled mit WAL. Backup per `VACUUM INTO`; schlägt es fehl, wird nicht migriert und die App startet im Nur-Lese-Modus. Identifier `com.ichi.gaminghub` (D3). | 0004 | – | vollständig, Befund B3 umgesetzt |
| 0006 | Plattformadapter und Fehlerisolation | Accepted | Synchroner Snapshot-Trait, nur lesend, offline. Freigabe-Gate: Epic in Entwicklungs-Builds an, im Distributions-Build ohne `epic` plus CI-Check. Hängende Scans werden verworfen und blockieren keinen zweiten Scan. | 0004, 0013 | – | vollständig, Befund B4 umgesetzt |
| 0007 | Launch, Sessions, Spielstatus | Accepted | Steam und Epic nur per URI (E7). Polling auch für externe Starts (E5). Nicht zugeordnete Prozesse werden nicht gespeichert. Status wird gepusht. Kein Minimieren (D2). | 0001, 0004, 0006, 0013 | S2: Poll-Intervall, Entprellung, 90 s, Vordergrund-Quote | vollständig (Runde 2) |
| 0008 | Controller-Input | Accepted | `gilrs` in Rust. Phasen down/up/repeat/hold/cancel. Druck/Halten nach CD-Spezifikation. Gating mit `cancel`. | 0003, CD-Spezifikation | S1: Implementierungsort, Latenz, Fokus, Steam Input, Vibration | vollständig (Runde 2) |
| 0009 | Fenster und Moduswechsel | Accepted | Ein Fenster, zwei Wurzeln, Navigationszustand im Store. Wählbarer Monitor. Startmodus Desktop (D4). | 0001, 0008 | S3: eigene Titelleiste, sonst native (Wahl CD) | vollständig, Befund B6 umgesetzt |
| 0010 | Artwork, Overrides, Auslieferung | Accepted | Overrides des Nutzers (D1) als Kopie in `app_data_dir` mit höchstem Vorrang. `librarycache` → Fallback. `image`-Thumbs, `ichi-img://`. | 0005, 0013, 0014 | – | vollständig, Befund B7 umgesetzt |
| 0011 | Sicherheitsmodell | Accepted | Minimale Capabilities, CSP ohne Remote-Quellen, URI-Whitelist, `asInvoker`. Netz nur im Core über optionalen Provider. | 0001, 0013 | S3: genaue CSP und IPC-Origins | vollständig |
| 0012 | Logging und Diagnose | Accepted | `tracing` lokal mit Rotation, keine Telemetrie. Nie Prozesslisten, Konten, API-Keys oder Header im Log; ein Test prüft das. | 0003, 0007 | – | vollständig, Befund B8 umgesetzt |
| 0013 | Rechtliche und technische Integrationsgrenzen | Accepted | R1-Vermerke vom 2026-12-08 eingetragen. Release-Gate: keine Auslieferung einer Quelle ohne R2. | 0006, 0010, 0014 | R2 je Quelle (Mensch) | vollständig |
| 0014 | SteamGridDB als optionaler Provider | **Proposed** | Siehe Abschnitt 4 | 0010, 0011, 0012, 0013 | Freigabe Mensch, Konflikt mit E7 | vollständig |

Die zweite Runde hat meine Befunde B1–B9 vollständig umgesetzt. Stichprobe gegen die Dateien: B1, B3, B4, B6, B7, B8 und B9.

## 2. Noch offene technische Validierungen

| Spike | Prüft | Betrifft | Voraussetzung | Blockiert T1 |
|---|---|---|---|---|
| S1 | `gilrs` gegen die WebView-Gamepad-API: Fokus und Hintergrund, IPC-Latenz (Ziel < 50 ms p95), Doppelungen durch Steam Input, Familienerkennung, Vibration | ADR-0008 | – | nein |
| S2 | Launch und Zuordnung (5 Steam, 2 lokal, Epic mit R1), externe Starts, Recovery-Semantik, Spiel überlebt das Schließen und den Kill von ICHI, Vordergrund-Quote | ADR-0007, 0001 | R1 ✔ | nein (folgt nach T1) |
| S3 | Typ-Generator, Single-Instance-Plugin, Frameless und Snap Layouts, CSP und IPC-Origins | ADR-0003, 0001, 0009, 0011 | – | **ja** |
| S4 | Anonymisierte Fixtures für Steam (#2, #3, #6) und Epic (#9); `LastPlayed` in `appmanifest`; Bewertung von `steamlocate` und VDF-Parser | ADR-0004, 0006 | R1 ✔ | **ja** (Steam-Teil) |

Weitere offene Nachweise ohne Spike: Kollisionsprüfung `com.ichi.gaminghub` vor dem Release; die mit [A] markierten Endpunkte und Bedingungen von SteamGridDB, falls ADR-0014 freigegeben wird.

## 3. Bewertung ADR-0013

**Umsetzung der Vorgaben:** vollständig und korrekt eingetragen.

| # | Quelle | Vermerk | Bewertung Coordinator |
|---|---|---|---|
| 1 | Steam Registry `SteamPath` | R1 ✔, R2 offen | Zugriff auf `SteamPath` begrenzt. `ActiveUser` wird jetzt ebenfalls nicht gelesen, da ohne #4/#5 überflüssig. Das ist konsistent. |
| 2 | `libraryfolders.vdf` | R1 ✔, R2 offen | nur Pfade, in Ordnung |
| 3 | `appmanifest_*.acf` | R1 ✔, R2 offen | Mindestfelder; `LastPlayed` nur nach S4 |
| 4 | `localconfig.vdf` | zurückgestellt | jeder Zugriff ausgeschlossen; Spielzeit nur aus ICHI |
| 5 | `loginusers.vdf` | ausgeschlossen | in Ordnung |
| 6 | `librarycache` | R1 ✔, R2 offen | Für R2 ausdrücklich offen: ob Kopie und Thumb zulässig sind |
| 7 | Steam-CDN | im MVP ausgeschlossen | in Ordnung |
| 8 | `steam://rungameid` | R1 ✔, R2 offen | nur `rungameid` |
| 9, 10 | Epic-Manifeste und -URI | R1 ✔, R2 offen, Auslieferung gesperrt | Gate ist technisch durchsetzbar (Feature plus CI-Check) |
| 11, 12 | `LauncherInstalled.dat`, Epic-Anmeldedaten | nicht genutzt bzw. ausgeschlossen | in Ordnung |
| 13, 14 | Lokale Exe, Windows-Prozessliste | dokumentierte Windows-APIs | Datensparsamkeit in ADR-0007/0012 |
| 15 | SteamGridDB API | offen | hängt an ADR-0014 und E7 |

**Folge, auf die ich ausdrücklich hinweise:** Nach dem Release-Gate ist derzeit **nur eine Auslieferung mit lokalen Spielen** möglich. Vor jedem externen Build (auch Beta) braucht es R2 für #1, #2, #3, #6 und #8 (Steam) sowie #9 und #10 (Epic). Das ist kein Fehler, sondern die gewollte Wirkung der konservativen E7-Linie. Es gehört in die Release-Planung.

ADR-0013 ist **keine rechtliche Bewertung**. Das steht so im ADR.

## 4. Auswirkungen von SteamGridDB (ADR-0014, Proposed)

**Datenmodell (additive Migrationen):**
- `artwork.source += steamgriddb`, dazu `remote_asset_id`, `remote_game_id`, `selection` (`user`/`auto`), optional `author_name`
- neue Tabellen `provider_game_link` (am kanonischen `game`, `link_source auto|user`) und `provider_status`
- Keine Identitätsauflösung, also kein Konflikt mit E1.

**Provider-Architektur:**
- eigenes Modul `ichi-core::providers::steamgriddb`, getrennt von den Plattformadaptern (die bleiben offline und nur lesend)
- Netz nur dort, async auf Tokio
- neue Abhängigkeiten `reqwest` (rustls) und `keyring` [A]
- Timeouts, clientseitige Drosselung, 429-Backoff, Host-Allowlist
- Status `disabled` (Standard), `no_key`, `invalid_key`, `offline`, `rate_limited`, …
- Jeder Fehler deaktiviert nur die Provider-Funktionen. Damit ist die Anforderung „kein API-Key beeinträchtigt die App“ erfüllt.
- Zuordnung erst per Plattform-ID, sonst Titelsuche; bei Mehrdeutigkeit nie automatisch.

**Cache und Vorrang:**

| Art | Ablage | Beim Cache-Leeren |
|---|---|---|
| Datei-Override (D1), manuelle SGDB-Auswahl | `app_data_dir\artwork\<gameId>\` | bleibt |
| automatisch ergänzt | `app_cache_dir\sgdb\`, LRU 500 MB [A] | wird verworfen |
| Vorschauen | `app_cache_dir\sgdb-preview\`, 100 MB, 7 Tage [A] | wird verworfen |

- Vorschauen nur über den Core und `ichi-img://`; die WebView lädt nie Remote-Inhalte.
- Vorrang: **Nutzerwahl** > `librarycache` > SGDB-Auto > Fallback.

**Abweichung, die du bestätigen musst:** Der Architect behandelt einen Datei-Override und eine **manuelle** SGDB-Auswahl als gleichrangige Nutzerwahl; die neueste gewinnt. Deine Vorgabe „manuelle Overrides haben immer Vorrang“ bleibt damit gegenüber allen automatischen Quellen erfüllt. Ob eine manuelle SGDB-Auswahl als „manueller Override“ zählt, ist aber eine Auslegung.

**Sicherheit und Datenschutz:**
- Der Key liegt im Windows Credential Manager, nie in DB, Logs oder IPC; `sgdb_key_set` kann nur schreiben.
- Übertragen werden Titel, Plattform-IDs, Key, IP und Abfragemuster, die Rückschlüsse auf die Bibliothek zulassen.
- Opt-in mit Hinweis. Standard aus, Auto-Ergänzung separat und standardmäßig aus.

**Empfehlung des Architects zum MVP-Umfang:**
- Stufe 0 (Fundament, S–M) und Stufe 1 (manuelle Auswahl nur am Desktop, Core M + UI M) in den MVP.
- Stufe 2 (Auto-Ergänzung, M) erst nach dem MVP oder hinter einem standardmäßig deaktivierten Schalter.
- Im Fullscreen nur bei eindeutiger Zuordnung, sonst „Am Desktop beheben“.

**Einschätzung Coordinator:**
- Die Architektur ist sauber gekapselt und erfüllt alle zwölf Anforderungen.
- Endpunkte, Rate-Limits und Nutzungsbedingungen von SteamGridDB sind ungeprüft [A]. Vor der Umsetzung ist ein kurzer Verifikationsschritt nötig; er wäre ein Teil von S4 oder ein eigener Mini-Spike.
- Stufe 1 bringt UI-Aufwand beim CD und Frontend. Das ist der größte zusätzliche MVP-Kostenblock.

## 5. Aktualisierte Design- und Interaktionsentscheidungen

| Thema | Stand |
|---|---|
| Druck gegen Halten | **freigegeben**. Hold-Elemente lösen bei `up` aus (wenn vorher kein `hold` kam), alle anderen bei `down`; `back` immer bei `up`. |
| Halte-Aktionen MVP | H1: Spielkarte im Fullscreen halten → Schnellstart (nur `ready`). H2: Menü-Taste im Desktop halten → Fullscreen. |
| Schwelle, Feedback | 600 ms (400/600/900/1200). 一-Linie ab 200 ms, nahtlos in „Startet …“. Reduzierte Bewegung beachtet. Vibration optional (S1). |
| Barrierefreiheit | Gesten abschaltbar. Jede Funktion ohne Halten erreichbar (Kontextmenü, Shift+Enter, F11, Navigationseintrag). Entprellung einstellbar. |
| Zurück-Regeln (E8) | produktweit; `back` beendet ICHI nie direkt |
| Quellen (E3) | nur Steam, Epic, Lokal; Filterchips angepasst |
| Nicht installierte Spiele (E2) | keine UI; Shelf „Installiert“ → „Alle Spiele“ |
| Lifecycle (E4, D2) | kein „Mit Windows starten“, kein „beim Spielstart minimieren“ |
| Startmodus (D4) | Desktop, umstellbar |
| Artwork (E6 präzisiert, D1) | Steam aus dem `librarycache`. Epic und Lokal: Fallback-Cover als Regelfall, das damit MVP-kritisch ist. „Artwork ändern“ aus lokaler Datei ist Soll. SteamGridDB je nach ADR-0014. |
| Spielzeit (ADR-0004) | beim Erststart überall leer („Noch nicht gespielt“). Shelf „Weiterspielen“ anfangs leer; der Fokus-Einstieg weicht laut CD auf das nächste Shelf aus. |

**Noch nicht nachgezogen beim CD** (Folgeauftrag, braucht deine Freigabe):
1. Leerzustände für fehlende Spielzeit und „Sortieren nach Spielzeit“ zu Beginn
2. Oberfläche „Artwork ändern“ für D1
3. bei Freigabe von ADR-0014: Einstellungen, Datenschutz-Hinweis, Auswahldialog, Controller-Bedienung, Namensnennung
4. Fallback für die Titelleiste, falls S3 negativ ausfällt

## 6. Auswirkungen auf den MVP

**Unverändert drin:**
- Steam und Epic (installiert, lokal gelesen), lokale Spiele
- Starten, Session-Tracking inklusive externer Starts
- Desktop und Fullscreen vollständig
- Druck/Halten-Gesten, Fokusmanager

**Neu bzw. geändert:**
- Artwork-Overrides (D1): Modell verbindlich, UI als Soll. Aufwand etwa S–M (Core) plus S–M (UI).
- Spielzeit: nur aus ICHI (`localconfig.vdf` zurückgestellt), also weniger Umfang und mehr Leerzustände.
- Epic: im Entwicklungs-MVP voll enthalten, Auslieferung gesperrt.
- SteamGridDB: je nach Entscheidung 0, +S–M (Stufe 0) oder +2×M (Stufe 0+1 Desktop).
- Sicherheit: kein Netz im Basisbetrieb; Netz nur bei aktivem Provider.

**Auslieferbarkeit:** Ohne R2-Vermerke ist kein externer Build mit Steam oder Epic möglich. Das betrifft Beta und Release, nicht die Entwicklung.

## 7. Voraussetzungen und Blocker für T1

| Voraussetzung | Stand |
|---|---|
| E1–E4 entschieden | ✔ |
| ADR-0002, 0004, 0005 akzeptiert | ✔ (Accepted, 0004 mit S4-Bedingung nur für `platform_last_played_at`) |
| R1 für Steam #1–#3 (+#8) | ✔ 2026-12-08 |
| Bundle-Identifier | ✔ vorläufig `com.ichi.gaminghub` |
| **S3 abgeschlossen** (Generatorwahl) | offen, Blocker |
| **S4 Steam-Teil abgeschlossen** (Fixtures) | offen, Blocker |
| **Deine abschließende Freigabe** dieses Berichts | offen, Blocker |
| **Übernahme der freigegebenen Dokumente nach `master`** | offen. Braucht deine Zustimmung zu Commits und Merge; T1 sollte auf dieser Basis starten. |

Nicht blockierend für T1: S1, S2, Epic, `librarycache`, ADR-0014. T1 bleibt beim vereinbarten Umfang: Steam-Basis, ohne Launch, Input, Fullscreen und Artwork.

---

## Entscheidungen für den Projektverantwortlichen

1. **Abschließende Freigabe** von ADR-0001 bis 0013 im Status „Accepted mit Bedingungen“ und der Design-Stände aus Abschnitt 5.
2. **E7 und der SteamGridDB-API-Key:**
   - entweder E7 präzisieren („ein vom Nutzer selbst eingegebener Key für optionale Provider ist zulässig“)
   - oder SteamGridDB bis nach dem MVP ausschließen
3. **ADR-0014:** Freigabe des Entwurfs, R1 für SteamGridDB, MVP-Umfang (Empfehlung Architect: Stufe 0+1, nur Desktop), Auto-Ergänzung gewünscht oder nicht.
4. **Vorrang:** Zählt eine manuelle SteamGridDB-Auswahl als gleichrangiger manueller Override (neueste gewinnt)?
5. **Folgeaufträge**, die freigegeben werden müssen:
   - Core Developer: S3 und S4 (Steam-Teil)
   - CD: Nacharbeiten aus Abschnitt 5
6. **Übernahme nach `master`**, Vorbereitung siehe unten.

## Vorbereitung der Übernahme nach `master` (nur Plan, nichts ausgeführt)

| Paket | Quelle (Worktree, untracked) | Ziel in `master` |
|---|---|---|
| ADRs | `architect/docs/adr/` (README, 0001–0014) | `docs/adr/` (0014 als Proposed) |
| Interaktionsspezifikation | `creative-director/docs/design/interaction-press-hold.md` | `docs/design/interaction-press-hold.md` |
| Creative-Grundkonzept | **liegt nur im temporären Scratchpad** (`creative-report.md`) | `docs/design/creative-foundation.md`, vorher vom CD ins Worktree übernehmen und auf E2–E8/D1–D4 aktualisieren |
| Kickoff- und Freigabebericht | Scratchpad bzw. `Project-Coordinator/docs/reports/` | `docs/reports/` (optional) |

**Vorgeschlagener Ablauf nach deiner Zustimmung:**
1. Jeder Rollen-Worktree committet nur seine eigenen Dateien auf seinem Branch.
2. Der Code Reviewer prüft die Dokumente read-only.
3. Merge in `master` in der Reihenfolge Architect → Creative Director → Coordinator.
4. Keine Überschneidung der Pfade, also keine Konflikte erwartet.

**Risiko:** Das Creative-Grundkonzept und die frühen Berichte liegen nur im temporären Scratchpad der Coordinator-Session. Ich empfehle, sie zeitnah in die Worktrees zu sichern. Das sind Dateioperationen ohne Git.
