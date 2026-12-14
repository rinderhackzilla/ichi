# ICHI Foundation Kickoff – Architekturbericht

Autor: ICHI Architect · Stand: 2026-12-08 · Status: **Vorschlag** (keine Entscheidung beschlossen)

Kennzeichnung im Text:
- **[F]** Fakt, sicher bekannt.
- **[A]** Annahme, muss vor der Festlegung verifiziert werden (Spike oder Recherche).
- **[P]** Produktannahme, die ich mangels PRD getroffen habe. Sie ist menschlich zu bestätigen.

---

## Ergebnis

Vorschlag: ICHI wird ein Tauri-2-Desktop-Monolith mit **zwei Rust-Crates** und **einem React-Frontend mit zwei Kompositionswurzeln**.
- `ichi-core` ist eine Bibliothek ohne Tauri-Abhängigkeit. Sie enthält Domäne, Persistenz, Adapter, Launch/Sessions und Input.
- `ichi-app` ist eine dünne Tauri-Shell aus Commands, Events, Fenstern und Lifecycle.
- Das Frontend hat zwei Wurzeln (`desktop/`, `fullscreen/`) über einer gemeinsamen Schicht `shared/`.

Persistenz läuft über **SQLite mit `rusqlite` (bundled)** und eingebetteten SQL-Migrationen. Artwork liegt als Dateicache auf der Platte.

Das Domänenmodell trennt `Game` (kanonisch) von `PlatformListing`, `Installation`, `Edition` und `Session`. Die Identitätsauflösung ist **konservativ und reversibel**: Automatisch zusammengeführt wird nur bei eindeutigem Schlüssel. Nutzerentscheidungen haben immer Vorrang.

Plattformen im MVP: **Steam und Epic (nur installierte Spiele, rein lokal gelesen)** sowie **manuell hinzugefügte lokale Spiele**.
- Gestartet wird über Plattform-URIs bzw. direkt über die Exe.
- Sessions werden über ein Polling von Prozess-Snapshots erkannt, das an das Installationsverzeichnis gebunden ist.
- ICHI hält **keine** Prozess-Handles, die Spiele beenden könnten.

Controller-Input: Rohinput und das Mapping auf semantische Aktionen liegen **in Rust** (Empfehlung, Spike nötig). Fokusmanagement und Back-Stack liegen **im Frontend**, denn sie sind UI-Zustand.

Drei Spikes sind vor der Festlegung nötig:
- S1 Controller-Input
- S2 Launch/Session-Erkennung
- S3 Typ-Sharing und Toolchain

---

## Ausgangslage

### Bestätigte Fakten
- Das Repo `ICHI` enthält nur den Commit `84c6443 Initial commit` ohne Dateien. Es gibt kein PRD, keine ARCHITECTURE/TERMINOLOGY/ROADMAP, keine ADRs, keinen Code und keine Abhängigkeiten.
- Die Leitplanken aus dem Rollenprofil sind verbindlich:
  - Windows 11 x64
  - Tauri 2, React, TypeScript, Rust
  - modularer Desktop-Monolith
  - ein Backend-Kern mit zwei eigenständigen UI-Kompositionen
  - kanonisches Game-Modell
  - hybride Plattformintegration
  - zentrale Controller-Input-Engine mit semantischen Aktionen, Fokus und Back-Stack
  - Hintergrundaufgaben nur, solange die App läuft, und kein Windows-Dienst
  - laufende Spiele werden niemals beendet
  - Local First, Cloud Optional, Offline Capable

### Technische Fakten zur Plattform
- **[F]** Tauri 2 nutzt unter Windows WebView2. Unter Windows 11 ist die WebView2-Runtime vorinstalliert.
- **[F]** Tauri-2-IPC kennt drei Mechanismen:
  - Commands (`#[tauri::command]` / `invoke`): Request/Response
  - Events (`emit`/`listen`): Push, kein Rückkanal-Vertrag
  - Channels: geordnetes Streaming an einen Aufrufer
- **[F]** Tauri 2 hat ein Capability-/Permission-System, das festlegt, welche Commands und Plugins ein Fenster aufrufen darf.
- **[F]** Steam legt installierte Spiele als `steamapps/appmanifest_<appid>.acf` (Text-VDF/KeyValues) ab. Die Bibliotheksordner stehen in `steamapps/libraryfolders.vdf`.
- **[F]** Den Steam-Installationspfad findet man in der Registry (`HKCU\Software\Valve\Steam` → `SteamPath`).
- **[F]** Steam-Spiele lassen sich mit `steam://rungameid/<appid>` starten.
- **[F]** Es gibt eine offizielle Steam Web API (`IPlayerService/GetOwnedGames`). Sie braucht einen API-Key und eine SteamID; ob sie Ergebnisse liefert, hängt von der Sichtbarkeit des Profils ab.
- **[A]** Epic legt pro installiertem Spiel eine JSON-Datei `*.item` unter `C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\` ab, mit Feldern wie `AppName`, `CatalogNamespace`, `CatalogItemId`, `DisplayName`, `InstallLocation` und `LaunchExecutable`. Daneben gibt es `C:\ProgramData\Epic\UnrealEngineLauncher\LauncherInstalled.dat`.
  - Das Format ist **nicht offiziell dokumentiert**.
- **[A]** Epic-Start per URI: `com.epicgames.launcher://apps/<namespace>%3A<catalogItemId>%3A<appName>?action=launch&silent=true`. Das ist ebenfalls undokumentiert.
- **[A]** Epic bietet keine offizielle, öffentlich nutzbare API, über die Drittanbieter die Bibliothek eines Nutzers lesen können. Besitzlisten gibt es nur über inoffizielle Authentifizierung (wie bei Legendary/Heroic). Das wäre ein **rechtliches und technisches Risiko**, darum nicht im MVP.
- **[A]** Steam setzt `HKCU\Software\Valve\Steam\Apps\<appid>\Running` auf 1, solange ein Spiel läuft. Das taugt als zusätzliches Signal, nicht als Hauptquelle.
- **[A]** Steams lokaler Artwork-Cache liegt unter `appcache/librarycache/`; die Struktur hat sich in Client-Versionen ab 2024 geändert. Öffentliche CDN-URLs wie `.../steam/apps/<appid>/library_600x900.jpg` sind halboffiziell, aber nicht vertraglich zugesichert.

### Getroffene Produktannahmen (siehe „Offene Entscheidungen“)
- [P1] Plattformen im MVP: Steam, Epic, manuell hinzugefügte lokale Spiele.
- [P2] Im MVP erscheinen nur **installierte** Spiele. „Besessen, aber nicht installiert“ kommt später.
- [P3] Spielzeit wird lokal getrackt, auch für Spiele, die außerhalb von ICHI gestartet wurden, solange ICHI läuft.
- [P4] Wird das Fenster geschlossen, beendet sich ICHI (kein Tray-Verbleib). Laufende Spiele bleiben davon unberührt.
- [P5] Im MVP gibt es keinen externen Metadaten-Provider (IGDB, SteamGridDB): keine Schlüsselverwaltung, keine Cloud.
- [P6] Ein Nutzer, ein Windows-Profil, eine lokale Bibliothek.

