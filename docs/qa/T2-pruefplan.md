# T2-Prüfplan „Launch und Sessions“ (QA, Entwurf)

**Rolle:** QA Engineer · **Stand:** 2026-12-09 · **Status:** Entwurf, PO-Entscheidungen zu O-T2-1..5, Doppelstart (A1), Nur-Lese-DB (A2), O-LS1..6 und B1 eingearbeitet
**Quellen (Entwürfe, nicht auf master):** ADR-0007 (Kriterien 1–7, C1), ADR-0004 (E3-Sperre `GAME_BUSY`), README Abschnitt T2 (Spezifikation, O-T2-1..5; Entscheidungen des PO vom 2026-12-09), CD `docs/design/launch-states.md` (AK-LS1..LS13, O-LS1..6). Ändert sich eine Quelle, ändert sich dieser Plan.
**Nicht Teil von T2 und hier nicht geprüft:** Controller (Kriterium C1, ADR-0008), Fullscreen, Epic-Erkennung und damit Kriterium 2 (kommt mit der Epic-Adapter-Aufgabe, O-T2-1), lokale Spiele (O-T2-2 nein), Einstellung „Vordergrund nach Spielende“ und Tabelle `setting` (O-T2-4 nein; ICHI kommt nach Spielende immer nach vorn, sonst Blinken; RQ-LS3/O-LS5 entfallen), `game_set_classification` samt Korrektur-UI (O-T2-3 nein; die E3-Sperre kommt mit der Aufgabe, die die Umklassifizierung einführt, T2 liefert den Tracker-Zustand).

## Entschieden (PO, 2026-12-09)

Der Plan setzt diese Entscheidungen um; es gibt keine bedingten Stellen mehr. Ändert der PO eine davon, ändern sich die genannten Stellen.

| Frage | Entscheidung | Wirkung im Plan |
|---|---|---|
| O-T2-1 Epic | ja: Startweg in T2 mit Unit-Tests; K2 wird mit der Epic-Adapter-Aufgabe abgenommen | K2 verschoben; A11/Unit-Tests bleiben in T2 |
| O-T2-2 Lokale Spiele | nein | keine lokalen Starts |
| O-T2-3 Korrektur-Command | nein; E3-Sperre kommt mit der Aufgabe, die umklassifiziert | K-E3 nur Unit-/Tracker-Ebene, keine Menü-Prüfung |
| O-T2-4 Einstellung | nein; Vordergrund immer aktiv | K5 ohne Schalter |
| O-T2-5 Schnellstart | ja: Doppelklick und Ctrl+Enter in T2 | K1b, AK-LS11, AK-LS13 |
| A1 Doppelstart | ja: `GAME_BUSY` | A10c |
| Nur-Lese-DB (PO-Frage „A2“, nicht Prüfzeile A2) | Spiel startet trotzdem, keine Session-Schreibzugriffe | Fault-Injection (Abschnitt 1) |
| O-LS1 | ja: „Erneut versuchen“ sofort aktiv | K1 Timeout-Zweig |
| O-LS2 | nein: kein Hinweis nach Absturz | K7 |
| O-LS3 | nein: keine Sperre bei `error` | A10c, K-E3 |
| O-LS4 | ja: Toast wartet auf Fokus | K5 |
| O-LS6 | nein | – |
| B1 | CD-Beschriftungen gelten („Als Spiel behandeln“, „Als technische Komponente markieren“, „Zurück zur automatischen Einstufung ({Ergebnis})“) | erst in der späteren Aufgabe sichtbar, nicht T2 |

## 0. Rahmen

