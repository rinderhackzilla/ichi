# ADR-0007: Launch, Session-Tracking und Spielstatus

- Status: **Accepted** (2026-12-08). Bedingungen: Spike S2 bestätigt Poll-Intervall, Entprellung, Ausschlussliste und die 90-s-Grenze und misst die Vordergrund-Quote.
- S2-Nachtrag (2026-12-09): S2 ist **mit dokumentierten Einschränkungen abgeschlossen** (PO-Entscheidung). Die Bedingungen oben gelten damit als erledigt, soweit unten belegt; der Rest geht in die Launch-Abnahme (siehe „Konsequenzen“). Bericht: `docs/spikes/S2-launch.md`. Keine Entscheidung dieses ADR ändert sich.
  - **Steam (ein Spiel, n=1, zwei Läufe):** Zuordnung über den Installationspfad, zwei gleichzeitig laufende Wurzelprozesse ohne Sitzungsende, ein Hauptfenster und Ende nach 2 leeren Polls bestätigt. Ein Wurzelwechsel wurde praktisch nicht beobachtet; der Stub-Übergang ist nur durch Unit-Tests abgedeckt. Poll-Intervall 3 s aus 1-s-Daten nachgerechnet. 90-s-Grenze nur bei bereits laufendem Steam belegt (obere Schranke); Steam-Kaltstart nicht gemessen. Laufzeiten nur ≈ 20 s.
  - **Epic (ein Spiel, n=1):** Zuordnung über `InstallLocation`, ein Prozess, Hauptfenster, Vordergrund und Ende nach 2 leeren Polls bestätigt. 90-s-Grenze **nur bedingt** belegt: Der Startmarker fehlt (Ursache aus den Daten nicht bestimmbar), Kaltstart des Launchers nicht erfasst. Laufzeit nur ≈ 9 s. Gestartet wurde aus der Oberfläche des Epic-Launchers; der Launch über die URI dieses ADR ist **nicht praktisch getestet**.
  - **Ausschlussliste:** S2 hat keinen Ausschlusseintrag geliefert. Der Mechanismus `process_hints` bleibt unverändert.
  - **Vordergrund nach Spielende:** in S2 nicht messbar, keine Quote.
  - **Fokus („Zum Spiel wechseln“):** nur ein technischer Hinweis (n=1). `SetForegroundWindow` aus einem Konsolenfenster im Vordergrund holte ein Spielfenster nach vorn, aber nach dem Ende der gemessenen Sitzung, an einer nicht protokollierten Instanz und bei nicht minimiertem Fenster. Von den drei Aufzeichnungen betrifft eine einen Versuch ohne Kandidatenfenster und ohne Aufruf; die beiden anderen sind keine unabhängigen Messungen. Keine Erfolgsquote, kein Nachweis für das Verhalten von ICHI.
- Bezug: E4, E5, E7, D2; ADR-0001, ADR-0004, ADR-0006, ADR-0013
- Präzisiert 2026-12-08 (PV-Entscheidung O-TC2, ADR-0004): kein Start und keine Sessions für technische Einträge.
- Präzisiert 2026-12-09 (PO-Entscheidungen E1 und E3 zur T2-Vorbereitung): Abnahmekriterien getrennt in T2 (Maus und Tastatur) und Controller-Aufgabe; Umklassifizierung bei `launching` oder offener Session gesperrt (O-TC5a, ADR-0004).

## Kontext
- ICHI startet Spiele und erfasst Sessions. Als Spielzeit ausgewiesen werden sie nur, wenn die Plattform keine verwertbare Spielzeit liefert (Spielzeit-Grundsatz des PO 2026-12-10, ADR-0004). Das gilt auch für **extern gestartete** Spiele, solange ICHI läuft (E5). Die Daten bleiben lokal.
- Laufende Spiele werden nie beendet (ADR-0001). Schließen beendet ICHI (E4).
- Steam- und Epic-Spiele werden über ihren Launcher gestartet. Der Spielprozess ist dann kein Kindprozess von ICHI.
- Die UI braucht einen gepushten Status pro Spiel: `ready`, `notInstalled`, `launching`, `running`, `error`, `unavailable`, `missing`.