---

## Vorschlag / Entscheidung

### 1. Tauri 2 + React + TypeScript + Rust

#### Prozessgrenzen
- **Core-Prozess (Rust)**: Er ist die einzige Instanz mit Zugriff auf Dateisystem, Registry, Prozesse, SQLite und Netzwerk und enthält die gesamte Geschäftslogik.
- **WebView2-Renderer (TS/React)**: Er ist reine Präsentation plus UI-Zustand (Fokus, Back-Stack, Animationen). Er hat **keinen** direkten Datei-, SQL- oder Shell-Zugriff. Das bedeutet:
  - kein `tauri-plugin-sql` im Frontend
  - kein `shell`-Plugin für beliebige Kommandos
  - `fs` nur, falls nachweislich nötig
- Spiele sind **fremde Prozesse**. ICHI beobachtet sie nur (Polling), besitzt aber nichts, was ihre Lebensdauer an ICHI koppelt.

#### IPC-Vertrag
| Mechanismus | Verwendung | Beispiele |
|---|---|---|
| Command | Abfragen und Befehle, idempotent wo möglich | `library_list`, `game_get`, `game_launch`, `game_merge`, `game_split`, `local_game_add`, `scan_trigger`, `settings_get/set` |
| Event | Zustandsänderungen, Push an alle Fenster | `library_changed{ids}`, `scan_status{platform,state}`, `session_started/ended{gameId}`, `input_action{action,source}` |
| Channel | lange Operationen mit Fortschritt (später) | Artwork-Prefetch-Fortschritt |

Regeln:
- Commands geben `Result<T, IpcError>` zurück. `IpcError` ist ein serialisierbares Enum mit stabilem `code` (`NOT_FOUND`, `ADAPTER_UNAVAILABLE`, `LAUNCH_FAILED`, `INVALID_INPUT`, `INTERNAL`) und einer `message`. Rust-Interna (Pfade, Stacktraces) werden nicht an die UI durchgereicht; sie stehen nur im Log.
- Events transportieren **nur IDs und Statuswerte**, keine kompletten Objekte. Die UI holt Daten per Command nach. Grund: eine einzige Quelle der Wahrheit und einfachere Invalidierung.
- Alle IPC-Typen werden an einer Stelle definiert (`ichi-app/src/ipc/`) und vom Domänenmodell gemappt. So bleibt die Domäne frei von Serialisierungs-Zugeständnissen an die UI.

#### Typ-Sharing Rust ↔ TS
- **Empfehlung: `ts-rs`**. `#[derive(TS)]` steht auf den IPC-DTOs und erzeugt `.ts`-Dateien nach `frontend/src/shared/ipc/generated/`. Die `invoke`-Wrapper werden **von Hand** in `shared/ipc/api.ts` geschrieben; das sind im MVP etwa 15 Commands. Die CI prüft, dass die generierten Typen aktuell sind (`git diff --exit-code` nach der Generierung).
- Alternative: `tauri-specta`. Es erzeugt auch die Command-Wrapper und die Event-Typen, was weniger Handarbeit bedeutet.
  - **[A]** Das Paket war für Tauri 2 lange im RC-Status. Der Reifegrad wird in Spike S3 geprüft. Ist es stabil, ist es die bessere Wahl.
- Abgelehnt: handgeschriebene TS-Typen, weil sie auseinanderdriften. OpenAPI/JSON-Schema-Pipeline, weil sie überdimensioniert ist.

#### Projektstruktur (Vorschlag)
```
ICHI/
├─ Cargo.toml                 # Workspace
├─ crates/
│  └─ ichi-core/              # lib, KEINE tauri-Abhängigkeit
│     └─ src/
│        ├─ domain/           # Game, Listing, Installation, Edition, Session, IDs, Normalisierung
│        ├─ store/            # SQLite: Verbindung, Migrationen, Repositories
│        ├─ library/          # Scan-Orchestrierung, Reconciliation, Identitätsauflösung
│        ├─ adapters/         # mod steam; mod epic; mod local;  + trait PlatformAdapter
│        ├─ launch/           # LaunchSpec-Ausführung
│        ├─ sessions/         # Prozess-Polling, Session-Zustandsmaschine
│        ├─ artwork/          # Cache, Download, Auflösung
│        └─ input/            # Gamepad-Polling → semantische Aktionen
├─ src-tauri/  (ichi-app)     # bin: Commands, Events, Fenster, Lifecycle, Capabilities
├─ frontend/
│  └─ src/
│     ├─ shared/              # ipc/ (generated + api.ts), domain-hooks, design tokens, ui-primitives, focus/ (Fokus-Engine, Back-Stack)
│     ├─ desktop/             # Kompositionswurzel Desktop (Maus/Tastatur-first)
│     ├─ fullscreen/          # Kompositionswurzel Fullscreen (Controller-first, 10-ft)
│     └─ main.tsx             # wählt Wurzel anhand des Modus
└─ docs/ (ARCHITECTURE.md, TERMINOLOGY.md, adr/)
```
- **Warum zwei Crates statt einem**: `ichi-core` lässt sich ohne Tauri und ohne WebView testen (`cargo test`), und es erzwingt die Grenze „keine UI-Logik im Kern“.
- **Warum nicht mehr Crates** (je Adapter eine Crate): Bei drei Adaptern bringt das nur Build- und Verwaltungsaufwand. Die Module lassen sich später ohne API-Bruch herauslösen.
- **Frontend**: eine Vite-App mit **einem Fenster und zwei Kompositionswurzeln**, die ausgetauscht werden, wenn der Modus wechselt. Beide Wurzeln sind per Lazy Loading eingebunden.
  - Desktop und Fullscreen teilen sich nur `shared/`. Untereinander importieren sie nichts; ein ESLint-Import-Boundary-Rule sorgt dafür.
  - Alternative: zwei Tauri-Fenster. Das ist abgelehnt (vorläufig), weil Zustandssynchronisation, doppelter Speicher und Fokus-Wechsel zwischen den Fenstern Komplexität ohne MVP-Nutzen bringen.
  - Ob der Modus wechselt, indem dasselbe Fenster in Vollbild geht oder ein eigenes randloses Fenster geöffnet wird, klärt ADR-0009.

### 2. Kanonisches Domänenmodell

```
Game (kanonisch, UUID)
 ├─ 1..n Edition         (optional; "Standard" implizit, falls nicht unterscheidbar)
 │    └─ 1..n PlatformListing   (platform, external_id) UNIQUE
 │          └─ 0..n Installation (Pfad, Exe, Größe?, Status)
 ├─ Metadata  (feldweise mit Quelle und Priorität)
 ├─ 0..n Artwork (kind, Quelle, Cache-Pfad)
 └─ 0..n Session (→ Installation, Start, Ende, Dauer, Konfidenz)
```