- **Alles Manuelle macht der PO.** Keine GUI-Automatisierung, keine simulierten Eingaben, keine Quote. QA bereitet vor und wertet aus.
- **Testspiel:** ein kleines, harmloses Steam-Spiel, das der PO ohnehin besitzt, mit Installationsordner unter der Steam-Bibliothek. Keine Änderungen an Steam-Dateien; ICHI schreibt dort nie. Kein Spiel mit Anti-Cheat oder exklusivem Vollbild für K1–K3, K5–K7.
- **Build:** Release-Exe aus dem freigegebenen Commit (Hash und SHA-256 im Bericht). Epic-Startweg nur im Dev-Build (Unit-Tests, A11); K2 manuell erst mit dem Epic-Adapter.
- **Pfade (Windows, Tauri-Standard, beim ersten Lauf bestätigen):**
  - DB: `%APPDATA%\com.ichi.gaminghub\ichi.db` (+ `-wal`, `-shm`); Backups: `%APPDATA%\com.ichi.gaminghub\backup\`
  - Logs: `app_log_dir`, voraussichtlich `%LOCALAPPDATA%\com.ichi.gaminghub\logs\` (tägliche Rotation, höchstens 7 Dateien, Level `info`)
- **DB-Abfrage (nur lesend, ICHI darf dabei laufen):** Kopie der Dateien anfertigen und die Kopie abfragen, nie die Originaldatei öffnen (Sperren, WAL).
  ```
  $d="$env:TEMP\ichi-qa"; New-Item -ItemType Directory -Force $d | Out-Null
  Copy-Item "$env:APPDATA\com.ichi.gaminghub\ichi.db*" $d
  sqlite3 "$d\ichi.db" "SELECT id,game_id,origin,started_at,ended_at,last_seen_at,end_reason FROM session ORDER BY started_at;"
  ```
  Die DB-Kopie enthält Titel und Bibliothekspfade und **verlässt den Rechner des PO nicht**. Weitergegeben wird nur das Abfrageergebnis der Spalten der Tabelle `session` (wie oben, ohne `game`/`installation`). Danach die Kopie löschen: `Remove-Item -Recurse -Force "$env:TEMP\ichi-qa"`.
  `sqlite3` fehlt evtl.; dann liefert QA ein Hilfsprogramm, das nur die `session`-Spalten ausgibt. Offene Frage an den Core: gibt es ein Diagnose-Kommando? (nicht vorausgesetzt)
- **Log-Zeilen (E2, README):** erlaubt sind nur: Start angefordert (`gameId`, `platform`) + Ergebnis; Prozess erkannt (`gameId`, `pid`); Session begonnen (`sessionId`, `gameId`, `origin`) / beendet (`sessionId`, `endReason`, Dauer s); Timeout (`gameId`); Fokuswechsel (`gameId`, ok/`FOCUS_WINDOW_FAILED`); Vordergrund nach Spielende; Recovery (Anzahl je `end_reason`). **Verboten in jedem Log:** Prozesslisten, nicht zugeordnete Prozesse, Exe-Pfade, URIs, Titel. Das ist bei jedem Lauf mitzuprüfen (Suche nach `steam://`, `\`, `.exe`, Spieltitel → muss 0 Treffer geben).
  Die genauen Ereignisnamen stehen erst mit T2a fest; Spalte „Nachweis“ nennt den Inhalt, nicht den Wortlaut.
- **Zeitnotiz:** der PO notiert je Lauf Uhrzeit der Aktion (auf die Minute); Vergleich mit `started_at` (UTC!) und Anzeige (Ortszeit).
- **Abbruchregeln (gelten für alle Kriterien):**
  1. Spielprozess nie per Task-Manager beenden, außer K7b ausdrücklich verlangt es für **ICHI**. Das Spiel beendet der PO im Spiel selbst.
  2. Unerwartete Fehlermeldung von Steam/Windows, Absturz von ICHI außerhalb von K7b, DB-Banner „Nur-Lese“ oder `BACKUP_FAILED`: Lauf abbrechen, Zustand sichern (Log- und DB-Kopie), an QA melden. Nicht wiederholen, bis QA freigibt.
  3. Ein Kriterium gilt erst als bestanden, wenn alle Erwartungen **und** der Log-Nachweis passen. Fehlende Log-Zeile = Befund, auch wenn die Anzeige stimmt.
  4. Ein Fehlschlag wird nicht „weggetestet“ (kein stiller zweiter Versuch); jeder Versuch wird protokolliert.

## 1. Automatisierbare Prüfungen ohne GUI (QA, vor der manuellen Abnahme)

Reihenfolge und Erwartung; Exit-Code in PowerShell immer über `$LASTEXITCODE`.

