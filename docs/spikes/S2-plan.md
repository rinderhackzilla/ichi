# Spike S2 – Prüfplan: Launch, Session-Zuordnung, LastPlayed-Gegenprobe, Fokus

- Stand: 2026-12-09 (abgeglichen mit dem T1-Stand auf master 3f73ebd; PV-Freigabe und PV-Entscheidungen eingearbeitet) · Rolle: Core Developer · **S2 durchgeführt und mit dokumentierten Einschränkungen abgeschlossen (PO-Entscheidung 2026-12-09);** Ergebnisse in `docs/spikes/S2-launch.md`. Dieser Plan bleibt als Referenz für Vorgehen und Werkzeug.
- Bezug: ADR-0001, ADR-0004 (`platform_last_played_at`), ADR-0007 (Erkennung, Vordergrund, `game_focus_window`), ADR-0011 (`asInvoker`), ADR-0012, ADR-0013 (#1–#3, #8, #9, #10, #14), S4-Bericht
- **Sicherheitsregel (Stand 2026-12-09):**
  - **GUI-Automatisierung ist verboten.** Es gibt keine [F]-Schritte mehr (früher: „automatisiert nach Reviewer-Freigabe“). Jeder frühere [F]-Schritt wird **[M]** oder entfällt (Vorschläge siehe „Umgang mit den früheren [F]-Schritten“).
  - **[M]** = der Projektverantwortliche (PV) löst selbst aus (Klick, Tastendruck, Start, Beenden). Der Prober startet nichts, beendet nichts und verändert keine Fenster.
  - **[O]** = optionale Prober-Funktion, standardmäßig **nicht einkompiliert**; betrifft nur Schritt 5; vom PV am 2026-12-09 freigegeben (nur manuell per Enter, letzter Test).
  - Ohne Kennzeichnung sind nur passive, nur lesende Schritte: Prozess-Snapshot, Dateien lesen, Fenster aufzählen **ohne** sie zu verändern.
  - Keine `SendInput`/`SendKeys`/`mouse_event`, keine Hooks, keine Kill-APIs, kein Speicherlesen. Prozess-Handles nur mit `PROCESS_QUERY_LIMITED_INFORMATION`.

## Ausgangslage aus T1 (master 3f73ebd)
- **Migration 0001** enthält `platform_listing.platform_last_played_at TEXT NULL` bereits. Der frühere Hinweis „S2-Schritt 1/7 möglichst vor Abschluss von T1“ ist überholt: T1 hat die Spalte vorläufig übernommen.
- **Steam-Adapter** (`crates/ichi-core/src/adapters/steam`, Trait `PlatformAdapter` mit `detect()`/`scan()`):
  - Erkennung über `HKCU\Software\Valve\Steam\SteamPath` (nur lesen), Bibliotheken aus `libraryfolders.vdf`, Manifeste `appmanifest_<appid>.acf`.
  - Gelesen werden nur `appid`, `name`, `installdir`, `StateFlags`, `LastPlayed` (Schlüssel ohne Beachtung der Groß-/Kleinschreibung).
  - `install_path` = `<Bibliothek>\steamapps\common\<installdir>`; fehlt der Ordner, ist der Zustand `missing`.
  - `LastPlayed` wird nach ADR-0004 abgebildet: fehlt, `0`, nicht numerisch oder mehr als 24 h in der Zukunft → `NULL`.
  - Technische Einträge (`228980`, Steamworks Common Redistributables) haben Klassifizierung `technical` → nicht in die Stichprobe.
- **Kein** Launch, keine Sessions, kein `SessionTracker`, kein `game_focus_window` in T1. S2 misst also nur Windows-/Steam-Verhalten, nicht ICHI-Code.
- Folge für S2: Bestätigt S2 `LastPlayed`, bleibt alles wie es ist. Widerlegt S2 `LastPlayed`, ist die Änderung klein: Der Adapter füllt die Spalte nicht mehr (bleibt `NULL`), Migration und IPC bleiben unverändert.

## Fragestellung
1. **Gegenprobe `LastPlayed`:** Ändert sich `appmanifest_<appid>.acf` → `LastPlayed` beim Start über `steam://rungameid/<appid>`? Wann (beim Start oder beim Ende), und auf welchen Wert? Ändert es sich auch bei einem Start direkt im Steam-Client?
2. **Zuordnungsquote (ADR-0007):**
   - Erkennt ein Snapshot-Poll (3 s, Exe unterhalb von `install_path`) das Spiel?
   - Welche Hilfsprozesse (Crash-Handler, Anti-Cheat, Launcher-Stubs, Redistributables) müssen auf die Ausschlussliste?
   - Reichen 2 Polls Entprellung beim Übergang vom Stub zum Spiel?
   - Reicht die 90-s-Grenze für `launching`?
3. **Trefferquote `game_focus_window`:**
   - Findet `EnumWindows` (sichtbar, ohne Owner) für die Session-PIDs das Hauptfenster? (passiv, Schritt 4)
   - Gelingt `SetForegroundWindow`, wenn die auslösende Anwendung im Vordergrund ist und der PV selbst eine Taste drückt? (nur mit [O], Schritt 5)
4. **Vordergrund-Quote nach Spielende:** Welches Fenster ist nach Spielende ohne Zutun im Vordergrund (Z-Reihenfolge)? Gemessen wird passiv, ob die Prober-Konsole, ein Session-Prozess oder ein anderes Fenster vorn ist.
5. **Robustheit:** Externer Start wird erkannt (E5). Die ICHI-seitigen Fälle (E4 „Spiel überlebt das Schließen von ICHI“, Recovery `ichi_closed`/`recovered_crash`) setzen einen Launch durch ICHI voraus und wandern in die manuellen E2E-Tests der Launch-Aufgabe (siehe Schritt 9).

## Stichprobe
Nach README: 5 Steam + 3 Epic + 2 lokal.
- **Ausschlussregel (Review 2026-12-09):** kein Spiel mit Kernel-Anti-Cheat und kein Spiel, das ein kompetitives Online-Konto nutzt (Ranglisten, Matchmaking mit Sperrrisiko). Der Anti-Cheat-Fall wird nur mit einem Offline-Titel oder einem Testkonto geprüft; gibt es keinen, bleibt er im Bericht **offen**.
- Steam: aus den installierten Spielen (S4: 65 Manifeste) wählen, gemischt nach Engine/Launcher-Kette: mindestens 1 Spiel mit eigenem Launcher bzw. (nach der Ausschlussregel) Anti-Cheat, 1 im exklusiven Vollbild, 1 mit Exe außerhalb von `common/<installdir>` (falls vorhanden), 1 kleines Indie-Spiel, 1 aus einer zweiten Steam-Bibliothek (falls vorhanden). Keine technischen Einträge.
- Epic (E1–E3): Der Epic Games Launcher ist installiert (PV, 2026-12-09). Nur vollständig installierte Spiele, keine DLC-, Engine- oder Tool-Einträge (Unreal Engine u. ä.).
- Lokal (L1–L2): nur, falls geeignete Spiele vorhanden sind (eigener Installationsordner, Start über die eigene Exe ohne Launcher-Konto); sonst im Bericht als offen markieren. T1 kennt noch keine lokalen Einträge.
- Die Auswahl der konkreten Titel trifft der PV (Eigentum, Online-Pflicht, Zeitaufwand).
- In Berichten erscheinen die Titel nur als Kürzel S1–S5/E1–E3/L1–L2; die Zuordnung zu Titeln bleibt beim PV.

## Epic und lokale Spiele: Angaben für `sample.tsv` und Start
- **Was vor E1–E3 geklärt sein muss** (ersetzt „vorher S4-Epic klären“): nur die Freigaben und die Datenquelle, nicht der ganze S4-Epic-Spike.
  - ADR-0013 #9 (Manifeste lesen) und #10 (Launch-URI `action=launch`) haben R1 (Entwicklung und Tests) – das genügt für S2. Die Auslieferungssperre bis R2 betrifft S2 nicht.
  - Der PV liest die Angaben je Spiel selbst aus der `.item`-Datei des Spiels unter `%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\` (JSON) – **nur lesen**, z. B. mit `Get-Content` in PowerShell, nicht in einem Editor öffnen und speichern, keine Kopie. Gebraucht werden nur `InstallLocation`, `CatalogNamespace`, `CatalogItemId`, `AppName` und zur Kontrolle `bIsIncompleteInstall` (muss `false` sein).
  - Nicht gelesen werden `LauncherInstalled.dat` (#11), `%LOCALAPPDATA%\EpicGamesLauncher\Saved\*` und Epic-Registry (#12, Anmeldedaten).
  - Die Feldanalyse, `external_id`-Stabilität, DLC-/Tool-Filter und Fixtures bleiben Aufgabe von S4-Epic und sind **keine** Voraussetzung für S2.
- **Epic `install_path`** = `InstallLocation`; Spalte `manifest` = `-`.
- **Epic-Start (Variante A):** Win+R mit `com.epicgames.launcher://apps/<CatalogNamespace>%3A<CatalogItemId>%3A<AppName>?action=launch&silent=true` [A: Format öffentlich bekannt, nicht amtlich dokumentiert; Abweichungen im Bericht festhalten]. **Variante B:** Start aus der Bibliothek im Epic Games Launcher.
- **Epic und `LastPlayed`:** Die `.item`-Manifeste haben nach öffentlichem Kenntnisstand kein Feld für die letzte Spielzeit [A]. Eine Suche in anderen Epic-Dateien entfällt, weil Konfiguration und Cache ausgeschlossen sind (#12). Ergebnis für S2: **offen / nicht verfügbar**; Schritt 1/7 entfällt für E-Zeilen. Prüft S4-Epic die Felder und findet doch eines, wird das dort nachgetragen.
- **Lokal:** `install_path` = Spielordner, `manifest` = `-`; Start per Doppelklick auf die Exe bzw. eine eigene Verknüpfung (nur eine Startvariante). Kein `LastPlayed`.
- **Prober:** Für Epic- und lokale Spiele funktioniert er unverändert, denn Erkennung, Fenster und Vordergrund hängen nur am `install_path`. `manifest` überspringt Zeilen mit `-`. Launcher-Prozesse (Epic Games Launcher, Web-Helper) liegen nicht unter dem Spielordner und werden nicht protokolliert, außer sie wären direkte Kinder eines Spielprozesses.

## Werkzeug: Prober `spikes/s2-launch/`
- Eigenes Cargo-Projekt (eigene `[workspace]`-Wurzel, im Haupt-Workspace über `exclude = ["spikes"]` ohnehin ausgeschlossen), Abhängigkeit nur `windows-sys =0.61.2`. Konsolenprogramm ohne eigenes Fenster, startet als normaler Nutzer (kein Manifest mit Rechteanforderung → `asInvoker`).
- **Startordner:** Befehle in `spikes/s2-launch/` ausführen. `out/` wird unabhängig vom Arbeitsordner neben der `Cargo.toml` des Probers aufgelöst (beim Build eingebrannt).
- **Builds** (in `spikes/s2-launch/`):
  - Standard, für **alle passiven Läufe**: `cargo build` → `target\debug\s2-launch-prober.exe`.
  - Fokus-Test, **nur** in eigenem Zielordner: `cargo build --features focus-test --target-dir target-focus` → `target-focus\debug\s2-launch-prober.exe`. Dieser Build meldet beim Start „focus-test feature is compiled in“ und verweigert `manifest`/`poll`; er kann also nicht versehentlich für passive Läufe benutzt werden.
- **Eingabe:** `spikes/s2-launch/out/sample.tsv`. Der PV kopiert die eingecheckte Vorlage `spikes/s2-launch/sample.tsv.example` nach `out/sample.tsv` und füllt sie **nur dort** aus (`out/` ist git-ignoriert). Je Zeile `<Kürzel>\t<install_path>\t<appmanifest oder ->`, Tab-getrennt; nicht genutzte Zeilen mit `#` auskommentieren.
- **Prüfung der Eingabe:** Kommentar- und Leerzeilen werden übersprungen. Abgelehnt (Abbruch ohne Messung) werden: noch nicht ausgefüllte Platzhalter (`<…>`), Zeilen ohne genau 3 Spalten, Kürzel außer S/E/L plus Zahl (damit kein Titel in die Logs gelangt), doppelte Kürzel, sich überlappende `install_path`s und eine Manifest-Spalte außer `-` bei E/L-Zeilen bzw. außer einer `.acf`-Datei bei S-Zeilen. Die unveränderte Vorlage wird damit sicher abgelehnt (Unit-Test).
- **Schutz gegen zu breite Filter (Review A1):** Der Prober lehnt `install_path` ab, wenn er weniger als 3 Pfadteile hat, unter `%WINDIR%` liegt, eine Program-Files-Wurzel ist, eine Steam-Wurzel bzw. Bibliothekswurzel ist, auf `steamapps` bzw. `steamapps\common` selbst zeigt, ein Ordner `Epic Games` (Epic-Bibliothekswurzel) ist oder im Epic-Launcher-Ordner liegt. Liefert ein Poll mehr als 30 Treffer, bricht er ab (Log des Laufs löschen, `sample.tsv` prüfen).
- **Ausgabe:** `spikes/s2-launch/out/<modus>-<unixzeit>.csv` (`.gitignore`: `out/`, `target/`, `target-focus/`).
- **Datenschutz-Filter (Schritt 0), im Code vor jedem Log:** Nur Prozesse, deren Exe unter einem `install_path` der Stichprobe liegt (Vergleich ohne Beachtung der ASCII-Groß-/Kleinschreibung), sowie deren **direkte** Kindprozesse werden protokolliert. Ein Kind zählt nur, wenn es nach dem Elternprozess gestartet wurde (Schutz gegen wiederverwendete PIDs); Prozesse werden über PID plus Startzeit verfolgt. Alles andere wird verworfen. Pfade erscheinen relativ zu `install_path`, Kindprozesse außerhalb nur mit Dateinamen. Fenstertitel werden nie gelesen, nur Fensterklasse und Flags. Für den Vordergrund wird nur „session <Kürzel>“, „prober“ oder „other“ protokolliert.
- **Modi:**
  - `manifest` (Schritte 1/7, nur Steam-Zeilen): liest nur `LastPlayed` und `StateFlags` der Stichproben-Manifeste, ohne Kopie; Zeilen mit `-` werden übersprungen.
  - `poll [sek] [min]` (Schritte 3/4/7/8/10): Snapshot (ToolHelp32), je Treffer Exe-Pfad und Startzeit über ein Handle mit `PROCESS_QUERY_LIMITED_INFORMATION`, Fenster der Session-PIDs per `EnumWindows` (sichtbar, Owner, minimiert, Klasse), `GetForegroundWindow`. Standard 3 s / 30 min, Abbruch mit Strg+C durch den PV.
  - `focus <Kürzel>` **[O]**: nur mit dem `target-focus`-Build (`cargo build --features focus-test --target-dir target-focus`); vom PV freigegeben, siehe Schritt 5 und Sitzung 3. Ruft `SetForegroundWindow` nur bei genau **einem** Kandidatenfenster der Sitzung auf; bei keinem bzw. mehreren protokolliert er `window_found=false` bzw. `ambiguous` und ruft nichts auf (W1).
  - `session --code <Kürzel> [--interval 3] [--max-minutes 30]` (ab 2026-12-09, ersetzt die Einzelschritte 1–8 je Spiel): eine gemessene Sitzung in einem neuen Ordner `out/session-<Kürzel>-<zeit>/` – Manifest vorher, Poll bis 2 leere Polls nach dem ersten Treffer (ADR-0007) oder bis `end` + Enter, Manifest nachher und nach 60 s, anonymisierter `report.md`. Enter allein markiert den Startklick. Start und Beenden des Spiels bleiben beim PV.
  - `analyze --code <Kürzel> [--resample n] <CSV-Dateien oder Session-Ordner>` (ab 2026-12-09): wertet vorhandene CSVs nur lesend aus und gibt den Bericht auf der Konsole aus; `--resample 3` bewertet einen 1-s-Log zusätzlich so, als wäre alle 3 s gemessen worden.
- **Build-Stand 2026-12-09 (Automatisierung):** beide Builds erfolgreich, `cargo clippy --all-targets -- -D warnings` für beide Varianten ohne Befund, 15 Unit-Tests grün, `scripts/check-forbidden-apis.ps1` auf `spikes/s2-launch/src` ohne Treffer. Alle Logdateien werden neu angelegt (`create_new`), vorhandene Dateien nie überschrieben.
- **Grenze des Grep-Checks:** `check-forbidden-apis.ps1` deckt `SetForegroundWindow` und `ShowWindow` bewusst nicht ab. Beide sind nach ADR-0007 für „Zum Spiel wechseln“ erlaubt. Ihre Nutzung im Prober beschränkt sich auf das Modul `focus` hinter dem Feature `focus-test` und wird im Review geprüft, nicht vom Skript.

## Vorgehen

| Schritt | Art | Inhalt |
|---|---|---|
| 0 | passiv | **Datenschutz-Filter** wie oben, im Prober fest eingebaut (ADR-0007, ADR-0012). Der PV legt `out/sample.tsv` an. |
| 1 | passiv | `prober manifest`: `LastPlayed` und `StateFlags` der Stichproben-Manifeste lesen (vorher). Nur Steam; Epic und lokal: entfällt (siehe oben). |
| 2 | [M] | Der PV startet das Spiel: Steam per `steam://rungameid/<appid>` (Win+R), Variante B im Steam-Client; Epic per Launch-URI (Win+R), Variante B im Epic Games Launcher; lokal per Exe. Der Prober startet nichts. |
| 3 | passiv | `prober poll` läuft vor dem Start (3 s; für die Messung zusätzlich ein Lauf mit `poll 1`): PID, Eltern-PID, relativer Exe-Pfad, Startzeit; Zeit bis zum ersten Treffer; Stub/Spiel-Übergänge (`gone`-Zeilen). |
| 4 | passiv | Im selben Lauf: Fenster der Session-PIDs (sichtbar, Owner, minimiert, Klasse). Nur lesen. |
| 5 | [M] + [O] | **Fokus-Test `game_focus_window`**, vom PV freigegeben (2026-12-09), **als letzter Test** der ganzen Messreihe und nur mit einem unkritischen Spiel (kein Anti-Cheat, kein Online-Konto), mit dem `target-focus`-Build: Der PV holt die Prober-Konsole selbst nach vorn und drückt Enter. Erst dann ruft der Prober einmal `SetForegroundWindow` für das Hauptfenster der Session auf (vorher `ShowWindow(SW_RESTORE)`, falls minimiert) und liest danach passiv das Vordergrundfenster. Nur manuell per Enter durch den PV, keine automatisierte Eingabe. |
| 6 | [M] | Der PV beendet das Spiel normal (Spielmenü). |
| 7 | passiv | Zeit bis „Ende erkannt“ (2 Polls ohne Treffer, aus dem Poll-Log); danach `prober manifest` sofort und nach 60 s. |
| 8 | passiv | Vordergrund nach Spielende aus dem Poll-Log (`fg`-Zeilen). Kein `set_focus()`-Versuch in S2. |
| 9 | entfällt | Früher: Spike schließen bzw. beenden, Spiel läuft weiter, Recovery protokollieren. Der Prober ist weder Elternprozess noch Launcher des Spiels; der Test sagt über ihn nichts aus, und Recovery gibt es erst mit Sessions. **Muss** als manueller E2E-Test in die **Abnahmekriterien der Launch-Aufgabe** übernommen werden (ADR-0007 „Konsequenzen“: Spiel überlebt das Schließen bzw. Beenden von ICHI, Recovery `ichi_closed`/`recovered_crash`). |
| 10 | [M] | Externer Start: Der PV startet das Spiel ohne Prober und danach `prober poll`; geprüft wird, ob die laufenden Prozesse erkannt werden. |

Kennzahlen je Spiel:
- Treffer ja/nein, Zeit bis zum Treffer, Anzahl passender Prozesse, nötige Ausschlüsse
- `LastPlayed` vorher/nachher/Zeitpunkt der Änderung
- Fenster gefunden ja/nein, Vordergrund nach Ende (session/prober/other); Fokus erfolgreich ja/nein nur mit [O]

## Umgang mit den früheren [F]-Schritten (vom PV am 2026-12-09 so freigegeben)
| Früher | Inhalt | Vorschlag |
|---|---|---|
| Schritt 5, Variante XInput | Fokuswechsel per Controller-Taste über eine freigegebene Test-UI | **Entfällt in S2.** Eine Test-UI wäre GUI-Code nur für den Spike. Die offene Frage „gilt die Vordergrundberechtigung auch bei reiner XInput-Eingabe?“ bleibt [A] und wird im manuellen E2E-Test von „Zum Spiel wechseln“ mit echtem ICHI geklärt. |
| Schritt 5, Hauptvariante | `SetForegroundWindow` nach Nutzeraktion | **[M] + [O]:** Der PV löst selbst per Enter in der Prober-Konsole aus. Nur mit Feature `focus-test`, standardmäßig aus. |
| Schritt 8, `set_focus()` | ICHI nach Spielende nach vorn holen durch eine Testinstanz | **Entfällt in S2.** Die Z-Reihenfolge wird passiv gemessen; `set_focus()`/`request_user_attention` wird in der Launch-Aufgabe manuell geprüft. |

## Ablauf für den PV (ca. 3 h in 4 Sitzungen)
> **Stand 2026-12-09, nach Session 0 und 1:** Die Sitzungen 2 und 3 unten sind durch den reduzierten Restumfang in `docs/spikes/S2-launch.md` („Anleitung E1-Wiederholungslauf mit Fokus-Test“) ersetzt: genau eine weitere manuelle Sitzung E1 mit dem Modus `session`, kombiniert mit dem Fokus-Test (PO-Entscheidung 7, genehmigte Planabweichung). Der Ablauf unten bleibt als Referenz für Session 0/1 stehen.

Alle Befehle in PowerShell, Startordner `spikes/s2-launch` (`cd <Repo>\spikes\s2-launch`). `P` steht für die Standard-Exe `.\target\debug\s2-launch-prober.exe`. Den Uhrzeitpunkt jedes Klicks bzw. Starts notiert der PV nur mit Kürzel (z. B. „S1 A Start 14:02:10“). Die Notiz bleibt lokal.

**Allgemeine Abbruchregeln (gelten in jedem Schritt):**
- Prober meldet einen Fehler in `sample.tsv` → `out/sample.tsv` korrigieren, nicht den Prober ändern.
- Abbruch wegen mehr als 30 Treffern → Log dieses Laufs löschen, `sample.tsv` prüfen, Grenze nicht hochsetzen.
- Windows fragt nach Administratorrechten (UAC) für den Prober → ablehnen, abbrechen, eskalieren.
- Anti-Cheat-Warnung oder -Blockade → sofort abbrechen, Spiel aus der Stichprobe nehmen, Log löschen.
- Konto-, Login- oder Kaufdialog → dieses Spiel überspringen (im Bericht „übersprungen“).
- In einem Log steht ein Titel, ein Nutzername oder ein fremder Prozess → Log löschen, melden.

### Sitzung 0 – Vorbereitung (ca. 15 min, kein Spiel)
| # | Wer/was | Befehl bzw. Handlung | Abbruch, wenn … |
|---|---|---|---|
| V1 | PV | `cargo build` (Standard-Build) | Build schlägt fehl → melden |
| V2 | PV | `New-Item -ItemType Directory -Force out; Copy-Item sample.tsv.example out\sample.tsv` | – |
| V3 | PV | `out\sample.tsv` ausfüllen (nur lokal): S-Zeilen mit Spielordner und `appmanifest_<appid>.acf`, E-Zeilen mit `InstallLocation` und `-`, L-Zeilen mit Spielordner und `-`. Nicht genutzte Zeilen mit `#` auskommentieren. | – |
| V4 | Prober | `P manifest` – prüft die Liste und liest `LastPlayed`/`StateFlags` aller S-Spiele (Schritt 1, „vorher“). | Liste abgelehnt → V3 wiederholen |
| V5 | PV | `out\manifest-*.csv` ansehen: nur Kürzel und Zahlen. | sonst Datei löschen, melden |

### Sitzung 1 – S1 bis S3 (ca. 60–70 min, je Spiel ca. 20 min)
| # | Wer/was | Befehl bzw. Handlung | Abbruch, wenn … |
|---|---|---|---|
| 1 | Prober | `P manifest` (vorher) | – |
| 2 | Prober | `P poll 1 15` in einem eigenen Fenster starten und laufen lassen (Variante A, 1 s) | Fehlermeldung → siehe allgemeine Regeln |
| 3 | PV | Win+R: `steam://rungameid/<appid>`, Uhrzeit notieren | Konto-/Kaufdialog → Spiel überspringen |
| 4 | PV | spielen, mindestens 2 min | Anti-Cheat-Warnung → sofort abbrechen |
| 5 | PV | Spiel normal über das Spielmenü beenden, Uhrzeit notieren | – |
| 6 | PV | mindestens 10 s warten, dann Strg+C im Prober-Fenster | – |
| 7 | Prober | `P manifest` sofort, dann nach 60 s noch einmal `P manifest` | – |
| 8 | Prober + PV | Variante B: `P poll 3 15`, Spiel im Steam-Client starten, ≥ 2 min spielen, normal beenden, ≥ 10 s warten, Strg+C, `P manifest` sofort und nach 60 s | wie 2–6 |
| 9 | PV + Prober | Externer Start (Schritt 10): Spiel im Steam-Client starten, **ohne** laufenden Prober; im Spiel `P poll 3 2` starten (endet nach 2 min selbst); danach Spiel normal beenden | wie 2–6 |

### Sitzung 2 – S4, S5, L1, L2 (ca. 60 min)
- S4 und S5: wie Sitzung 1, Schritte 1–9.
- L1 und L2 (nur falls in `sample.tsv` aktiv): Schritte 2–6 mit Start per Doppelklick auf die Exe bzw. eigene Verknüpfung statt `steam://…`; danach Schritt 9 (externer Start) mit demselben Start. Kein `P manifest`, keine Variante B.

### Sitzung 3 – E1 bis E3, danach Fokus-Test (ca. 50 min)
- E1–E3: Schritte 2–6 mit Win+R `com.epicgames.launcher://apps/<CatalogNamespace>%3A<CatalogItemId>%3A<AppName>?action=launch&silent=true`; Variante B (Schritt 8) mit Start aus der Bibliothek des Epic Games Launchers; Schritt 9 mit Start im Launcher. Kein `P manifest`. Öffnet die URI statt des Spiels nur den Launcher oder einen Dialog → notieren, Variante B nutzen.
- **Fokus-Test (Schritt 5) – immer als letzter Test, nur mit einem unkritischen, bereits gemessenen Spiel** (kein Anti-Cheat, kein Online-Konto):

| # | Wer/was | Befehl bzw. Handlung | Abbruch, wenn … |
|---|---|---|---|
| F1 | PV | `cargo build --features focus-test --target-dir target-focus` | Build schlägt fehl → melden |
| F2 | PV | Spiel normal starten (beliebige Variante) und bis ins Spiel bzw. Hauptmenü warten | – |
| F3 | PV | selbst per Alt+Tab bzw. Klick zur PowerShell wechseln | – |
| F4 | Prober | `.\target-focus\debug\s2-launch-prober.exe focus <Kürzel>` – meldet „focus-test feature is compiled in“ und wartet | Meldung fehlt → abbrechen (falscher Build) |
| F5 | PV | **einmal** Enter drücken; danach beobachten, ob das Spiel vorn ist. Der Prober schreibt das Ergebnis nach `out\focus-*.csv`. Kein zweiter Versuch mit anderen Mitteln. | Spiel reagiert ungewöhnlich → Spiel normal beenden, melden |
| F6 | PV (optional) | Spiel minimieren, F3–F5 einmal wiederholen (prüft `SW_RESTORE`) | wie F5 |
| F7 | PV | Spiel normal beenden; danach den `target-focus`-Build nicht mehr verwenden | – |

### Nach jeder Sitzung
- `out\*.csv` kurz prüfen: nur Kürzel, relative Pfade, keine Titel, keine Nutzerpfade. Sonst die Datei löschen und melden.
- `out\` bleibt lokal. Weitergegeben wird nur die anonymisierte Zusammenfassung für `docs/spikes/S2-launch.md`.

## Hinweise zur Ausführung
- Die Prober-Exe **nicht weitergeben**: Sie enthält den Build-Pfad (Ordner der `Cargo.toml`, für `out/` eingebrannt).
- Bricht der Prober wegen zu vieler Treffer ab (mehr als 30 je Poll, `MAX_HITS`): `sample.tsv` prüfen und korrigieren, die Grenze **nicht** hochsetzen. Das Log dieses Laufs löschen.
- Dateien aus `out/` vor jeder Weitergabe prüfen (nur Kürzel, keine Titel, keine Nutzerpfade); weitergegeben bzw. eingecheckt wird nur die anonymisierte Zusammenfassung.
- `sample.tsv`: Pfade, die `%USERPROFILE%`, `%APPDATA%`, `%LOCALAPPDATA%`, `%PROGRAMDATA%` selbst oder deren direkten Elternordner treffen, lehnt der Prober ab; Spielordner darunter (z. B. `%LOCALAPPDATA%\<Spiel>`) bleiben erlaubt.

## Abbruchkriterien
- Ein Spiel verlangt Kontoeingaben, Online-Login oder Kaufdialoge → dieses Spiel überspringen.
- Anti-Cheat meldet Warnungen oder blockiert wegen des Probers → **sofort abbrechen**, Spiel aus der Stichprobe nehmen. Der Prober liest nur Snapshots, öffnet keine Prozess-Handles mit Schreibrechten und liest keinen Speicher.
- Der Prober müsste mehr als `PROCESS_QUERY_LIMITED_INFORMATION` oder erhöhte Rechte haben → abbrechen und eskalieren (ADR-0011 `asInvoker`). Ein verweigertes Handle wird nur übersprungen, nicht mit mehr Rechten wiederholt.
- Nicht zugeordnete Prozesse landen in Logs → abbrechen, Log löschen, Filter korrigieren.
- Ein Schritt würde Eingaben oder Fokuswechsel automatisieren → nicht ausführen, als offen melden.
- Schreibzugriff auf Steam- oder Epic-Dateien bzw. -Registry ist nötig → abbrechen (ADR-0006).

## Ablage
- Code: `spikes/s2-launch/` (Wegwerf, eigenes Cargo-Projekt, nicht im Workspace, **kommt nicht nach master**). Lokales Spike-Werkzeug, wird nicht in den regulären Produktcode übernommen; eine Reproduktion der Ergebnisse setzt den entsprechenden Spike-Code voraus.
- Rohdaten: `spikes/s2-launch/out/` (nur Kürzel, keine Titel, keine Nutzerpfade; Pfade relativ zu `install_path`); per `.gitignore` ausgeschlossen, eingecheckt wird nur eine anonymisierte Zusammenfassung
- Bericht: `docs/spikes/S2-launch.md` (Fragestellung, Vorgehen, Ergebnis mit Befehlen und Ausgaben, technische Konsequenzen, Empfehlung, Auswirkungen auf die Launch-Aufgabe)
- Ergebnis zu `LastPlayed` zusätzlich als Nachtrag in `docs/spikes/S4-steam-fixtures.md`

## Erwartete Entscheidungsgrundlagen
- Werte für Poll-Intervall, Entprellung und Launch-Timeout bestätigen oder anpassen (ADR-0007).
- Erste Ausschlussliste `process_hints` je Plattform.
- Semantik `LastPlayed` bestätigt oder widerlegt; bei Widerlegung Empfehlung, `platform_last_played_at` nicht mehr zu füllen (ADR-0004; Spalte bleibt `NULL`).
- Fenster-Trefferquote, Vordergrund-Quote und (nur mit [O]) Erfolgsquote `game_focus_window` → UX-Entscheidung des CD (Text bei `FOCUS_WINDOW_FAILED`).

## PV-Entscheidungen (verbindlich, 2026-12-09)
1. **Stichprobe:** S1–S5 Steam, E1–E3 Epic, L1–L2 lokal, falls geeignete vorhanden. Zuordnung Kürzel ↔ Titel nur beim PV.
2. **Ausschluss:** kein Spiel mit Kernel-Anti-Cheat oder kompetitivem Online-Konto.
3. **Epic:** Der Epic Games Launcher ist installiert; E1–E3 werden gemessen (Angaben siehe „Epic und lokale Spiele“).
4. **Frühere [F]-Schritte:** wie im Abschnitt oben; Fokus-Test (Schritt 5) freigegeben, nur manuell per Enter durch den PV, als letzter Test, mit einem unkritischen Spiel, keine automatisierte Eingabe.
5. **Zeitbudget:** ca. 3 h in mehreren Sitzungen (Ablauf oben).
6. **Beginn:** erst, wenn der PV die erste Sitzung ausdrücklich startet.
7. **Reduzierter Umfang und kombinierte Sitzung (PO-Entscheidung nach dem Abschlussreview, 2026-12-09):**
   - Der Testumfang wird auf **S2 (durchgeführt) und E1** reduziert; Begründung in `docs/spikes/S2-launch.md` („Reduzierter Testumfang“). Steam-Aussagen gelten als „an S2 (n=1) bestätigt“.
   - **Genehmigte Planabweichung:** Die E1-Messung und der Fokus-Test dürfen in **einer** Sitzung kombiniert werden (abweichend von „Fokus-Test als letzter Test in eigener Sitzung“). Alle übrigen Fokus-Bedingungen bleiben (getrennter Build, eigenes Enter des PV, ein Aufruf, unkritisches Spiel); zusätzlich Fenster- oder Borderless-Modus.
   - Das Fokus-Ergebnis ist nur ein **Hinweis mit n=1**, keine Erfolgsquote und kein Nachweis für ICHI (W2). Die verbindliche Prüfung bleibt E2E in der Launch-Aufgabe.
   - Bei mehrdeutiger Fensterzuordnung unterbleibt der Fokus-Aufruf (W1, siehe Modus `focus`).

## Abgrenzung
- S2 erzeugt keinen Produktionscode und keine Produktionsstruktur. Erkenntnisse fließen in ADR-0007 und in die Launch-/Session-Aufgabe.
- T1 ist von S2 nicht mehr blockiert (Spalte `platform_last_played_at` vorhanden, siehe „Ausgangslage aus T1“).
