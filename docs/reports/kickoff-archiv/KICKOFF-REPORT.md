# ICHI – Foundation Kickoff-Bericht

Stand 2026-12-08 · Project Coordinator · Status: **zur Freigabe**

Quellen (alle außerhalb des Repos, in diesem Ordner):
- `architect-report.md`: Architekturvorschlag
- `architect-addendum.md`: Nachtrag nach dem Abgleich mit dem Design
- `creative-report.md`: Design- und UX-Konzept

Kein Bestandteil ist beschlossen. Am Repo wurde nichts geändert.

---

## 1. Repository-Bestandsaufnahme

| Prüfpunkt | Befund |
|---|---|
| Git | `%USERPROFILE%/orca/projects/ICHI`, Branch `master`, sauber, kein Remote |
| Historie | 1 Commit `84c6443 Initial commit`, **ohne Dateien** |
| Worktrees | 7 Rollen-Worktrees (`Joe/architect`, `Joe/creative-director`, `Joe/core-developer`, `Joe/frontend-dev`, `Joe/QA-Engineer`, `Joe/Code-Reviewer`, `Joe/Project-Coordinator`), alle auf `84c6443`, alle leer |
| Dokumentation | keine (kein PRD, ROADMAP, ARCHITECTURE, TERMINOLOGY) |
| ADRs | keine |
| Konfiguration und Abhängigkeiten | keine (kein `Cargo.toml`, `package.json`, `tauri.conf.json`) |
| Implementierung | keine |
| Leitplanken | nur die Rollenprofile in `%USERPROFILE%\Downloads\ICHI_Agenten\`, außerhalb des Repos |

Folge: Alle Aussagen beider Fachagenten beruhen auf den Leitplanken der Rollenprofile und auf markierten Annahmen. Ein PRD fehlt.

---

## 2. Architekturvorschlag (Architect)

- **Stil:** Tauri-2-Desktop-Monolith. Die gesamte Logik liegt in Rust. Die WebView ist reine Präsentation, ohne Dateisystem-, Shell- oder SQL-Zugriff.
- **Struktur:** Cargo-Workspace mit
  - `crates/ichi-core`: Bibliothek **ohne** Tauri-Abhängigkeit (Domäne, Store, Adapter, Launch, Sessions, Artwork, Input)
  - `src-tauri` (`ichi-app`): dünne Shell
  - Frontend: **ein Fenster, zwei lazy geladene Wurzeln** (`desktop/`, `fullscreen/`) über `shared/`, mit Import-Grenzen per ESLint
- **IPC:**
  - Commands für Abfragen und Befehle mit stabilem `IpcError`-Code
  - Events tragen IDs; einzige Ausnahme ist `game_status_changed`, das den Status vollständig mitliefert
  - Typen werden mit `ts-rs` generiert, oder mit `tauri-specta`, falls es sich in Spike S3 als stabil erweist
- **Domänenmodell:**
  - Entitäten: `Game` → `Edition` → `PlatformListing` (UNIQUE `platform, external_id`) → `Installation`, dazu `Session`, `Artwork` und feldweise `Metadata`
  - Spielzeit wird abgeleitet, nicht gespeichert
  - Identität: Auto-Merge nur bei Eindeutigkeit, Overrides durch den Nutzer, reversibel
- **Adapter:**
  - synchroner Trait `detect / scan / launch_spec / process_hints`, Snapshot statt Delta, zentrale Reconciliation
  - Ein fehlgeschlagener Scan setzt nie etwas auf `missing`
  - Steam: Registry → `libraryfolders.vdf` → `appmanifest_*.acf` [Fakt]
  - Epic: `ProgramData\…\Manifests\*.item`, **undokumentiert** [Annahme]
  - Lokal: manuell ausgewählte Exe
- **Launch und Sessions:**
  - Steam und Epic werden per URI aus einer Whitelist gestartet, lokale Spiele detached ohne Handle
  - Prozess-Polling alle 3 s, Zuordnung über das Installationsverzeichnis
  - Heartbeat alle 60 s, Recovery über PID plus Startzeit
  - **Kein Code-Pfad, der fremde Prozesse beendet**
- **Input:**
  - Rohinput und semantische Aktionen laufen in Rust (`gilrs`, Spike S1); Fokus und Back-Stack im Frontend
  - Events `input_action{action, phase: down|up|repeat|hold, source, deviceId}`, `input_axis`, `input_device{family}`
  - Gating: keine Events, wenn ICHI nicht im Fokus ist
- **Persistenz:**
  - `rusqlite` (bundled), WAL, eingebettete Vorwärts-Migrationen mit Backup; ist die DB neuer als das Binary, startet die App im Nur-Lese-Modus
  - Artwork-Cache mit `image`-Crate: Maße, Dominanzfarbe, Alpha, 300-w-Thumb; Auslieferung über `ichi-img://`
  - Vollständig offline nutzbar, außer dem Artwork-Download