| # | Befehl (PowerShell 7, Repo-Wurzel) | Erwartet |
|---|---|---|
| A1 | `cargo test --workspace --locked; "exit=$LASTEXITCODE"` | `exit=0`; Tracker-Tests (Timeout, später Start nach Timeout, Stub-Übergabe, PID-Wiederverwendung bei anderer Startzeit, alle drei `end_reason`, externer Start, technischer Eintrag, `GAME_BUSY`), Recovery-Tests, Logging-Test (unzugeordneter Prozess nicht in der Logdatei) vorhanden und grün |
| A2 | `cargo test -p ichi-core --locked; "exit=$LASTEXITCODE"` | `exit=0` ohne Tauri und ohne Steam (läuft auf Rechner ohne Steam) |
| A3 | `cargo tree -p ichi-core \| Select-String tauri; "hits=$(@(cargo tree -p ichi-core \| Select-String tauri).Count)"` | `hits=0` (AK8 aus T1 bleibt) |
| A4 | `cargo clippy --workspace --all-targets --locked -- -D warnings; "exit=$LASTEXITCODE"` und `cargo fmt --check; "exit=$LASTEXITCODE"` | beide `exit=0` |
| A5 | `pwsh scripts/check-ipc-types.ps1; "exit=$LASTEXITCODE"` | `exit=0`; neue Commands/Events/Codes (`game_launch`, `game_focus_window`, `game_status_changed`, `session_ended`, `GAME_BUSY`, `FOCUS_WINDOW_FAILED`, `LAUNCH_TIMEOUT`, …) in `bindings.ts`, kein Diff, tsc grün |
| A6 | `pwsh scripts/check-forbidden-apis.ps1; "exit=$LASTEXITCODE"` | `exit=0` |
| A7 | `pwsh scripts/check-forbidden-apis.ps1 -SelfTest; "exit=$LASTEXITCODE"` | `exit=0`, Ausgabe `OK` |
| A8 | `cd frontend; npm ci; npm test; npm run build; "exit=$LASTEXITCODE"` | `exit=0`; Komponententests für alle Status (`ready`, `launching`, `running` je `origin`, `error`/`LAUNCH_TIMEOUT`, `unavailable`, `missing`, technisch) mit gemockten Daten; Sprachkatalog DE/EN für alle neuen Codes; `GAME_BUSY` hat einen Text: „Nicht möglich, solange das Spiel startet oder läuft.“ (derselbe wie Tooltip und Toast) |
| A9 | **Migration 0002** (Fixture-DB Version 1 in Scratch-Clone, nie die echte DB): Test oder Probe: leere DB → `user_version=2`, Tabelle `session` mit CHECKs; Version-1-DB mit Daten → Backup vor Migration vorhanden, Daten unverändert, `user_version=2`; Schleife über Starts: zweiter Start migriert nicht erneut; Backup-Rotation (R-04) löst Nur-Lese-Modus nicht aus | alle Fälle grün |
| A10 | Schema-Probe `session`: Zeile mit `ended_at` gesetzt aber `end_reason` NULL (und umgekehrt) → CHECK-Fehler; ungültiger `origin`/`end_reason` → CHECK-Fehler; Löschen von `game` mit Session → RESTRICT; Teilindex auf offene Sessions vorhanden (`EXPLAIN QUERY PLAN`) | wie beschrieben |
| A10b | Altzeile mit unzulässigem `install_path` (leer, relativ, Laufwerkswurzel, `..`, Pfad außerhalb der Bibliothek; nach R-03) in einer Fixture-DB: kein Pfad-Index-Eintrag, `game_launch` startet nichts (kein Launcher-Aufruf), keine Session bei simuliertem Prozess unter diesem Pfad; zusätzlich `game_launch` → `NOT_FOUND`, Status `missing`, DB unverändert (Dateistand vorher/nachher gleich) | alle Fälle grün |
| A10c | Core-Unit-Test: `game_launch` bei `launching` und bei `running` → `GAME_BUSY`, kein zweiter Launcher-Aufruf, Status unverändert, kein Event; nach `error` ist ein neuer Versuch erlaubt (die UI-Sperre in K1 bleibt zusätzlich) | grün |
| A10d | **[kommt mit der Umklassifizierungs-Aufgabe, in T2 nicht ausführbar: der Command liegt nicht in T2, O-T2-3 nein]** Wettlauf-Tests im Core (Entscheidung Nur-Lese-DB/Sperre): (1) Umklassifizierung gegen den ersten Treffer eines extern gestarteten Spiels im selben Poll; (2) `game_launch` gegen Umklassifizierung. Je Lauf alle Interleavings, die der Test erzeugen kann | Ergebnis entweder `GAME_BUSY` **oder** keine Session, nie beides (nie Session bei technischer Einstufung, nie Umstufung mit offener Session) |
| A11 | Statische Prüfung: Prozessabfrage nur mit `PROCESS_QUERY_LIMITED_INFORMATION`; kein `TerminateProcess`/`AttachThreadInput`/Eingabe-Simulation/Hooks (A6 deckt Teile ab); URI-Schema-Whitelist (`steam://`; `com.epicgames.launcher://` nur `cfg(debug_assertions)`/Dev-Feature); Release-Binärdatei enthält die Epic-URI nicht (`Select-String` auf die Exe) | wie beschrieben |
| A12 | Capabilities weiter nur `core:default` (+ was ADR-0011 für T2 erlaubt, z. B. Opener nur Whitelist); Single-Instance-Callback unverändert; CSP unverändert | Abweichung = Befund |