| Entität | Kernfelder | Hinweise |
|---|---|---|
| `Game` | `id: Uuid`, `display_title`, `sort_title`, `created_at`, `hidden`, `favorite` | Kanonische Identität. Wird nie aus Plattformdaten „neu erzeugt“, wenn bereits verknüpft. |
| `Edition` | `id`, `game_id`, `name` (z. B. „Deluxe“, „GOTY“), `is_default` | Im MVP gibt es fast immer genau eine Default-Edition. Editionen entstehen nur durch Nutzer oder durch eine eindeutige Plattformangabe. |
| `PlatformListing` | `id`, `edition_id`, `platform` (`steam`/`epic`/`local`), `external_id` (Steam: appid; Epic: `namespace:catalogItemId:appName` [A]; local: UUID), `title_raw`, `link_source` (`auto`/`user`), `last_seen_at` | `(platform, external_id)` ist UNIQUE. Das ist der stabile Anker für erneute Scans. |
| `Installation` | `id`, `listing_id`, `install_path`, `launch_exe?`, `launch_args?`, `state` (`installed`/`missing`), `last_verified_at` | Verschwundene Installationen werden `missing` gesetzt und nicht gelöscht, damit Sessions erhalten bleiben. |
| `MetadataField` | `game_id`, `field` (`description`, `developer`, `release_date`, …), `value`, `source`, `priority`, `updated_at` | Feldweise, damit Nutzerkorrekturen (`source=user`, höchste Priorität) Plattformdaten überleben. Im MVP sind es wenige Felder. |
| `Artwork` | `id`, `game_id`, `kind` (`cover`/`hero`/`logo`/`icon`), `source` (`steam_local`/`steam_cdn`/`user`), `remote_url?`, `cache_file?`, `sha256?`, `fetched_at` | `user` hat Vorrang. Nutzerdateien liegen im **Datenverzeichnis**, nicht im Cache. |
| `Session` | `id`, `game_id`, `installation_id?`, `started_at`, `ended_at?`, `duration_s?`, `origin` (`ichi_launch`/`detected`), `end_reason` (`process_exit`/`recovered_estimate`/`unknown`), `pid?`, `process_start_time?` | Gesamtspielzeit wird **abgeleitet** (SUM), nicht separat gespeichert. Das vermeidet Inkonsistenz. |

#### Identitätsauflösung und Deduplizierung
Ziel: Dasselbe Spiel auf Steam und Epic erscheint **einmal**, ohne dass verschiedene Spiele fälschlich verschmelzen. Eine falsche Verschmelzung ist schlimmer als ein Duplikat.

1. **Scan-Anker**: Jeder Adapter liefert Listings mit `(platform, external_id)`. Existiert das Listing schon, wird nur aktualisiert; die Verknüpfung zum Game bleibt unverändert.
2. **Neues Listing**, Kandidatensuche:
   1. Gibt es eine Nutzerregel (`identity_override`: „Listing X gehört zu Game Y“ bzw. „X niemals mit Y verbinden“), gewinnt sie.
   2. Gibt es einen exakten gemeinsamen starken Schlüssel (später z. B. eine IGDB-ID von einem Metadaten-Provider), wird automatisch verknüpft (`link_source=auto`).
   3. Sonst wird mit **normalisiertem Titel** verglichen:
      - Normalisierung: Unicode NFKC, Kleinschreibung, Marken-/Sonderzeichen (™ ® ©) entfernen, Satzzeichen zu Leerzeichen, Whitespace zusammenfassen, römische und arabische Ziffern **nicht** angleichen, Editionssuffixe wie „Deluxe Edition“, „GOTY“, „Definitive Edition“ über eine kleine Liste abtrennen.
      - Bei **genau einem** Treffer mit gleichem normalisierten Basistitel wird automatisch verknüpft (`auto`).
      - Bei mehreren Treffern oder einem abweichenden Editionssuffix entsteht ein neues Game plus ein Merge-Vorschlag in der UI.
   4. Kein Treffer: neues Game.
4. **Manuelles Merge/Split** durch den Nutzer wird als `identity_override` gespeichert und überlebt jeden erneuten Scan.
5. **Reversibilität**: Ein Merge verschiebt Listings und behält die Game-ID des Ziels. Ein Split erzeugt ein neues Game. Sessions hängen an `game_id` und werden beim Merge/Split mit umgehängt (über `installation_id → listing → edition → game` neu berechnet).

Begründung: Titel-Heuristiken sind fehleranfällig, etwa bei „DOOM“ (1993 vs. 2016) oder Remastern. Deshalb gilt die Regel: automatisch nur bei Eindeutigkeit, im Zweifel ein Vorschlag an den Nutzer.

### 3. Plattformadapter

#### Vertrag (Rust-Trait, Vorschlag)
```rust
pub trait PlatformAdapter: Send + Sync {
    fn platform(&self) -> Platform;
    /// Ist die Plattform auf diesem System vorhanden? Billig, ohne Seiteneffekte.
    fn detect(&self) -> Availability;               // Available{root} | NotInstalled | Error(..)
    /// Vollständiger Snapshot des lokalen Zustands. Rein lesend.
    fn scan(&self) -> Result<ScanSnapshot, AdapterError>;
    /// Wie wird diese Installation gestartet?
    fn launch_spec(&self, listing: &ListingRef, inst: &InstallationRef) -> Result<LaunchSpec, AdapterError>;
    /// Hinweise für die Session-Erkennung (Installationsordner, bekannte Exe-Namen, Ausschlüsse).
    fn process_hints(&self, inst: &InstallationRef) -> ProcessHints;
}

pub enum LaunchSpec { Uri(String), Exe { path: PathBuf, args: Vec<String>, cwd: PathBuf } }
pub struct ScanSnapshot { pub listings: Vec<ScannedListing> } // inkl. Installationen, Artwork-Hinweise
```
- **Synchron** und ohne `async_trait`: Die Adapter lesen lokale Dateien. Der Aufrufer führt sie per `spawn_blocking` aus. Online-Funktionen (z. B. Steam Web API) kommen später als **separater, optionaler** Teil, nicht als Pflichtmethode.
- **Snapshot statt Delta**: Der Adapter meldet den vollständigen Zustand, und `library::reconcile` berechnet die Differenz. Das hält die Adapter dumm und gut testbar, denn Fixture-Ordner führen zu einem erwarteten Snapshot.
- **Fehlerisolation**:
  - Jeder Adapter läuft in einem eigenen Task mit Timeout von 30 s [A].
  - Panics werden über einen `JoinError` gefangen.
  - Der Status pro Adapter (`ok`/`unavailable`/`error{code}`, `last_success_at`) wird persistiert und in der UI angezeigt.
  - Fällt ein Adapter aus, bleibt sein letzter bekannter Stand erhalten: Es wird nichts gelöscht und nichts als `missing` markiert. Erst ein **erfolgreicher** Scan darf Installationen auf `missing` setzen.