- **Spikes (je ≤ 2 Tage):**
  - S1 Controller-Input
  - S2 Launch und Session-Zuordnung plus Vordergrund-Quote
  - S3 Typ-Toolchain plus Frameless/Snap
  - S4 echte Manifest-Fixtures plus `localconfig.vdf`

## 3. Design- und UX-Konzept (Creative Director)

- **Leitidee „Der Horizont“:** 一 wird nur funktional eingesetzt: als Signet, als Auswahlmarke, als Fortschrittslinie und als Horizontlinie im Fullscreen-Home. Die UI ist ruhig und warm-dunkel; die Farbe kommt aus dem Artwork.
- **Tokens:**
  - Sumi-Flächenskala mit 4 Stufen; einziger Akzent ist Shu-Zinnober `#F0603A` mit dunklem On-Accent-Text
  - WCAG-Kontraste sind berechnet; der Doppel-Fokusring bleibt auf jedem Artwork sichtbar
  - Schrift: Inter Variable (OFL, lokal gebündelt) plus Windows-CJK-Fallbacks
  - je eine Typo-Skala für Desktop und Fullscreen (Fullscreen ≥ 22 px bei 1080p, skaliert mit `clamp(0.75, …, 2)`)
  - Motion-Budget: nur `transform` und `opacity`, kein Live-Blur, keine Endlosanimationen
- **Desktop:**
  - Bibliothek als Startbereich, Navigationsleiste, Suche per `Ctrl+K`, Filterchips (Quelle ODER, Status, Favoriten)
  - Game Center mit genau einer Primäraktion; Zeilen ohne Daten werden nicht gerendert
- **Fullscreen:**
  - Tabs Home (Horizont-Shelves) und Bibliothek (Raster), dazu Game Center, Filter-Sheet, Quick-Menü und Verlassen-Dialog
- **Controller:**
  - Es gibt immer genau einen Fokus. Fokusregionen, kein Wrap, Spalten- und Shelf-Gedächtnis, Wiederherstellung über stabile `gameId`
  - Back-Priorität: Overlay → Dialog → Eingabe → Stack → Fokus auf Default → Verlassen-Dialog. `back` beendet ICHI **nie** direkt.
- **Spielzustände:** `ready`, `notInstalled`, `launching`, `running`, `error`, `unavailable`, `missing`, jeweils mit eigener Primäraktion. Kein „Spiel beenden“.
- **Akzeptanzkriterien:** 25 prüfbare Kriterien (AK-V/D/F/S/A), u. a.:
  - Suche ≤ 16 ms bei 2.000 Spielen
  - ≥ 55 fps beim Halten des D-Pads
  - immer genau ein Fokus

## 4. Integrationsprüfung und offene Architekturentscheidungen

### 4a. Im Abgleich bereits aufgelöst (Nachtrag des Architects)