Fault-Injection (QA, Scratch-Clone, nie committet): Heartbeat-Schreibfehler (DB gesperrt), Start mit offenen Sessions in der DB (Recovery), zwei passende Prozesse, PID-Wiederverwendung. **Nur-Lese-Modus mit laufendem Spiel (PO-Entscheidung Nur-Lese-DB):** DB im Nur-Lese-Modus (z. B. `DB_NEWER_VERSION`), `game_launch` startet das Spiel trotzdem, danach läuft es (simulierter Snapshot): Status `launching`/`running` im Speicher, Sperre `GAME_BUSY` greift weiter, **keine** Schreibzugriffe auf `session` (Dateistand der DB-Kopie vorher/nachher gleich, keine Fehlerzeile je Heartbeat), Banner sichtbar, ICHI stürzt nicht ab. Ergebnis im Bericht; ersetzt die manuelle Abnahme nicht.

## 2. Manuelle Abnahme durch den PO

Jeder Schritt: **Vorbedingung → Schritte → Erwartet → Nachweis → Abbruch.** Zählung nach ADR-0007 „Konsequenzen“ (K1–K7); die CD-Kriterien AK-LS1..13 sind den Schritten zugeordnet (Abschnitt 3).

### K1 Steam-Kaltstart (≤ 90 s, Timeout)

- **Vorbedingung:** A1–A8 grün; Release-Exe (Hash notiert); Steam **vollständig beendet** (Tray-Symbol „Beenden“; im Task-Manager kein `steam.exe`/`steamwebhelper.exe`); ICHI gestartet, Bibliothek zeigt das Testspiel `ready`; Logdatei und DB-Kopie als Ausgangsstand gesichert (Zeilenzahl, `SELECT count(*) FROM session`).
- **Schritte:** 1. Uhrzeit notieren. 2. Im Testspiel „Spielen“ (Maus) klicken. 3. Zweiten Klick versuchen, sobald der Button deaktiviert ist. 4. Beobachten, bis „Läuft“ oder 90 s verstrichen. 5. Notieren: Zeit bis „Läuft“. 6. Im Spiel selbst beenden.
- **Erwartet:** Button sofort deaktiviert, danach „Startet …“, „Warte auf Steam …“, ProgressLine an der Karte (AK-LS1); zweiter Klick startet nichts. Steam startet, Spiel startet. Innerhalb 90 s wechselt die Anzeige auf „Läuft seit {Zeit}“, Karte „Läuft“ (AK-LS2). Beim Spielende „Gespielt: {Dauer}“ (AK-LS5-Toast).
  - **Zweig Timeout:** dauert der Start > 90 s: Karte „Startzeit überschritten“, „Erneut versuchen“, Text ohne Code; [Details] zeigt `LAUNCH_TIMEOUT` (AK-LS3). Erscheint der Prozess danach, wechselt die Anzeige **ohne Nutzeraktion** auf „Läuft“, Fehlertext weg, kein zusätzlicher Toast; Session mit `origin=ichi_launch`. Bleibt er aus: Zustand so lassen, [Erneut versuchen] erst nach Notiz klicken → zurück zu „Startet …“ (AK-LS4; „Erneut versuchen“ ist sofort aktiv, O-LS1 ja).