## Optionen
- Launch: A) **Plattform-URI bzw. ShellExecute für Steam/Epic, detached Exe für lokal**; B) direkter Exe-Start auch bei Steam/Epic. B umgeht den Launcher, möglicherweise auch DRM oder Prüfungen des Launchers, und verletzt damit E7. **Abgelehnt.** Seit 2026-12-10 verbindlich für alle Plattformen, auch DRM-freie GOG-Spiele (PO-Launcher-Vorgabe). Der Exe-Start bleibt nur für vom Nutzer hinzugefügte lokale Spiele.
- Prozess-Erkennung: A) **Polling von Prozess-Snapshots**; B) ETW/WMI-Prozess-Events (genauer, aber komplexer und teils mit erhöhten Rechten [A]); C) Job-Objekte (verletzt „nie beenden“ und greift bei Launcher-Starts nicht). Gewählt: A.

## Entscheidung

**Launch**

| Quelle | Weg |
|---|---|
| Steam | `steam://rungameid/<appid>` über ShellExecute bzw. `tauri-plugin-opener` |
| Epic | `com.epicgames.launcher://apps/<ns>%3A<id>%3A<app>?action=launch&silent=true` [A]; freigegeben (ADR-0013 #10; die R2-Sperre entfällt seit 2026-12-10) |
| GOG (umgesetzt 2026-12-14, S5) | `GalaxyClient.exe /command=runGame /gameId=<gameID> /path=<install_path>`, detached, ohne Handle; Exe aus dem Galaxy-Ordner der Quelle bzw. `HKLM\…\GOG.com\GalaxyClient`; fehlt sie, `LAUNCHER_NOT_FOUND` aus dem Startweg (Status `error`). `goggalaxy://` startet kein Spiel (S5) und wird nicht verwendet |
| Ubisoft, Battle.net, EA (ab 2026-12-10, je Adapter-Auftrag) | Wege nach ADR-0013 #31, #41, #51 [A], **nur über den jeweiligen Launcher** (Launcher-Vorgabe 2026-12-10) |
| Lokal | `std::process::Command` mit `DETACHED_PROCESS \| CREATE_NEW_PROCESS_GROUP \| CREATE_BREAKAWAY_FROM_JOB`, `cwd` = `working_dir`, sonst Exe-Ordner (ADR-0016); nur `.exe` (Q3); `launch_exe` von Plattform-Installationen wird nie gestartet; der Handle wird sofort verworfen; Start ohne Erhöhung der Rechte |

- URIs werden nur aus Adapterdaten gebildet und gegen eine Whitelist der Schemata geprüft (ADR-0011).
- **Technische Einträge** (effektive Klassifizierung `technical`, ADR-0004; PV-Entscheidung O-TC2): Es wird kein `launch_spec` gebildet. `game_launch` prüft das im Core vor jedem Launcher-Aufruf und antwortet mit `LAUNCH_NOT_SUPPORTED`; der Status ändert sich nicht (kein `launching`, kein `error`).

**Erkennung (gilt für ICHI-Starts und externe Starts, E5)**
- Ein `SessionTracker`-Task läuft **nur, solange ICHI läuft**. Er macht alle 3 s einen Snapshot der Prozesse (PID, Exe-Pfad, Startzeit) über `sysinfo` oder ToolHelp32.
- Zuordnung: Der Exe-Pfad liegt unterhalb von `installation.install_path` (normalisiert, ohne Beachtung der Groß-/Kleinschreibung), abzüglich der Ausschlüsse aus `process_hints` (Crash-Handler, Anti-Cheat, Redistributables, Launcher-Hilfsprozesse).
- **Pfadprüfung (2026-12-09, Review T2, R-03):** Beim Aufbau des Pfad-Index und in `game_launch` wird `install_path` aus der DB erneut geprüft: Steam-Installationen müssen direkt unter `<Bibliothek>\steamapps\common` liegen, und der letzte Pfadteil ist genau ein Ordnername (kein `..`, kein Trenner, nicht leer). Eine Installation, die das nicht erfüllt, kommt nicht in den Index (nicht trackbar) und ist nicht startbar; ihr Status ist `missing`. Die DB wird dabei nicht geändert, das bleibt Sache von `reconcile`. Die Pfadprüfung gilt in T2 nur für Steam; die Epic-Pfadprüfung gehört zur Aufgabe, die Epic-Einträge liefert.
- Der Pfad-Index enthält **keine** Installationen technischer Listings (effektive Klassifizierung, ADR-0004; PV-Entscheidung O-TC2): keine Sessions, keine Spielzeit, kein Status `running`. Der Pfad-Index wird als veraltet markiert (nach einem Scan mit `library_changed`, nach `game_set_classification` unter dem Tracker-Lock) und vor dem nächsten Abgleich unter dem Tracker-Lock neu aufgebaut. Eine Umklassifizierung während `launching` oder bei offener Session ist gesperrt (`GAME_BUSY`, PO-Entscheidung O-TC5a, ADR-0004); der Fall „offene Session eines umklassifizierten Eintrags“ tritt daher nicht ein.
- Laufen mehrere passende Prozesse, gilt das Spiel als laufend, solange einer davon läuft.
- Ende: 2 aufeinanderfolgende Polls ohne passenden Prozess (Entprellung bei der Übergabe vom Stub an das Spiel).
- Heartbeat: Alle 60 s wird `session.last_seen_at` geschrieben.

**Datenschutz (E5)**
- Nur **zugeordnete** Prozesse führen zu Daten. Nicht zugeordnete Prozesse werden weder gespeichert noch protokolliert.
- Gespeichert werden nur Session-Zeiten, die PID und die Startzeit des Prozesses, ausschließlich in der lokalen DB.
- Keine Übertragung und keine Telemetrie.
- Ein späteres „Spielzeit-Verlauf löschen“ ist eine Produktfrage und kein Teil dieses ADR.

**Session-Lebenszyklus**

| Ereignis | Wirkung |
|---|---|
| ICHI-Launch | Status `launching`. Erscheint innerhalb von 90 s (konfigurierbar) ein passender Prozess, wird eine Session angelegt (`origin=ichi_launch`) und der Status ist `running`. |
| Timeout 90 s | Status `error` mit `LAUNCH_TIMEOUT`. Taucht der Prozess später auf, folgt trotzdem `running` und eine Session mit `origin=ichi_launch`. |
| externer Start erkannt | Session mit `origin=detected`, Status `running` |
| Prozessende | `ended_at`, `end_reason=process_exit`, Event `session_ended{gameId, durationMinutes}`. Danach wird der Status neu abgeleitet. |
| ICHI wird geschlossen (E4) | Offene Sessions: `ended_at=jetzt`, `end_reason=ichi_closed`. Das Spiel läuft unberührt weiter. |
| ICHI-Absturz, beim nächsten Start | Offene Sessions: `ended_at=last_seen_at`, `end_reason=recovered_crash` |
| ICHI-Start, Spiel läuft bereits | neue Session mit `origin=detected` ab dem Zeitpunkt der Erkennung. Die Zeit vor dem Start von ICHI wird nicht gezählt (E5). |

**Spielstatus**
- Eine reine Funktion `library::status` leitet ihn ab. Priorität von oben nach unten:
  1. `launching` / `running`: Tracker-Zustand im Speicher
  2. `error`: im Speicher, bis zum erneuten Versuch, einem erfolgreichen Start oder dem Neustart von ICHI
  3. `missing`: `installation.state` bzw. Exe fehlt beim Startversuch
  4. `unavailable`: Adapter ist `not_installed` oder `error`
  5. `ready`
- ~~`notInstalled` bleibt im Enum, kommt im MVP aber nicht vor (E2).~~ Seit 2026-12-10 (P1, E2 neu): `notInstalled` für Listings aus dem Konto-Sync ohne Installation (ADR-0004). In der Priorität oben steht es zwischen `error` und `missing`: Ohne Installation gibt es kein `missing`.
- **Start erlaubt je Status** (Präzisierung 2026-12-09, Review T2a H1): `game_launch` ist erlaubt bei `ready`, `error` (erneuter Versuch) und `unavailable`. Begründung für `unavailable`: Ein fehlgeschlagener Scan oder Adapterfehler macht die gespeicherten Daten nicht ungültig, und der Start über die Plattform-URI kann trotzdem gelingen; scheitert er, meldet der Launch-Weg selbst `LAUNCHER_NOT_FOUND` bzw. `URI_HANDLER_FAILED`. Abgelehnt werden nur `launching`/`running` (`GAME_BUSY`), `missing` inklusive unzulässigem `install_path` (`NOT_FOUND`), technische Einträge (`LAUNCH_NOT_SUPPORTED`) und, seit 2026-12-10, `notInstalled` (`NOT_INSTALLED`, neu; ADR-0015) sowie Spiele einer nicht hinzugefügten, entfernten oder lokal deaktivierten Plattform (`SOURCE_NOT_CONFIGURED`, ADR-0016). Eine Installationsaktion gibt es nicht (offener Produktpunkt, ADR-0015).
- Event: `game_status_changed{gameId, status, runningSince|null, origin|null, errorCode|null, errorParams|null}`. `origin` (`ichi_launch`/`detected`) ist bei `running` gesetzt, sonst `null` (CD RQ-LS1, 2026-12-09). Bei `LAUNCH_TIMEOUT` ist `errorParams = {timeoutSeconds}`. Derselbe Status steckt in `library_list` und `game_get`.
- Fehlercodes: `LAUNCH_TIMEOUT`, `LAUNCHER_NOT_FOUND`, `EXE_NOT_FOUND`, `URI_HANDLER_FAILED`, `SPAWN_FAILED`, `LAUNCH_NOT_SUPPORTED` (technischer Eintrag), `NOT_INSTALLED` (ab Konto-Sync), `INTERNAL`. Den Text erzeugt das Frontend (ADR-0003).
  - Umsetzung für manuelle Spiele (2026-12-13, T2a-Abschluss): `EXE_NOT_FOUND`, wenn die gespeicherte Exe beim Startversuch fehlt oder kein Windows-Programm mehr ist (ohne `params.path`; der Ordner fehlt → `NOT_FOUND`); `SPAWN_FAILED`, wenn der Start der Exe scheitert (Status `error`). Der frühere, nicht dokumentierte Code `LOCAL_LAUNCH_FAILED` entfällt.

**Vordergrund nach Spielende**
- Best effort: bei minimiertem ICHI `SW_RESTORE`, dann einmal `SetForegroundWindow` (nicht Tauris `set_focus()`, das bei Ablehnung eine Alt-Taste simuliert; Präzisierung 2026-12-13, ADR-0001). Ist ICHI nach 500 ms nicht im Vordergrund, folgt `request_user_attention`. Eine Einstellung zum Abschalten gibt es nicht; ICHI versucht nach Spielende immer, nach vorn zu kommen, sonst blinkt die Taskleiste (PO-Entscheidung O-T2-4, 2026-12-09).
- Keine Umgehung der Foreground-Sperre von Windows (`AttachThreadInput`, simulierte Tasten).
- ICHI wird beim Spielstart nicht minimiert (D2: Die Option „beim Spielstart minimieren“ ist gestrichen). So kann Windows ICHI beim Spielende über die Z-Reihenfolge aktivieren [A; in S2 nicht messbar, Prüfung in der Launch-Abnahme].

**„Zum Spiel wechseln“ bei `running`** (CD O-11, RQ-F5; Präzisierung vom 2026-12-08)
- Das ist zulässig **ohne** Umgehung der Foreground-Sperre. Die Aktion wird nur durch eine Nutzeraktion in ICHI ausgelöst, während ICHI selbst Vordergrundprozess ist. Ein Vordergrundprozess darf laut den dokumentierten Bedingungen von `SetForegroundWindow` ein anderes Fenster in den Vordergrund holen [F]. Ob das bei reiner XInput-Eingabe ebenso gilt, ist ungeprüft [A, Prüfung in der Controller-Aufgabe, Kriterium C1].
- Command `game_focus_window(gameId)`:
  1. Zu den PIDs der laufenden Session das sichtbare Top-Level-Hauptfenster suchen (`EnumWindows`; nur Fenster ohne Owner, sichtbar).
  2. Ist es minimiert, `ShowWindow(SW_RESTORE)` aufrufen.
  3. `SetForegroundWindow` aufrufen.
- Fehlerfälle führen zu Code `FOCUS_WINDOW_FAILED` (kein Fenster gefunden oder Aufruf abgelehnt). Die UI zeigt dann den CD-Text; es gibt keinen weiteren Versuch.
- Verboten bleiben `AttachThreadInput`, simulierte Tasten, `LockSetForegroundWindow`-Tricks und Hooks.
- **[A]** Grenzen: Spiele, deren Fenster einem nicht zugeordneten Prozess gehört (Launcher-Kette), und exklusives Vollbild. S2 lieferte nur einen Hinweis (n=1, siehe Status); die funktionale Prüfung erfolgt in der Launch-Abnahme, eine Erfolgsquote wird nicht verlangt.

## Konsequenzen
- Erfassungslücken entstehen, solange ICHI geschlossen ist (E4/E5, akzeptiert).
- Spiele, deren Exe außerhalb des Installationsordners liegt, werden nicht erkannt. Das ist eine bekannte Grenze; eine Quote ist nicht gemessen (S2 nur n=1 je Launcher).
- Tests: Die Zustandsmaschine wird mit simulierten Snapshots unit-getestet:
  - Timeout
  - später Start nach Timeout
  - Übergabe vom Stub an das Spiel
  - PID-Wiederverwendung bei anderer Startzeit
  - alle drei `end_reason`
  - externer Start
  - technischer Eintrag: kein `launch_spec`, `LAUNCH_NOT_SUPPORTED`, Prozess unter seinem Pfad erzeugt keine Session
  - `game_launch` bei `launching` oder `running` → `GAME_BUSY`, kein zweiter Launcher-Aufruf (T2)
  - Umklassifizierung bei `launching` oder offener Session → `GAME_BUSY`, Feld unverändert; nach Session-Ende wieder möglich (ADR-0004, O-TC5a); Wettlauf Umklassifizierung gegen ersten Treffer eines extern gestarteten Spiels: entweder `GAME_BUSY` oder keine Session, nie beides (ADR-0004, Atomarität). **Beide kommen mit der Umklassifizierungs-Aufgabe**, nicht mit T2 (PO-Entscheidung O-T2-3); T2a stellt dafür keine zusätzliche interne Funktion bereit.
  - unzulässiger `install_path` (Fixture-Zeile mit Pfad außerhalb von `steamapps\common` bzw. mit `..`) → nicht im Index, keine Session, `game_launch` lehnt ab, Status `missing`
- **Abnahmekriterien der Launch-Aufgabe T2 (verbindlich; PO-Entscheidungen 2026-12-09, aus dem S2-Abschluss; Trennung nach PO-Entscheidung E1):** manuell durch den PV, keine GUI-Automatisierung, keine statistische Quote. T2 wird mit Maus und Tastatur umgesetzt und abgenommen.
  1. **Steam-Kaltstart:** Steam läuft nicht; Start über ICHI führt innerhalb von 90 s zu `running`, sonst `LAUNCH_TIMEOUT` und bei spätem Erscheinen trotzdem `running`.
  2. **Epic über die URI dieses ADR** (Dev-Build, solange R2 fehlt; ADR-0006, ADR-0013), Launcher nicht gestartet: Ergebnis wie in 1. Bestätigungsdialoge des Launchers verfälschen den Status nicht. **Bedingt (PO-Entscheidung O-T2-1, 2026-12-09):** T2 liefert den Epic-Startweg mit Unit-Tests; abgenommen wird dieses Kriterium mit der Aufgabe, die den Epic-Adapter und damit Epic-Einträge liefert.
  3. **Langzeitverhalten:** Mindestlaufzeit 10 Minuten je Testlauf. Die Session bleibt währenddessen aktiv, es gibt keine falschen Session-Enden bei Prozesswechseln, und `last_seen_at` wird regelmäßig (Heartbeat) aktualisiert.
  4. **„Zum Spiel wechseln“ mit Maus und Tastatur:** funktional geprüft mit Auslösung per Maus und per Tastatur, einmal mit minimiertem Spielfenster (`SW_RESTORE`). Unterstützte Fenster (sichtbares Hauptfenster ohne Owner eines Session-Prozesses, kein exklusives Vollbild) müssen erfolgreich fokussiert werden. `FOCUS_WINDOW_FAILED` ist nur bei nachvollziehbar nicht unterstützten oder technisch nicht möglichen Fällen korrekt. Ein unerwarteter Fokusfehler bei einem unterstützten Fenster ist ein fehlgeschlagener Abnahmetest. Kein automatischer zweiter Versuch. Nicht unterstützte Fälle werden nachvollziehbar dokumentiert.
  5. **Vordergrund nach Spielende:** ICHI kommt nach vorn, oder nach 500 ms folgt `request_user_attention`.
  6. **Externer Start** bei laufendem ICHI: Session mit `origin = detected`.
  7. **Spiel überlebt Schließen und Absturz von ICHI:** Ein über ICHI gestartetes, laufendes Spiel überlebt (a) das normale Schließen von ICHI und (b) einen ICHI-Absturz (Beenden per Task-Manager). Nach dem Neustart von ICHI greift der Recovery-Pfad: die alte Session ist mit `end_reason = ichi_closed` (a) bzw. `recovered_crash` (b) geschlossen; läuft das Spiel noch, beginnt eine neue Session mit `origin = detected`. Herkunft: S2-Plan Schritt 9, aus dem Spike in die Launch-Aufgabe verschoben (Review `037764b`).
  - Die bekannten Grenzen (exklusives Vollbild, Anti-Cheat, Exe außerhalb des Installationsordners, Fenster eines nicht zugeordneten Prozesses) sind kein Abnahmepunkt; treten sie auf, werden sie wie in 4 dokumentiert.
- **Abnahmekriterien der Controller-Aufgabe** (aus Kriterium 4 abgetrennt, PO-Entscheidung E1; Aufgabe nach S1, ADR-0008): manuell durch den PV, keine statistische Quote.
  - **C1 – „Zum Spiel wechseln“ per Controller (XInput-Auslösung):** dieselbe Aktion wie in Kriterium 4, ausgelöst über `confirm` am Controller, während ICHI im Vordergrund ist; einmal mit minimiertem Spielfenster. Es gelten dieselben Erwartungen wie in 4 (unterstützte Fenster werden fokussiert, `FOCUS_WINDOW_FAILED` nur in nachvollziehbaren Fällen, kein automatischer zweiter Versuch). Lehnt Windows den Aufruf bei reiner XInput-Eingabe grundsätzlich ab ([A] oben), ist das ein Befund für eine Architekturentscheidung, kein Anlass für Umgehungen der Foreground-Sperre.
  - Schnellstart per Halten bzw. Controller und die übrigen Eingabekriterien stehen in ADR-0008 (PH §8) und gehören nicht zu T2.

## Offene Nachweise
- Aus S2 offen, Prüfung in der Launch-Abnahme T2: Steam- und Epic-Kaltstart, Epic-Launch über URI, Langzeitverhalten, „Zum Spiel wechseln“ mit Maus und Tastatur, Vordergrund nach Spielende, praktischer externer Start, Spiel überlebt Schließen bzw. Absturz von ICHI (Kriterien 1–7 unter „Konsequenzen“). „Zum Spiel wechseln“ per XInput: Kriterium C1 der Controller-Aufgabe.
- Nicht gemessen und kein Abnahmepunkt: Zuordnungsquote über mehrere Spiele; Spiele mit Exe außerhalb des Installationsordners.
- Epic-Launch: freigegeben (ADR-0013). Die Release-Sperre bis R2 ist seit 2026-12-10 gegenstandslos (ADR-0006).