- **Parser-Robustheit**: unbekannte Felder ignorieren, fehlerhafte Einzeldateien überspringen und loggen, statt den ganzen Scan abzubrechen.

#### Datenquellen je Plattform
| Plattform | Lokal (MVP) | Offizielle API | MVP-Umfang |
|---|---|---|---|
| Steam | Registry → `SteamPath` → `libraryfolders.vdf` → `appmanifest_*.acf` [F]. Evtl. Crate `steamlocate` statt eigenem Parser [A, Lizenz/Reife prüfen]. **Kein** Parsen der binären `appinfo.vdf`, weil sich ihr Format ändert. | Steam Web API `GetOwnedGames` (API-Key + SteamID) [F] | installierte Spiele, Start, Artwork lokal/CDN. Besitzliste über die Web API erst nach dem MVP (Opt-in). |
| Epic | `ProgramData\Epic\...\Manifests\*.item` (JSON) [A]. Tools/DLC/Unreal-Engine-Einträge herausfiltern [A]. | keine öffentliche Bibliotheks-API für Drittanbieter [A] | installierte Spiele und Start. Artwork im MVP als Platzhalter. |
| Lokal | vom Nutzer gewählte `.exe` (Dateidialog) plus Titel und optional Argumente | – | hinzufügen, bearbeiten, entfernen, starten. Kein automatisches Durchsuchen der Platte. |

Nicht im MVP: GOG, Xbox/Microsoft Store (UWP/MSIX-Start und Prozesszuordnung sind eigene Komplexität), EA, Ubisoft, Battle.net.

### 4. Game Launch und Session Tracking

#### Launch-Wege
| Plattform | Weg | Folge für das Tracking |
|---|---|---|
| Steam | `steam://rungameid/<appid>` über ShellExecute (`tauri-plugin-opener` oder `windows`-Crate) | Der Spielprozess ist **kein** Kindprozess von ICHI, sondern wird über Steam gestartet. |
| Epic | `com.epicgames.launcher://apps/...?action=launch&silent=true` [A] | wie Steam, ggf. zusätzlich Launcher-Start und Login-Verzögerung |
| Lokal | `std::process::Command` mit `cwd` = Exe-Ordner, Flags `DETACHED_PROCESS \| CREATE_NEW_PROCESS_GROUP \| CREATE_BREAKAWAY_FROM_JOB` | Den `Child`-Handle sofort verwerfen; ein Drop beendet unter Windows keinen Prozess [F]. Breakaway schützt vor Job-Objekten mit `KILL_ON_JOB_CLOSE`, in denen ICHI selbst laufen könnte [A: verifizieren, z. B. Start aus IDE/Terminal]. |

- URI-Schemata werden **nur aus einer Whitelist** (`steam://`, `com.epicgames.launcher://`) und nur aus Adapterdaten gebildet, nie aus freier UI-Eingabe.
- **Nicht** `tauri-plugin-shell` für Spielstarts verwenden [A: dessen Kindprozess- und Sidecar-Handling beim App-Exit prüfen].

#### Prozess-Erkennung und Zuordnung
- Ein `SessionTracker` (Tokio-Task) läuft, solange ICHI läuft:
  - Polling alle 3 s per Prozess-Snapshot (Crate `sysinfo`, oder `CreateToolhelp32Snapshot` + `QueryFullProcessImageNameW`).
  - Gelesen werden PID, Exe-Pfad und Startzeit.
- **Zuordnung**: Der Exe-Pfad liegt unterhalb von `Installation.install_path` (normalisiert, ohne Beachtung der Groß-/Kleinschreibung).
  - Ausschlussliste aus `process_hints`: Crash-Reporter, Anti-Cheat-Dienste, Redistributable-Installer (`UnityCrashHandler*`, `CrashReportClient`, `EasyAntiCheat*`, `vc_redist*`).
  - Bei mehreren passenden Prozessen gilt die Session als laufend, solange **irgendeiner** läuft.
- **Zustandsmaschine pro Launch**:
  - `Launching` geht in `Running`, sobald ein passender Prozess innerhalb von 120 s erscheint. Kommt keiner, geht der Launch in `LaunchTimeout` über: Es wird kein Session-Datensatz geschrieben und die UI zeigt einen Hinweis.
  - `Running` geht in `Ended`, wenn 2 aufeinanderfolgende Polls keinen passenden Prozess mehr finden. Das dient der Entprellung, wenn Launcher-Stubs an das eigentliche Spiel übergeben.
- **Extern gestartete Spiele** [P3] werden über dieselbe Zuordnung erkannt (`origin=detected`).
- **Heartbeat**: Laufende Sessions schreiben alle 60 s `last_seen_at`. Bei einem Absturz von ICHI gehen so höchstens etwa 60 s Spielzeit verloren.

#### Schließen und Neustart von ICHI
- Beim Schließen von ICHI passiert Folgendes:
  - **Kein** Prozess-Kill, kein `TerminateProcess`, kein Job-Objekt um Spiele.
  - Offene Sessions bleiben `ended_at=NULL` mit dem letzten `last_seen_at`.
  - Hintergrund-Tasks werden über ein Cancellation-Token beendet, mit einem Timeout von 2 s für Datenbank-Flush.
- Beim nächsten Start von ICHI wird jede offene Session geprüft:
  - Läuft ein Prozess mit derselben PID **und** derselben Startzeit noch, läuft die Session weiter. PIDs werden von Windows wiederverwendet; deshalb ist die Startzeit Pflicht.
  - Sonst wird die Session mit `ended_at = last_seen_at` und `end_reason = recovered_estimate` beendet.
- **Lifecycle-Leitplanke im Code**: In `ichi-app` gibt es keinen Code-Pfad, der fremde PIDs beendet. Ein Review- bzw. Lint-Check sucht nach `TerminateProcess`/`kill`.

### 5. Controller Input Engine