- **Nachweis:** Log: Start angefordert (`platform` Steam) + Ergebnis ok; Prozess erkannt; Session begonnen `origin=ichi_launch`; im Timeout-Zweig Timeout-Zeile vor der Session-Zeile; nach Ende Session beendet `process_exit` mit Dauer. DB: genau 1 neue Zeile, `origin='ichi_launch'`, `ended_at`/`end_reason='process_exit'` nach Ende. Zeit „Läuft“ − Klick ≤ 90 s (sonst Timeout-Zweig muss eingetreten sein).
- **Abbruch:** Steam öffnet Anmelde-/Update-Dialog, der den Start > 5 min blockiert: Lauf beenden, als „nicht auswertbar“ melden (kein Fehler von ICHI, Dialog dokumentieren). Doppelstart des Spiels sichtbar: abbrechen, melden.

### K2 Epic über URI (Dev-Build) **[VERSCHOBEN: mit der Epic-Adapter-Aufgabe]**

- **Stand:** Epic-Einträge gibt es erst mit einem Epic-Adapter (O-T2-1). In T2 gelten für Epic nur die Unit-Tests des Startwegs und A11 (Schema `com.epicgames.launcher://` nur im Dev-Build, Release enthält die URI nicht). K2 und AK-LS12 werden mit der Epic-Adapter-Aufgabe manuell abgenommen; die Schritte unten gelten dann unverändert.
- **Vorbedingung (später):** Dev-Build; Epic Games Launcher **nicht** gestartet; Testspiel als Epic-Eintrag in der Bibliothek.
- **Schritte:** wie K1 mit Epic; zusätzlich: erscheint ein Bestätigungs- oder Anmeldedialog des Launchers, **nicht** bestätigen, 60 s beobachten; danach bestätigen.
- **Erwartet:** „Startet …“ mit „Warte auf Epic Games …“; während des Dialogs bleibt die Karte „Startet …“ (kein `error`, kein `running`); nach Bestätigung und Prozessstart „Läuft“; Timeout-Verhalten wie K1. Im **Release-Build** keine Epic-Einträge und kein Epic-Start (AK-LS12).
- **Nachweis:** Log wie K1 mit `platform` Epic; **URI nicht im Log** (verboten). DB wie K1.
- **Abbruch:** Launcher verlangt Update/Login, das die Prüfung unmöglich macht → „nicht auswertbar“.

### K1b Schnellstart per Doppelklick und Ctrl+Enter (AK-LS13, O-T2-5 ja)

- **Vorbedingung:** wie K1, Steam läuft, Testspiel `ready`, ICHI im Vordergrund.
- **Schritte:** a) Doppelklick auf die Karte. Warten bis „Läuft“, Spiel im Spiel beenden. b) Karte mit Tab fokussieren, **Ctrl+Enter**; währenddessen Doppelklick/Ctrl+Enter wiederholen. c) Beim laufenden Spiel Doppelklick bzw. Ctrl+Enter erneut.
- **Erwartet:** a, b: Start wie bei „Spielen“ (AK-LS1); wiederholte Eingabe startet nichts doppelt. c: bei `running` wirkt die Eingabe als „Zum Spiel wechseln“ (kein zweiter Start). Bei `launching` passiert nichts.
- **Nachweis:** Log: je Start genau eine „Start angefordert“-Zeile; DB: je Start eine Session; bei c eine Fokus-Zeile, keine Start-Zeile.
- **Abbruch:** wie K1.

### K3 Langzeitverhalten (≥ 10 min)

- **Vorbedingung:** Spiel läuft über ICHI gestartet (aus K1 oder neu), Heartbeat 60 s; ICHI offen. Optional zweiter Lauf mit Prozesswechsel (Spiel, das einen Launcher-Stub durch das eigentliche Spiel ersetzt, falls vorhanden).
- **Schritte:** 1. Startzeit notieren. 2. Mindestens 10 min spielen/laufen lassen. 3. Bei Minute 3, 6, 9 den Tab von ICHI kurz ansehen (Minutenanzeige), nichts klicken. 4. DB-Kopie ziehen bei Minute ≈ 2, 5, 9: `last_seen_at` notieren. 5. Spiel beenden.
- **Erwartet:** Karte bleibt „Läuft“; Minutenzähler läuft hoch (AK-LS2); **genau eine** Session für den ganzen Lauf; `last_seen_at` steigt alle ≈ 60 s (Abstände 55–65 s); keine Zwischen-Sessions, kein „Gespielt“-Toast vor dem Ende; Dauer im Toast ≈ Laufzeit.
- **Nachweis:** DB: 1 Zeile, `ended_at − started_at` ≈ Laufzeit ± 1 Min, `last_seen_at` ≤ `ended_at`. Log: ein „Session begonnen“, ein „Session beendet“, dazwischen keine weiteren Session-/Prozess-Ereignisse; im Heartbeat-Abstand keine Fehlerzeilen. Bei Prozesswechsel: weiter dieselbe Session.
- **Abbruch:** ICHI oder Spiel stürzt ab: Lauf beenden, melden (nicht wiederholen, bis QA Ursache sieht). Rechner geht in Standby: Lauf ungültig, neu beginnen.