| Reibung | Auflösung |
|---|---|
| Input-Vertrag ohne Phasen und Gerätefamilie | Phasen, Achse und Geräte-Event übernommen. `Home` und `Search` gestrichen. `quickLaunch` ist `confirm` in Phase `hold`. Werte konfigurierbar. |
| Kein gepushter Spielstatus | Status wird im Core als reine Funktion abgeleitet; Event `game_status_changed`. Fehlercodes kommen aus dem Core, die lesbaren Texte aus dem Sprachkatalog im Frontend. |
| Launch-Timeout 120 s gegen 90 s | 90 s führen zu `error`. Erscheint der Prozess später doch, wird der Status trotzdem `running`. |
| Artwork-Anforderungen | Maße, Dominanzfarbe, Alpha und 300-w-Thumb im MVP. Vorgerechneter Blur nicht im MVP, stattdessen CSS-Blur auf dem Thumb. |
| Spielzeit beim Erststart leer | Steam-Werte aus `localconfig.vdf` als Startwert [Annahme, S4]. Epic nur über ICHI-Sessions. Werte werden nie addiert, sonst wird doppelt gezählt. |
| Rückkehr in den Vordergrund | Best effort mit `set_focus`, sonst blinkt die Taskleiste. Keine Tricks gegen die Foreground-Sperre. Gemessen wird in S2. |
| Moduswechsel ohne Zustandsverlust | passt zum Ein-Fenster-Modell, sofern der Navigationszustand je Modus im gemeinsamen Store liegt |

### 4b. Noch offen: Produktentscheidungen (nur du)

| # | Frage | Widerspruch | Empfehlung Coordinator |
|---|---|---|---|
| E1 | **Plattformübergreifendes Zusammenführen im MVP?** | Architect: Auto-Merge plus Merge/Split. CD: eine Karte pro Quelle, Merge nicht im MVP. | **Modell kanonisch anlegen, im MVP aber 1 Listing = 1 Game.** Merge/Split kommt nach dem MVP. Spart die riskanteste Heuristik, ohne Umbau. |
| E2 | **Nur installierte oder auch besessene Spiele?** | Architect: nur installiert. CD plant `notInstalled`, Filter und „Installieren“ (Übergabe an den Launcher). | Nur installiert im MVP. Das Enum behält `notInstalled`. Die Steam-Besitzliste über die Web API kommt später als Opt-in. |
| E3 | **MVP-Plattformen** | Architect: Steam, Epic, lokal. CD-Texte und -Filter nennen auch GOG, Xbox und EA. | Steam, Epic und lokal. Der CD passt Texte und Filter an. Epic hängt am Ergebnis von S4. |
| E4 | **Schließverhalten, Tray, Autostart** | Architect: Fenster-X beendet ICHI, kein Autostart. CD: „Mit Windows starten“, ICHI bleibt im Hintergrund. | Fenster-X beendet ICHI, kein Autostart im MVP. Folge: Spielzeit wird nur erfasst, solange ICHI läuft (bei Steam teilweise über `localconfig.vdf` aufgefangen). |
| E5 | **Spielzeit extern gestarteter Spiele erfassen?** | – | Ja, nur lokal gespeichert. |
| E6 | **Externe Artwork- und Metadaten-Provider (SteamGridDB, IGDB)?** | – | Nein im MVP. Epic und lokale Spiele bekommen das generierte Fallback-Cover. |
| E7 | **Rechtliche Freigabe:** undokumentierte Launcher-Dateien lesen, Steam-CDN-Bilder nutzen, Plattformlogos zeigen | – | Bitte klären. Fallback für Logos ist ein Textlabel. |
| E8 | **Back-Stack-Regeln und Hold-Gesten als produktweiter Grundsatz** (CD O-7, O-8) | – | Annehmen. Hold-Gesten abschaltbar. |

### 4c. Noch offen: technische Entscheidungen (nach Spikes, ADR-Entwürfe nötig)