#### Aufteilung (Empfehlung)
| Schicht | Ort | Verantwortung |
|---|---|---|
| Rohinput | **Rust** (`ichi-core::input`) | Geräte erkennen, Buttons/Achsen pollen (≈ 120 Hz), Deadzones, Repeat-Logik (Halten → Wiederholung) |
| Semantische Aktionen | **Rust** | Mapping auf einen festen Satz `Action` = `NavUp/Down/Left/Right, Confirm, Back, Menu, Search, TabPrev/Next, PagePrev/Next, Home`. Gemeldet als Event `input_action{action, source: gamepad\|keyboard, repeat}` |
| Tastatur/Maus | **Frontend** | Tastatur wird im Frontend auf **dieselben** `Action`s gemappt (Pfeile, Enter, Esc …). Danach gibt es für die UI nur noch Aktionen. |
| Fokusmanagement | **Frontend** (`shared/focus`) | Fokusgraph aus registrierten fokussierbaren Elementen, räumliche Navigation (nächster Nachbar in der jeweiligen Richtung) mit Überschreibungen pro Container, Fokus-Gedächtnis pro Ansicht |
| Back-Stack | **Frontend** | Stack aus `{route, focusId, scroll}`. `Back` holt den letzten Eintrag zurück und stellt den Fokus wieder her. Modale Dialoge legen einen eigenen Rahmen an. Ist der Stack leer, passiert in Fullscreen nichts bzw. es erscheint ein Bestätigungsdialog. |

**Warum Rohinput in Rust und nicht über die Gamepad-API von WebView2:**
- **[A]** Die Gamepad-API im WebView2 liefert nur bei fokussiertem Fenster Daten und braucht eine erste Nutzerinteraktion. Rust (XInput bzw. Windows.Gaming.Input) ist davon unabhängig.
- Ein späterer „Zurück zu ICHI“-Shortcut aus dem Spiel heraus ist nur in Rust möglich.
- Deadzone- und Repeat-Logik liegen an einer Stelle und sind ohne UI testbar.

**Kosten**: Jede Aktion ist ein IPC-Event, ein Latenzzuschlag von wenigen ms [A, wird in Spike S1 gemessen].

**Pflicht-Gating**: Läuft ein Spiel im Vordergrund oder hat ICHI keinen Fokus, werden **keine** Aktionen an die UI gesendet. Sonst navigiert ICHI im Hintergrund mit, während der Nutzer spielt. Ausnahme ist eine spätere, ausdrücklich definierte Aktivierungskombination.

**Crate-Wahl**:
- Empfehlung: `gilrs`. Es ist plattformübergreifend, unterstützt unter Windows Windows.Gaming.Input und optional XInput [A] und hat ein Mapping für viele Controller.
- Alternative: das `windows`-Crate mit XInput direkt. Das ist minimal, kann aber nur Xbox-kompatible Controller.

**Zu prüfende Risiken**:
- **[A]** Doppelte Eingaben über den virtuellen Controller von Steam Input.
- **[A]** Der Guide-/Xbox-Button wird von der Game Bar abgefangen und ist nicht zuverlässig nutzbar.
- **[A]** Unklar, ob Windows.Gaming.Input in Win32-Apps im Hintergrund liefert.

Fällt S1 negativ aus, ist der Fallback die Gamepad-API im Frontend hinter **derselben** `Action`-Schnittstelle. Die Schnittstelle zur UI ändert sich dann nicht.

### 6. Persistenz und Offline-Fähigkeit

- **Empfehlung: `rusqlite` mit Feature `bundled`**, dazu eingebettete SQL-Migrationen (`rusqlite_migration`, oder ein eigener Runner mit nummerierten `.sql`-Dateien und `PRAGMA user_version`; das sind etwa 30 Zeilen).
  - Eine Schreib-Verbindung läuft auf einem dedizierten Thread bzw. hinter einem Mutex, angesprochen über `spawn_blocking`.
  - `PRAGMA journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout`.
  - Lesezugriffe teilen sich dieselbe Verbindung. Ein Pool ist bei einem einzelnen Desktop-Nutzer unnötig.
- Alternativen:
  - `sqlx` (async, Compile-Time-Query-Checks): Das bringt eine Build-Zeit-DB bzw. `sqlx prepare` und mehr Komplexität, ohne dass Asynchronität bei lokaler SQLite echten Nutzen hat.
  - `diesel`: ORM-Overhead und schwerere Migrationen für ein kleines Schema.
  - `tauri-plugin-sql`: SQL im Frontend, verletzt die Grenze aus Abschnitt 1. **Abgelehnt.**
- **Migrationen**:
  - Nur vorwärts, versioniert und im Binary eingebettet. Vor jeder Migration wird eine **Sicherungskopie** angelegt (`ichi.db.bak-<version>`).
  - Ist das Schema neuer als das Binary (Downgrade), startet die App im Nur-Lese-Modus mit Hinweis, statt Daten zu beschädigen.