### K4 „Zum Spiel wechseln“ mit Maus und Tastatur (AK-LS7, AK-LS8, AK-LS13)

- **Vorbedingung:** Spiel läuft (`running`), Fenster vorhanden, nicht exklusives Vollbild (Fenster oder rahmenloses Fenster), ICHI im Vordergrund.
- **Schritte:** a) per **Maus** auf „Zum Spiel wechseln“. b) ICHI wieder nach vorn (Alt+Tab), Fokus auf den Button per Tab, **Enter**; danach Wiederholung mit **Leertaste**. c) Kontextmenü der Karte (Shift+F10), erster Eintrag „Zum Spiel wechseln“. d) **Spielfenster minimieren** (Win+Pfeil unten im Spiel oder Taskleiste), ICHI nach vorn, Aktion per Maus. e) Nachvollziehbar nicht unterstützter Fall (optional, nur wenn ein Spiel mit exklusivem Vollbild vorhanden): Aktion auslösen, Ergebnis notieren.
- **Erwartet:** a–d: Spielfenster liegt vorn (minimiertes wird wiederhergestellt, `SW_RESTORE`), ICHI zeigt keinen Text (AK-LS7); Button während des Aufrufs deaktiviert. Ein Fokusfehler bei unterstütztem Fenster = **durchgefallen**, kein automatischer zweiter Versuch. e/Fehlerfall: Text unter dem Button „Das Spielfenster konnte nicht nach vorn geholt werden. Wechsle über die Taskleiste oder mit Alt+Tab zum Spiel.“ ohne Code; Button bleibt aktiv, neuer Klick = neuer Versuch (AK-LS8); aus dem Kontextmenü derselbe Text als Toast.
- **Nachweis:** Log: je Versuch eine Fokus-Zeile (`gameId`, ok bzw. `FOCUS_WINDOW_FAILED`); Anzahl Zeilen = Anzahl Klicks (Beleg „kein automatischer zweiter Versuch“). Bildschirmbeobachtung je Variante (a–d) als Ja/Nein; Fehlerfälle mit Grund dokumentiert (Fenstertyp, Vollbildart).
- **Abbruch:** Spielfenster reagiert nicht/Spiel hängt: Lauf beenden, nicht erzwingen. Fokus-Stehlen von ICHI ohne Nutzeraktion beobachtet = Befund (Critical), sofort melden.

### K5 Vordergrund nach Spielende (AK-LS9)

- **Vorbedingung:** Spiel über ICHI gestartet, Spielfenster im Vordergrund, ICHI im Hintergrund (nicht minimiert).
- **Schritte:** Spiel im Spiel selbst beenden. Beobachten 5 s. Dreimal: (1) ICHI nicht minimiert, (2) ICHI minimiert, (3) während des Spielendes in einer dritten App (Editor) tippen.
- **Erwartet:** ICHI kommt nach vorn **oder** Taskleisteneintrag blinkt (nach ≈ 500 ms). Toast „Gespielt: {Dauer}“ erscheint, sobald ICHI den Fokus hat (O-LS4 ja: Toast wartet, bis ICHI aktiviert wird). Fokus auf Primärbutton des Spiels, wenn dessen Details offen, sonst auf der Karte; ist der Nutzer in den Einstellungen, springt der Fokus nicht. ICHI erzwingt den Vordergrund nicht (Fall 3: der Editor behält den Fokus oder ICHI blinkt, keine Umgehung der Windows-Sperre).
- **Nachweis:** Log: Session beendet `process_exit`, danach Zeile „Vordergrund“ mit Ergebnis (fokussiert / Taskleisten-Hinweis). Bildschirmbeobachtung je Fall.
- **Abbruch:** ICHI aktiviert sich erzwungen mitten in einer Eingabe der dritten App (Eingaben gehen verloren): Befund Major, melden. Diese Beobachtung ist ohnehin nur „best effort“ (ADR-0007); Windows-Foreground-Sperre ist kein ICHI-Fehler.