- ADR-0001 bis 0005 können sofort entworfen werden: Stil, Struktur, IPC, Domäne, Persistenz.
- ADR-0006 bis 0012 folgen nach den Spikes: Adapter, Launch/Session, Input, Fenster, Artwork, Sicherheit, Logging.
- **Kleiner Restkonflikt Architect ↔ CD:** `confirm` soll beim Drücken auslösen, aber Halten soll den Schnellstart auslösen. Vorschlag des Architects:
  - Auf Elementen mit Hold-Funktion löst `confirm` beim Loslassen aus.
  - Überall sonst löst es beim Drücken aus.
  - Der CD muss zustimmen. Ich habe dazu **noch nichts an den CD gesendet**, bis du entschieden hast.
- **Frameless-Titelleiste:** Falls S3 Probleme mit Snap Layouts zeigt, entscheidet der CD zwischen nativer Titelleiste und eigener.

## 5. Risiken und Abhängigkeiten

| Risiko | Stufe | Gegenmaßnahme |
|---|---|---|
| Session-Zuordnung bei Launcher-Starts (Stubs, Anti-Cheat, verzögerter Start) | hoch | S2, Ausschlusslisten, Entprellung, spätes `running` |
| Controller-Input: Fokus, Hintergrund, Steam-Input-Doppelungen, DualSense als Xbox erkannt, IPC-Latenz | hoch | S1. Fallback ist die Gamepad-API im Frontend hinter demselben Aktionsvertrag. |
| Epic-Daten undokumentiert | mittel | tolerante Parser, echte Fixtures (S4), sichtbarer Adapter-Status |
| Fokusmanager (Frontend) ist die komplexeste UI-Komponente | mittel | früh mit echten Daten bauen, unit-getestet |
| Vordergrund nach Spielende durch Windows begrenzt | mittel | best effort, abschaltbar, Erwartung im UX klar machen |
| Performance auf iGPU (Raster mit 500–2.000 Covern, Backdrop-Blur) | mittel | Thumbs, Virtualisierung, Motion-Budget, Messung in Design QA |
| Fehlendes PRD: alle Annahmen ungeprüft | mittel | Entscheidungen E1–E8 als PRD-Grundlage festhalten |
| Rechtlich: Logos, CDN, undokumentierte Dateien | unklar | E7 |

**Kritischer Pfad:** E1 bis E4 → ADR-0001/2/4/5 → T1 Walking Skeleton → S2 → Launch und Sessions; parallel S1 → Input und Fokus → Fullscreen.
Das Design (Tokens, Komponenten) kann sofort parallel weiterlaufen, weil es nicht von Spikes abhängt.

## 6. Empfohlener MVP-Scope

**Drin:**
- Steam und Epic (installierte Spiele, lokal gelesen), lokale Spiele manuell
- 1 Listing = 1 Game (E1)
- Starten; Session-Tracking mit Recovery; Spielzeit und „zuletzt gespielt“ (Steam-Startwert, sonst aus ICHI-Sessions)
- Desktop: Bibliothek mit Suche, Filter und Sortierung, Spieldetails mit allen Zuständen, Einstellungen (ohne Autostart), Erststart
- Fullscreen: Home (Shelves Weiterspielen und Installiert), Raster, Game Center, Filter-Sheet, Quick-Menü, Verlassen-Dialog, Hinweisleiste, vollständiger Fokusmanager
- Artwork: Steam lokal bzw. CDN (E7), generiertes Fallback, Thumbs
- offline voll nutzbar, Logs, Adapter-Status sichtbar

**Bewusst draußen:**
- Merge/Split
- Besitzlisten
- weitere Plattformen
- Installieren
- Tray und Autostart
- Metadaten-Provider
- Fullscreen-Textsuche
- Light Theme
- Achievements, Social, Store
- Overlay
- Cloud
- Updater (Entscheidung vor Beta)

**Soll, falls Zeit bleibt:**
- Listenansicht
- Covergrößen S/M/L
- Favoriten-Shelf
- Buchstaben-Index
- Schnellstart per Halten
- Artwork ändern