- **Speicherorte**:
  - Datenbank: Tauri `app_data_dir` (`%APPDATA%\<identifier>\`) [F, Tauri-Pfad-API]
  - Artwork-Cache: `app_cache_dir` (`%LOCALAPPDATA%\<identifier>\`); darf gelöscht werden, wird neu aufgebaut
  - Nutzer-Artwork: `app_data_dir\artwork\`
  - Logs: `app_log_dir`
- **Artwork-Cache**:
  - Dateiname ist der `sha256(url)`; Metadaten liegen in der Tabelle `artwork`.
  - Download erfolgt nachrangig, begrenzt parallel (4) und nur bei Netz. Fehler werden nur protokolliert.
  - Auslieferung an die WebView über das Asset-Protokoll, dessen Scope **nur** auf Cache- und Artwork-Verzeichnis beschränkt ist. Alternative ist ein eigenes URI-Schema `ichi-img://<artworkId>`, das sauberer ist, weil keine Pfade die UI erreichen. Entscheidung in ADR-0010.
- **Offline-Verhalten**:
  - Alle Kernfunktionen arbeiten ohne Netz: Bibliothek, Scan, Start, Sessions, Bearbeiten.
  - Netz wird nur für den Artwork-Download gebraucht (und später für optionale APIs).
  - Kein Start-Blocker durch Netzwerkaufrufe; keine Timeouts auf dem UI-Pfad.
  - Fehlendes Artwork zeigt einen generierten Platzhalter mit Titel.

### 7. Modulstruktur, Qualitätsattribute, Risiken

#### Module und Abhängigkeitsrichtung
`ichi-app` → `ichi-core::{library, launch, sessions, artwork, input}` → `ichi-core::{store, adapters}` → `ichi-core::domain`
- `domain` hängt von nichts ab, ist reine Logik (Normalisierung, Merge-Regeln) und zu 100 % unit-testbar.
- `adapters` kennt `store` nicht und liefert nur Snapshots.
- `library` ist die einzige Stelle, die Adapter-Snapshots in die DB schreibt.
- Hintergrund-Tasks (Scan beim Start und auf Anforderung, Session-Polling, Input-Polling, Artwork-Download) startet `ichi-app` beim Setup; sie enden über ein gemeinsames `CancellationToken`. Es gibt keinen Windows-Dienst und keinen Autostart im MVP.

#### Qualitätsattribute (Zielwerte, [A] vorläufig)
| Attribut | Ziel |
|---|---|
| Startzeit | UI sichtbar in < 1,5 s mit gecachter Bibliothek. Der Scan läuft danach im Hintergrund. |
| Scan | Steam + Epic mit 500 Installationen in < 3 s |
| Input-Latenz | Button → Fokuswechsel < 50 ms (p95) |
| Session-Genauigkeit | Start/Ende ±5 s bei Ende durch den Prozess. Verlust bei ICHI-Absturz ≤ 60 s. |
| Fehlerisolation | Ein defekter Adapter oder ein defektes Manifest hat keinen Einfluss auf andere Plattformen. |
| Sicherheit | minimale Tauri-Capabilities, strikte CSP, keine Remote-Inhalte in der WebView außer Bildern aus dem Cache, URI-Whitelist |
| Wartbarkeit | `ichi-core` ohne Tauri testbar; Adapter-Tests mit Fixture-Ordnern |
| Upgradefähigkeit | versionierte Migrationen mit Backup. IPC-Typen generiert und im CI geprüft. |

#### Top-Risiken
1. **Session-Zuordnung bei Launcher-Starts** (hoch): Launcher-Stubs, Anti-Cheat, Spiele außerhalb des Installationsordners, mehrere Exes, Zeitverzögerung durch Launcher-Updates/Login. Gegenmaßnahme: Spike S2, Ausschlusslisten, Entprellung, Konfidenzfeld, manuelle Korrektur später.
2. **Controller-Input** (hoch): Verhalten bei Fokus und Hintergrund, Steam-Input-Doppelungen, Guide-Button, Latenz über IPC. Gegenmaßnahme: Spike S1. Die `Action`-Schnittstelle ist so geschnitten, dass die Implementierung austauschbar ist.
3. **Undokumentierte Epic-Daten** (mittel): Format- und Pfadänderungen ohne Ankündigung. Gegenmaßnahme: tolerante Parser, Fixtures echter Dateien, Fehlerisolation, klarer Adapter-Status in der UI.
4. **Falsche Identitätszusammenführung** (mittel): Gegenmaßnahme: konservative Regel, Vorschläge statt Auto-Merge, Overrides.
5. **Fullscreen-Fensterverhalten** (mittel): Fokus nach Spielende zurückgewinnen, Interaktion mit exklusivem Vollbild, Fokus-Stehlen-Schutz von Windows (`SetForegroundWindow`-Einschränkungen) [A].
6. **Reifegrad von `tauri-specta`/`ts-rs`/`gilrs` mit Tauri 2** (niedrig–mittel): Gegenmaßnahme: Spike S3.

#### Spikes vor der Festlegung (isoliert, wegwerfbar, je ≤ 2 Tage)
| ID | Frage | Ergebnis / Abbruchkriterium |
|---|---|---|
| S1 | Controller-Input mit `gilrs` (WGI und XInput) gegen die WebView2-Gamepad-API: Funktioniert er ohne Fokus? Wie hoch ist die Latenz über IPC? Gibt es Doppel-Input bei laufendem Steam? Ist der Guide-Button nutzbar? | Messwerte p50/p95, Matrix getesteter Controller (Xbox, DualSense, 8BitDo [A]), Empfehlung für ADR-0008 |
| S2 | Starten und Erkennen von 10 Testspielen (5 Steam, 3 Epic, 2 lokal), darunter einem mit Anti-Cheat und einem mit Launcher-Stub. ICHI wird per Task-Manager beendet, aus einer IDE gestartet und regulär geschlossen; das Spiel muss jedes Mal weiterlaufen. | Zuordnungsquote, Fehlerfälle, Empfehlung für ADR-0007 |
| S3 | Tauri-2-Skelett mit `ts-rs` gegen `tauri-specta`: Generierung, Events, Fehler-Enum, CI-Check | Empfehlung für ADR-0003 |
| S4 (optional) | Epic-Manifeste und Steam-Manifeste auf 2–3 echten Systemen einsammeln (anonymisiert) als Test-Fixtures, und `steamlocate` bewerten | Fixtures, Liste der Feldvarianten |

### 8. Notwendige ADRs

| Nr. | Titel | Frage | Empfehlung | Dringlichkeit |
|---|---|---|---|---|
| 0001 | Architekturstil und Prozessmodell | Monolith, Prozessgrenzen Core/WebView, kein Dienst, Lifecycle | Tauri-2-Monolith; Logik nur in Rust; WebView reine Präsentation | **sofort** |
| 0002 | Repository- und Crate-Struktur | Ein Crate oder ein Workspace? Wie ist das Frontend geschnitten? | Workspace mit `ichi-core` + `ichi-app`; Frontend `shared/desktop/fullscreen` mit Import-Grenzen | **sofort** |
| 0003 | IPC-Vertrag und Typ-Sharing | Commands/Events/Channels, Fehlermodell, Generierung | Command = Abfrage/Befehl, Event = ID-Invalidierung; `ts-rs` (oder `tauri-specta` nach S3) | **sofort** (nach S3) |
| 0004 | Kanonisches Domänenmodell und Identitätsauflösung | Entitäten, Schlüssel, Merge/Split-Regeln | Modell aus Abschnitt 2; konservatives Auto-Merge + Overrides | **sofort** |
| 0005 | Persistenz und Migrationen | DB-Crate, Migrationen, Speicherorte, Backup | `rusqlite` bundled, eingebettete SQL-Migrationen, Backup vor Migration | **sofort** |
| 0006 | Plattformadapter-Vertrag und Fehlerisolation | Trait, Snapshot/Delta, sync/async, Fehlerstatus | synchroner Trait, Snapshot, Reconciliation zentral, `missing` nur nach erfolgreichem Scan | hoch |
| 0007 | Launch und Session-Tracking | Launch-Wege, Prozess-Zuordnung, Recovery, „nie beenden“ | URI/Exe, Polling 3 s, Pfadzuordnung, Heartbeat, PID+Startzeit | hoch (nach S2) |
| 0008 | Controller-Input-Architektur | Wo liegt Rohinput? Aktionssatz, Gating, Fokus, Back-Stack | Rohinput und Aktionen in Rust, Fokus und Back-Stack im Frontend | hoch (nach S1) |
| 0009 | UI-Kompositionen und Fenstermodell | Ein Fenster oder zwei? Wie wird der Modus gewechselt? | ein Fenster, zwei lazy geladene Wurzeln | hoch |
| 0010 | Artwork-Cache und Bildauslieferung | Asset-Protokoll oder eigenes Schema? Cache-Größe? | Cache in `app_cache_dir`; eigenes `ichi-img://`-Schema bevorzugt | mittel |
| 0011 | Sicherheitsmodell | Capabilities, CSP, URI-Whitelist, Umgang mit Exe-Pfaden | minimal-privilegiert, keine Shell-/FS-Plugins im Frontend | mittel (vor dem ersten Release) |
| 0012 | Logging, Fehler und Diagnose | Log-Format, Rotation, Fehlerkatalog | `tracing` + Datei-Rotation in `app_log_dir`, stabile Fehlercodes | mittel |
| später | Distribution und Updates | Installer, Signierung, Updater | NSIS + `tauri-plugin-updater` mit Signatur | vor Beta |
| später | Cloud/Sync, Online-APIs, Telemetrie | Opt-in-Mechanik, Schlüsselverwaltung | erst nach MVP | niedrig |

### 9. MVP-Scope (technische Sicht) und erste Aufgabe

#### MVP – drin
- Steam- und Epic-Spiele lesen (nur installierte, lokal); lokale Spiele manuell hinzufügen
- kanonische Bibliothek mit Auto-Merge bei Eindeutigkeit plus manuellem Merge/Split
- Spiele starten (Steam/Epic per URI, lokal per Exe)
- Session-Tracking mit Spielzeit pro Spiel, Recovery nach einem Neustart von ICHI
- Desktop-UI: Bibliotheksraster/-liste, Detailansicht, Suche/Filter
- Fullscreen-UI: Raster, Detailansicht, Start, vollständig per Controller bedienbar (Fokus, Back-Stack)
- Artwork: Steam lokal bzw. per CDN, sonst Platzhalter; Nutzer kann eigenes Bild setzen
- Offline vollständig nutzbar; Logs; Adapter-Status sichtbar

#### MVP – bewusst draußen
- Besitzlisten über APIs (Steam Web API, Epic)
- weitere Plattformen
- Installieren/Deinstallieren
- Achievements, Freunde
- In-Game-Overlay
- Cloud-Sync
- Metadaten-Provider
- Autostart/Tray
- Updater (Entscheidung vor Beta)

#### Erste Implementierungsaufgabe: „Walking Skeleton: Steam-Bibliothek lesbar anzeigen“
Vertikaler Durchstich durch alle Schichten, ohne Launch, Input und Fullscreen. Er beweist Struktur, IPC, Typ-Sharing, Persistenz und das Adaptermuster. Für einen einzelnen Agenten kann er in T1a (Skelett + DB + IPC) und T1b (Steam-Adapter + Liste) geteilt werden.

**Inhalt:**
- Cargo-Workspace mit `ichi-core` + `ichi-app`; Vite/React/TS-Frontend mit `shared/` und `desktop/`; `fullscreen/` als leere Wurzel
- SQLite mit Migration 0001: `game`, `edition`, `platform_listing`, `installation`, `adapter_status`
- Trait `PlatformAdapter` und Steam-Adapter (`detect` + `scan`)
- `library::reconcile`: legt pro neuem Listing Game und Default-Edition an, noch ohne Titel-Merge
- Command `library_list` und Event `library_changed`; Typen generiert
- Desktop-Ansicht: einfache Liste mit Titel und Plattform, Leer- und Fehlerzustand

**Akzeptanzkriterien:**
1. `cargo test -p ichi-core` läuft ohne Tauri und ohne echtes Steam grün und enthält Fixture-Tests für den Steam-Adapter:
   - normaler Fall
   - zwei Bibliotheksordner
   - fehlerhaftes `.acf` (wird übersprungen, Rest wird geladen)
   - `libraryfolders.vdf` fehlt
   - Steam nicht installiert, was `Availability::NotInstalled` ergibt und keinen Fehler
2. Ein zweiter Scan mit unverändertem Fixture erzeugt **keine** neuen Datensätze (Idempotenz über `(platform, external_id)`).
3. Verschwindet ein Spiel aus dem Fixture, wird die Installation nach einem erfolgreichen Scan zu `missing`. Bei einem fehlgeschlagenen Scan bleibt der Zustand unverändert.
4. Eine Migration auf leerer DB funktioniert; der erneute Start mit existierender DB lässt die Migration nicht noch einmal laufen. Vor der Migration existiert ein Backup, falls die DB nicht leer war.
5. Die App startet unter Windows 11 und zeigt installierte Steam-Spiele innerhalb von 3 s nach Fensteröffnung.
   - Ohne Steam erscheint ein Leerzustand mit Hinweis.
   - Bei einem Adapterfehler erscheint ein Fehlerhinweis, und die App bleibt bedienbar.
6. Die TS-Typen für `library_list` sind generiert. Ein CI- bzw. Skript-Check schlägt fehl, wenn sie veraltet sind.
7. Das Frontend hat keine Tauri-Capability außer den eigenen Commands (`core:default` + App-Commands). Es gibt kein FS-, Shell- oder SQL-Plugin.
8. `ichi-core` hat keine Abhängigkeit auf `tauri`, geprüft mit `cargo tree -p ichi-core`.
9. Der Start der App erfolgt ohne Netzwerk fehlerfrei.

---

## Alternativen

| Thema | Alternative | Grund für Zurückstellung |
|---|---|---|
| Struktur | ein einziges Crate | Die Grenze Core/Tauri wird nicht erzwungen, und der Core ist schlechter ohne Tauri testbar. Die zusätzlichen Kosten eines zweiten Crates sind minimal. |
| Struktur | ein Crate pro Adapter/Modul | Überabstraktion für den MVP. Ein späteres Herauslösen bleibt möglich. |
| UI | zwei Fenster oder zwei separate Frontend-Builds | Zustandssynchronisation, Speicher und Fokuswechsel als Mehraufwand ohne Nutzen |
| Typ-Sharing | `tauri-specta` | Ist es nach S3 stabil, wird es bevorzugt, weil es auch die Wrapper erzeugt. |
| DB | `sqlx`, `diesel`, `tauri-plugin-sql` | siehe Abschnitt 6 |
| Input | komplett im Frontend (Gamepad-API) | einfacher, aber nach [A] fokusabhängig und ohne globale Aktivierung. Bleibt Fallback hinter derselben Schnittstelle. |
| Sessions | Prozess-Events über ETW/WMI statt Polling | genauer und sparsamer, aber komplexer und teils mit Admin-Rechten [A]. Polling alle 3 s reicht für Spielzeit. |
| Sessions | Spiele im Job-Objekt von ICHI starten | Bricht die Leitplanke „nie beenden“, wenn der Job geschlossen wird, und funktioniert ohnehin nicht für Launcher-Starts. **Abgelehnt.** |
| Identität | aggressive Fuzzy-Titel-Merges | Falsch-Merges sind schwer zu bemerken und zu korrigieren |
| Epic | inoffizielle Auth (wie Legendary) für Besitzlisten | Rechtliches, ToS- und Wartungsrisiko. Nicht im MVP, Produktentscheidung. |

---

## Auswirkungen und Risiken

- **Komplexität**: bewusst niedrig. Es gibt 2 Crates, 3 Adapter, keinen Async-Trait, einen DB-Zugang und eine Fensterinstanz. Die größte Eigenkomplexität stecken in der Session-Zustandsmaschine und im Fokus-Engine. Beide sind isoliert und ohne UI testbar.
- **Wartbarkeit**: Adapter sind reine Snapshot-Funktionen, getestet mit Fixtures. Ändern sich Formate, betrifft das genau ein Modul.
- **Sicherheit**:
  - Es werden lokale Dateien fremder Programme gelesen (nur lesend).
  - Gestartet werden Exe-Pfade, die der Nutzer ausgewählt hat, und URIs aus einer Whitelist.
  - Die WebView hat keine Systemrechte.
  - Spätere Online-Schlüssel (Steam Web API) müssen in Windows Credential Manager/DPAPI liegen und nicht im Klartext in der DB [A, eigener ADR].
- **Performance**:
  - Das Polling alle 3 s ist billig [A, sysinfo-Overhead in S2 messen].
  - Das Input-Polling mit 120 Hz läuft nur bei fokussiertem ICHI.
  - Artwork-Downloads sind gedrosselt.
- **Offline**: Alles außer dem Artwork-Download funktioniert vollständig offline.
- **Migration**: Ein neues Repo braucht keine Datenmigration. Künftige Schemaänderungen laufen über versionierte Migrationen mit Backup; Downgrade führt in den Nur-Lese-Modus.

---

## Umsetzungsschritte (priorisiert)

1. Spikes S3 (Toolchain/Typen) und S4 (Fixtures sammeln) durchführen; parallel ADR-0001, 0002, 0004 und 0005 als Entwurf schreiben.
2. Aufgabe T1 „Walking Skeleton Steam“ umsetzen (Core Developer: `crates/ichi-core`, `src-tauri`; Frontend Developer: `frontend/src/shared/ipc`, `frontend/src/desktop`).
3. Spike S2 durchführen, danach ADR-0007, dann Epic-Adapter, lokale Spiele, Launch und Sessions.
4. Spike S1 durchführen, danach ADR-0008, dann Input-Engine und Fokus/Back-Stack und anschließend die Fullscreen-Wurzel.
5. Identitätsauflösung (Titel-Merge, Overrides, Merge/Split-UI), dann Artwork (ADR-0010).
6. Sicherheits-Review (ADR-0011) und Logging (ADR-0012) vor dem ersten internen Build.
7. `docs/ARCHITECTURE.md` und `docs/TERMINOLOGY.md` aus diesem Bericht ableiten, nach Beschluss durch den Menschen.

---

## Test- und Abnahmekriterien (übergreifend)

- **Adapter**: Fixture-Tests je Adapter für folgende Fälle:
  - Normalfall
  - mehrere Bibliotheken
  - beschädigte Einzeldatei
  - fehlende Wurzel
  - Unicode-Titel und -Pfade
  - Pfade mit Leerzeichen
  - Laufwerke ≠ C:
- **Reconciliation**:
  - Idempotenz
  - `missing` nur nach erfolgreichem Scan
  - Overrides überleben einen erneuten Scan
  - Merge und anschließender Split stellen die ursprüngliche Zuordnung inklusive Sessions wieder her
- **Identität**:
  - Tabelle mit Positiv- und Negativpaaren für die Titelnormalisierung (z. B. „DOOM“ vs. „DOOM Eternal“; „Spiel™“ = „Spiel“; „Spiel: GOTY Edition“ wird als Vorschlag behandelt, nicht als Auto-Merge)
- **Sessions** (Unit-Tests der Zustandsmaschine mit simulierten Prozess-Snapshots):
  - Start-Timeout
  - Übergabe vom Launcher-Stub an die Spiel-Exe
  - Entprellung
  - PID-Wiederverwendung mit anderer Startzeit führt zum Ende der alten Session
  - Recovery nach Neustart
- **Leitplanke „nie beenden“** (manueller bzw. E2E-Test auf Windows 11):
  - ICHI regulär schließen, per Task-Manager beenden und aus einer IDE gestartet beenden: Das Spiel läuft jeweils weiter.
  - Die Session wird beim nächsten ICHI-Start korrekt fortgeführt oder geschätzt beendet.
- **Input**:
  - Mapping Rohinput → Aktion inklusive Deadzone und Repeat ist unit-getestet.
  - Fokus-Engine ist getestet (räumliche Navigation in Raster und Liste, Fokus-Gedächtnis, Back-Stack mit Modal).
  - Gating: keine Aktionen, solange ICHI keinen Fokus hat.
- **Offline**: Start, Scan, Start eines Spiels und Bearbeiten funktionieren ohne Netzwerkadapter.
- **Migration**: Upgrade von jeder früheren Schema-Version per Test-Fixture-DB; das Backup existiert; Downgrade führt in den Nur-Lese-Modus.

---

## Dokumentation

| Dokument | Status |
|---|---|
| dieser Bericht (`architect-report.md`) | Entwurf, außerhalb des Repos |
| `docs/ARCHITECTURE.md`, `docs/TERMINOLOGY.md` | fehlen; nach Beschluss anlegen |
| ADR-0001 bis ADR-0012 | fehlen; Entwürfe nach Abschnitt 8 |
| PRD, ROADMAP | fehlen; Verantwortung liegt beim Produkt bzw. Menschen. Die Annahmen [P1]–[P6] müssen dort bestätigt werden. |

---

## Offene Entscheidungen (menschlich)

1. **MVP-Plattformen** [P1]: Steam, Epic und lokal? Oder nur Steam und lokal zuerst, Epic erst nach Spike S4? Kommt GOG oder Xbox schon in den MVP?
2. **Nur installierte oder auch besessene Spiele** [P2]: Sollen nicht installierte Steam-Spiele über die Web API (API-Key/Login durch den Nutzer, Online) im MVP erscheinen? Für Epic wäre das nur inoffiziell möglich. Ist das grundsätzlich akzeptabel?
3. **Tracking extern gestarteter Spiele** [P3]: Soll ICHI Spielzeit auch erfassen, wenn das Spiel nicht über ICHI gestartet wurde (nur solange ICHI läuft)? Das berührt Datenschutz und Erwartungen.
4. **Schließverhalten** [P4]: Soll das Fenster-X ICHI beenden oder in den Tray legen? Gibt es Autostart mit Windows? Beides beeinflusst die Vollständigkeit des Session-Trackings stark, weil Tracking nur bei laufendem ICHI erlaubt ist.
5. **Metadaten und Artwork-Provider** [P5]: Bleibt der MVP ohne externen Provider, mit Platzhaltern für Epic und lokale Spiele? Oder kommt SteamGridDB oder IGDB hinzu? Das braucht API-Schlüssel und Cloud-Kontakt, also eine Opt-in-Entscheidung.
6. **Fullscreen-Modus als Fenster**: Startet er im selben Fenster per Umschaltung oder als eigener Startmodus (z. B. `ichi.exe --fullscreen` für den Betrieb am Wohnzimmer-PC)? UX-Frage für den Creative Director.
7. **Rechtliche Freigabe**: Dürfen undokumentierte lokale Launcher-Dateien gelesen und halboffizielle Steam-CDN-Bilder genutzt werden?