### K6 Externer Start (AK-LS5)

- **Vorbedingung:** ICHI läuft, Testspiel `ready`, Steam läuft.
- **Schritte:** Spiel **in Steam** (nicht in ICHI) starten. Beobachten, bis „Läuft“. 2–3 min laufen lassen. Spiel im Spiel beenden.
- **Erwartet:** innerhalb weniger Poll-Intervalle (≈ 3–10 s nach Fenster) „Läuft · erkannt um {Zeit}“, Karte „Läuft“; kein „gestartet“. Beim Ende Toast „Gespielt: {Dauer dieser Session}“.
- **Nachweis:** Log: Prozess erkannt, Session begonnen `origin=detected` (kein „Start angefordert“). DB: Zeile `origin='detected'`, nach Ende `process_exit`.
- **Abbruch:** wie K1.

### K7 Spiel überlebt Schließen und Absturz von ICHI (AK-LS6)

- **Vorbedingung:** zwei getrennte Läufe (7a, 7b); je: Spiel **über ICHI gestartet** (`ichi_launch`), läuft ≥ 2 min; DB-Kopie vor dem Schritt gesichert.
- **7a Normales Schließen:** ICHI regulär schließen (Fenster schließen). Spiel weiterlaufen lassen, 1 min warten. DB-Kopie ziehen. ICHI neu starten.
- **7b Absturz:** ICHI im Task-Manager beenden (nur `ichi.exe`, **nie** das Spiel). 1 min warten. DB-Kopie ziehen. ICHI neu starten.
- **Erwartet (beide):** das Spiel läuft nach dem Schließen bzw. Beenden von ICHI unberührt weiter (Fenster bleibt, Prozess bleibt). Nach dem Neustart zeigt ICHI „Läuft · erkannt um {Zeit nach Start von ICHI}“, **kein** Hinweis auf die alte Session (O-LS2 nein: auch kein Hinweis „Spielzeit bis … gespeichert“), kein Toast. Zeit zwischen Ende und Neustart wird nicht gezählt.
- **Nachweis DB:** 7a: alte Session `end_reason='ichi_closed'`, `ended_at` ≈ Zeitpunkt des Schließens. 7b: alte Session `end_reason='recovered_crash'`, `ended_at = last_seen_at` (≤ 60 s vor dem Beenden), Lücke bis Neustart nicht in der Dauer. Beide: neue Zeile `origin='detected'`, `started_at` ≥ Neustart. **Log:** `ichi_closed` (nur beim Schließen von ICHI, 7a) bzw. Recovery-Zeile mit Anzahl je `end_reason` beim Neustart (7b); **kein** `session_ended`-Toast und kein Event für diese beiden Gründe.
- **Abbruch:** Spiel endet mit ICHI (Spiel wurde von ICHI beendet) = **Critical** (ADR-0001), sofort melden. ICHI lässt sich nach 7b nicht mehr starten oder meldet Nur-Lese/Backup-Fehler: abbrechen, DB-Kopie sichern, melden.

### K-E3 Sperre (AK-LS10) und technische Einträge (AK-LS11) **[T2: Unit-/Tracker-Ebene]**