## 7. Nächste Entwicklungsschritte

1. **Du:** Entscheidungen E1 bis E8 treffen. Ich halte sie danach als PRD-Grundlage fest.
2. **Architect:**
   - ADR-0001, 0002, 0004 und 0005 als Entwurf schreiben
   - `docs/ARCHITECTURE.md` und `docs/TERMINOLOGY.md` anlegen, mit einer gemeinsamen Begriffsliste mit dem CD; „Quelle“ statt „Plattform“ in der UI ist noch zu klären
   - erstmals Dateien im Repo, auf `Joe/architect`
3. **Creative Director, parallel:**
   - Texte und Filter an E2 und E3 anpassen
   - der Hold- und Druck-Regel zustimmen
   - Token-JSON und Komponenten-Spezifikation für Stufe 1 liefern (Tokens, Inter, FocusRing, Button, GameCard mit Fallback)
4. **Core Developer:** Spike S3 (Toolchain) und S4 (Fixtures). Beide sind Voraussetzung für T1.
5. **T1 Walking Skeleton:** Core Developer und Frontend Developer (siehe 8)
6. **QA Engineer:** Teststrategie und Fixture-Konzept ab T1. **Code Reviewer:** Review jeder Integration nach `master`.
7. Danach S2 → Launch und Sessions; S1 → Input, Fokusmanager, Fullscreen.

## 8. Erste sinnvolle Implementierungsaufgabe

**T1 „Walking Skeleton: Steam-Bibliothek lesbar anzeigen“**
- Ein vertikaler Durchstich ohne Launch, Input und Fullscreen.
- Aufteilung:
  - T1a, Core Developer: Workspace, `ichi-core` und `src-tauri`, SQLite-Migration 0001, Trait `PlatformAdapter`, Steam-Adapter (`detect`, `scan`), `library::reconcile` (1 Listing = 1 Game), Command `library_list`, Event `library_changed`, generierte Typen
  - T1b, Frontend Developer: Vite/React/TS mit `shared/` und `desktop/`, Liste mit Titel und Plattform, Leer- und Fehlerzustand
  - Die Schreibbereiche überschneiden sich nicht.

**Voraussetzungen:**
- E1 bis E4 entschieden
- ADR-0002 als Entwurf
- S3 und S4 abgeschlossen

**Akzeptanzkriterien (vom Architect, unverändert übernommen):**
1. `cargo test -p ichi-core` läuft ohne Tauri und ohne Steam grün. Es enthält Fixture-Tests für den Normalfall, zwei Bibliotheksordner, ein defektes `.acf` (wird übersprungen), fehlendes `libraryfolders.vdf` und „Steam nicht installiert“ (ergibt `NotInstalled`, keinen Fehler).
2. Ein zweiter Scan mit unverändertem Fixture erzeugt keine neuen Datensätze.
3. Ein verschwundenes Spiel wird nach einem erfolgreichen Scan `missing`. Bei einem fehlgeschlagenen Scan bleibt alles unverändert.
4. Die Migration läuft auf einer leeren DB genau einmal. Vor einer Migration einer nicht leeren DB entsteht ein Backup.
5. Unter Windows 11 erscheinen die Steam-Spiele ≤ 3 s nach Fensteröffnung. Ohne Steam erscheint ein Leerzustand, bei einem Adapterfehler ein Hinweis, und die App bleibt bedienbar.
6. Die TS-Typen sind generiert. Ein Check schlägt fehl, wenn sie veraltet sind.
7. Das Frontend hat nur `core:default` und die App-Commands, kein FS-, Shell- oder SQL-Plugin.
8. `cargo tree -p ichi-core` enthält kein `tauri`.
9. Ein Start ohne Netzwerk läuft fehlerfrei.

**Nachweis:** QA führt die Kriterien aus und dokumentiert die Ausgaben. Der Code Reviewer prüft vor der Integration.