- **Stand:** `game_set_classification` und die Korrektur-UI sind nicht in T2 (O-T2-3 nein). Es gibt in T2 keine Menüeinträge zur Umstufung, also keine manuelle Prüfung der Sperre und der B1-Beschriftungen. Die E3-Sperre kommt mit der Aufgabe, die umklassifiziert; deren Plan übernimmt AK-LS10 (Menüs deaktiviert mit Tooltip „Nicht möglich, solange das Spiel startet oder läuft.“, bei `error` nicht gesperrt, O-LS3 nein).
- **In T2 geprüft (A1, A10c):** Tracker-Zustand und `library::status` liefern `launching`/offene Session als Sperrgrund (dieselbe Quelle für die spätere Sperre); `GAME_BUSY` im Enum, Text im Katalog; bei `error` (nach `LAUNCH_TIMEOUT`) ist ein neuer Start erlaubt. Die Wettlauf-Tests A10d (Umklassifizierung) kommen mit der Umklassifizierungs-Aufgabe.
- **Technischer Eintrag (AK-LS11), manuell:** Eintrag mit effektiver Klassifizierung `technical` (z. B. Steamworks Common Redistributables, falls vorhanden): kein Spielen-Button, kein Play-Knopf, kein „Spielen“ im Kontextmenü; **Doppelklick und Ctrl+Enter öffnen nur die Details** (O-T2-5 ja), kein Start. Log: keine „Start angefordert“-Zeile, DB: keine Session.
- **Abbruch:** ein technischer Eintrag wird gestartet oder erzeugt eine Session → Befund Major, sofort melden.

## 3. Zuordnung CD-Akzeptanzkriterien (Desktop, Maus/Tastatur)

| AK | Geprüft in | Anmerkung |
|---|---|---|
| AK-LS1 Doppelklick-Schutz/„Startet …“ | K1 | |
| AK-LS2 Läuft, Minutenzähler | K1, K3 | |
| AK-LS3 Timeout, [Details] mit Code, spätes Erscheinen | K1 (Zweig), A1 (Unit) | Timeout nur provozierbar, wenn Start > 90 s; sonst per Unit-Test und Fault-Injection (QA). Manuell erzwingbar z. B. mit Steam-Kaltstart bei langsamem Update; „Erneut versuchen“ sofort aktiv (O-LS1 ja) |
| AK-LS4 jeder Startfehler mit Katalogtext, ohne Code | A8 (Komponententest je Code), manuell nur erreichbare Fälle (`LAUNCHER_NOT_FOUND`: Steam deinstalliert/umbenannt wäre ein Eingriff, **nicht** am echten System testen → Test-VM oder Unit-Test) | keine Eingriffe in echte Steam-Installation |
| AK-LS5 Extern gestartet | K6 | |
| AK-LS6 Neustart ICHI | K7 | O-LS2 nein: kein Hinweis |
| AK-LS7 / AK-LS8 Fokus | K4 | |
| AK-LS9 Spielende | K5 | O-LS4 ja; ohne Einstellung (O-T2-4 nein) |
| AK-LS10 Sperre | A1, A10c, K-E3 (nur Unit/Tracker); A10d mit der Umklassifizierungs-Aufgabe | manuelle Menüprüfung mit der Aufgabe, die umklassifiziert (O-T2-3 nein) |
| AK-LS11 Technischer Eintrag | K-E3, K1b | Doppelklick/Ctrl+Enter öffnen nur die Details |
| AK-LS12 Epic Dev/Release | verschoben mit K2 (Epic-Adapter-Aufgabe); in T2 nur A11 und Unit-Tests | O-T2-1 |
| AK-LS13 Tastatur, Ansagen | K1 + K4 (Tastaturanteile); Bildschirmleser-Ansagen (Narrator, Win+Strg+Enter): „{Titel} startet.“, „läuft.“, „wurde beendet. Gespielt: …“, „konnte nicht gestartet werden.“, Fokus bleibt | K1b (Ctrl+Enter/Doppelklick, O-T2-5 ja) |

## 4. Bericht und Befunde

- QA erstellt `docs/qa/T2-pruefbericht.md` (Commits, Exe-Hash, A1–A12, K1–K7 samt K1b und K-E3 je PASS/FAIL/NICHT AUSWERTBAR, Befunde mit Schwere). Der PO liefert je Kriterium: Uhrzeiten, Beobachtung (Ja/Nein), Log (ohne DB-Kopie; nur das `session`-Abfrageergebnis, siehe Abschnitt 0).
- **Sofort-Eskalation:** Spiel wird von ICHI beendet (K7), ICHI erzwingt Fokus gegen die Nutzerabsicht (K4/K5), Logs enthalten verbotene Inhalte (Pfade, URIs, Titel, Prozesse), Sperre fehlt, Datenverlust in der DB.
- Offen für QA nach Freigabe: Ereignisnamen im Log, Pfad der Logdatei, DB-Abfragewerkzeug (siehe Abschnitt 0).
