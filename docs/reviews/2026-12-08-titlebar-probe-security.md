# Sicherheitsprüfung: Titelleisten-Prüfskript (Spike S3)

- Datum: 2026-12-08 · Rolle: ICHI Code Reviewer · Auftrag: task_f112a4cf0fce
- Methode: ausschließlich statisches Lesen. Nichts gestartet, gebaut oder geändert, keine Git-Operationen.

## Review-Votum: KEINE FREIGABE

Das Skript darf **nicht auf dem Arbeitsdesktop des Nutzers laufen**. Die Ursache des Vorfalls (falsches Verzeichnis, App nicht gestartet) ist behoben. Das Skript sendet aber weiterhin systemweite Eingaben, eine davon **bevor** geprüft ist, ob das Testfenster den Vordergrund hat.

## Geprüfter Umfang
- `spikes/s3-toolchain/titlebar-probe.ps1` (65 Zeilen, SHA-256 `c2501cea8ffe1c1096596147e241d297a45b82b7ad7943e52f061e2b9b86b06a`). Das Urteil gilt nur für diesen Stand.
- Suche nach Eingabe-, Fenster- und Fokus-APIs unter `spikes/` (ohne `node_modules`, `target`, `dist`, `gen`): Außer dem Skript nur `src/main.rs:131` (`set_focus` auf das eigene Fenster beim Zweitstart). Keine Treffer in den S4-Skripten und in `crate-eval`.
- Kontext: `docs/spikes/S3-toolchain.md`, `src/main.rs`, `tauri.conf.json`, `package.json`.
- Das in `S3-toolchain.md:75` beschriebene PowerShell-Skript für den Single-Instance-Test (`Start-Process`, `ShowWindow`) wurde unter `spikes/` **nicht gefunden** und ist ungeprüft.

Dateiangaben ohne Pfad beziehen sich auf `titlebar-probe.ps1`.

## Antworten auf die Fragen

### 1. Eingabewege
| API | Stelle | Reichweite |
|---|---|---|
| `keybd_event` Alt | :26, Aufruf :53 | global |
| `keybd_event` Win+Pfeil | :31, Aufrufe :57–60 | global |
| `mouse_event` Linksklick, Doppelklick | :29–30, Aufrufe :54–56 | global |
| `mouse_event` + `SetCursorPos` Ziehen | :32–33, Aufruf :61 | global |
| `SetCursorPos` Cursor zurücksetzen | :63 | global |
| `SetForegroundWindow`, `SetWindowPos` (topmost) | :23–26, :53–54 | auf `$h`, ändert Fokus und Z-Reihenfolge |

Kein `PostMessage`, `SendMessage`, `SendKeys` oder UI Automation. `S3-toolchain.md:99` nennt `SendInput`; tatsächlich werden `mouse_event` und `keybd_event` verwendet.

### 2. Bindung an das selbst gestartete Testfenster
**Nur teilweise.** `$h` stammt aus dem selbst gestarteten Prozess (:37–40), das ist gut. Die Eingaben selbst sind aber an kein Fenster gebunden: Windows stellt sie dem zu, was gerade vorne bzw. unter dem Cursor liegt. Die Prüfungen sind Momentaufnahmen davor (F2–F4). Titel, Klasse und PID des Handles werden nach :40 nicht erneut geprüft.

### 3. Sofortiger Abbruch vor jeder Eingabe
| Fall | Verhalten | Bewertung |
|---|---|---|
| Falsches Arbeitsverzeichnis | Pfad über `$PSScriptRoot`, `Test-Path` (:5–6) | behoben |
| Exe fehlt | Abbruch (:6) vor jeder Eingabe | gut |
| Kein Fenster nach ca. 10 s | Abbruch (:41), aber `finally` setzt trotzdem den Cursor (:63) | Lücke (F5) |
| Kein Vordergrund | **Alt wird vorher gesendet** (:53 → :26) | Fehler (F2) |
| Alter Build | keine Prüfung, jede vorhandene Exe wird getestet | Lücke (F6) |
| Zweite Instanz läuft | neuer Prozess beendet sich, Abbruch erst nach ca. 10 s; die laufende Instanz wird vorher wiederhergestellt und fokussiert (`main.rs:126–133`) | Lücke (F6) |
| Fokusverlust während des Tests | nur zwischen den Schritten geprüft, nicht während Doppelklick, Tastenfolge oder Ziehen | Fehler (F4) |

### 4. Globale Ereignisse ausgeschlossen?
**Nein.** Alle Tastatur- und Mausereignisse sind global. Win+Pfeil wird von der Windows-Shell verarbeitet, das Ziehen an den Rand braucht den echten Cursor und die echte Maustaste. Diese beiden Tests lassen sich auf einem gemeinsam genutzten Desktop nicht sicher auf ein Fenster beschränken.

### 5. Test ohne Benutzerinteraktion
Ja, aber nur in einer **isolierten Umgebung**. Empfehlung siehe unten.

## Findings (priorisiert)

### F1 · Blocker · Globale Eingaben auf dem Arbeitsdesktop
- **Stelle:** :19–20, :29–33.
- **Szenario:** Der Nutzer arbeitet, während der Test läuft (etwa 10 s Eingaben, mehrere Sekunden Pausen).
- **Auswirkung:** Klicks, Tasten oder Ziehvorgänge treffen fremde Fenster: Dateien verschieben, Schaltflächen auslösen, Fenster umordnen.
- **Empfehlung:** Nicht durch weitere Prüfungen lösbar. Nur isoliert ausführen oder Eingabetests entfernen.

### F2 · Blocker · Alt-Taste geht vor jeder Vordergrundprüfung an das aktive Fenster
- **Stelle:** :26 (`Fg`), Aufruf :53; erst danach `NeedFg`.
- **Evidenz:** `keybd_event(Alt down)` steht vor `SetForegroundWindow`. Zu diesem Zeitpunkt ist das Fenster des Nutzers aktiv. Schlägt die Fokussierung fehl, erhält dieses Fenster auch `Alt up`.
- **Szenario:** Genau der in `S3-toolchain.md:99` beschriebene Lauf (`spike window not foreground`). Mit dem vorliegenden Skriptstand ging dabei trotz Abbruch ein Alt-Tastendruck an das aktive Fenster.
- **Auswirkung:** Menüleiste wird aktiviert, folgende Eingaben des Nutzers lösen Menübefehle aus. Der Kopfkommentar (:2–3) „aborts before ANY input“ bzw. „every input step re-checks“ ist falsch.
- **Empfehlung:** Alt-Trick ersatzlos entfernen. Ohne Vordergrund abbrechen.

### F3 · Critical · Overlay-Ausnahme hebelt die Zielprüfung aus
- **Stelle:** :27, :47–48.
- **Evidenz:** `IsOverlay` verlangt nur topmost, Toolwindow, `L<=0`, `T<=0`, `R>=1920`. `WS_EX_TRANSPARENT` (click-through) wird nicht geprüft, die Höhe auch nicht, `1920` ist fest kodiert.
- **Szenario:** Eine nicht klickdurchlässige Leiste oder ein Overlay am oberen Rand erfüllt die Bedingung. Oder ein anderes Topmost-Fenster liegt unter dem Overlay über dem Spike: Was unter dem Overlay liegt, wird nie geprüft, und nach :54 ist der Spike nicht mehr topmost.
- **Auswirkung:** Klick, Doppelklick oder Ziehen auf ein fremdes Fenster.
- **Empfehlung:** Ausnahme entfernen. Liegt am Zielpunkt nicht `$h`, abbrechen; Overlays vor dem Test beenden.

### F4 · Critical · Wettlauf zwischen Prüfung und Eingabe
- **Stelle:** :30, :31, :32–33, :54–61.
- **Evidenz:** `TitlePoint` und `NeedFg` laufen einmal vor dem Schritt. Beim Doppelklick liegen 60 ms vor dem zweiten Klick, beim Ziehen hält das Skript die Maustaste über 1 s ohne weitere Prüfung. Bei :55, :56, :61 wird der Vordergrund außerhalb der Overlay-Ausnahme gar nicht geprüft. Der Zielpunkt des Ziehens wird nie geprüft.
- **Szenario:** Benachrichtigung, Dialog oder Alt+Tab während des Schritts. Nach Win+← (:59) öffnet Windows 11 je nach Einstellung Snap Assist; dann bricht `NeedFg` (:60) ab und die Auswahlansicht bleibt offen.
- **Auswirkung:** Rest der Eingabe geht an ein anderes Fenster.
- **Empfehlung:** In der isolierten Umgebung akzeptabel, auf dem Arbeitsdesktop nicht.

### F5 · Major · Cursor wird auch ohne Test und bei Abbruch versetzt
- **Stelle:** :36, :62–63.
- **Szenario:** Fenster nicht gefunden, oder der Nutzer greift ein und das Skript bricht ab. `finally` springt mit dem Cursor an die Startposition zurück.
- **Auswirkung:** Eingriff trotz Abbruch; ein laufender Ziehvorgang des Nutzers kann an falscher Stelle enden.
- **Empfehlung:** Nur zurücksetzen, wenn das Skript den Cursor bewegt hat; auf dem Arbeitsdesktop gar nicht.

### F6 · Major · Alter Build und zweite Instanz werden nicht erkannt
- **Stelle:** :5–6, :37–41; `main.rs:126–134`.
- **Szenario:** Während der manuellen Prüfungen M1–M6 läuft der Spike bereits; das Skript startet, die vorhandene Instanz wird nach vorn geholt.
- **Auswirkung:** Fremder Fokuswechsel, irreführende Meldung „window not found“. Ein veralteter Build liefert Ergebnisse, die als aktuell gelten.
- **Empfehlung:** Vor dem Start abbrechen, wenn `Get-Process s3-spike` etwas findet; Exe frisch bauen oder Zeitstempel/Hash prüfen und protokollieren.

### F7 · Major · Gedrückte Tasten des Nutzers und hängende Tasten
- **Stelle:** :31, :32–33, :62–65.
- **Szenario:** Der Nutzer hält Strg oder Umschalt, während Win+Pfeil gesendet wird (virtuellen Desktop wechseln bzw. Fenster auf anderen Monitor). Oder der Prozess wird zwischen „down“ und „up“ beendet.
- **Auswirkung:** Anderer Systembefehl als beabsichtigt; Win-Taste oder Maustaste bleibt logisch gedrückt, `finally` gibt nichts frei.
- **Empfehlung:** Vor Eingaben auf freie Modifier und Maustasten prüfen; im `finally` selbst gedrückte Tasten loslassen.

### F8 · Minor · Dokumentation überzeichnet die Absicherung
- `S3-toolchain.md:99–100`: „Das Skript ist seitdem abgesichert“ und `SendInput` sind unzutreffend (F2, Frage 1). Nach F2 korrigieren.

### Risiko (nicht verifiziert)
Das Skript setzt keine DPI-Awareness und nimmt `y=0` als oberen Rand an (:45, :61). Bei 150 % (M6) oder mehreren Monitoren können Zielpunkte abweichen.

## Positive Beobachtungen
- Exe-Pfad relativ zum Skript, `$ErrorActionPreference = 'Stop'`, Abbruch bei fehlender Exe oder fehlendem Fenster.
- `Stop-Process` trifft nur die PID des selbst gestarteten Prozesses (:64).
- Die Kopfzeile warnt vor echten Eingaben, und der Vorfall ist offen dokumentiert.

## Empfehlung
1. **Jetzt:** Eingabeteil (:15, :19–20, :25–33, :53–63) aus dem Skript entfernen oder die Datei löschen. M2–M6 stehen bereits als manuelle Prüfungen in `S3-toolchain.md:147–154` und decken die Fragen ab. Das ist der kleinste und sicherste Weg.
2. **Falls Automatisierung nötig wird:** nur in **Windows Sandbox oder einer Hyper-V-VM**. Das Skript muss außerhalb davon vor jeder Aktion abbrechen (positive Kennung der Testumgebung, in der Sandbox z. B. Benutzer `WDAGUtilityAccount`). Das Sandbox- bzw. VM-Fenster darf während des Laufs voraussichtlich nicht minimiert werden. WebView2 in der Sandbox ist vorab zu prüfen. Beides nicht verifiziert.
3. **Ohne Eingaben auf dem Host möglich:** Fensterstile und DPI lesen (:50–51). UI Automation (`WindowPattern`, `InvokePattern`) oder `WM_SYSCOMMAND` können Maximieren, Minimieren und die App-Schaltflächen prüfen. Sie ersetzen **nicht** den Nachweis für Doppelklick auf die Drag-Region, Win+Pfeil und Aero Snap. Auch solche Skripte starten ein Fenster und brauchen vorher eine Freigabe.
4. Nicht empfohlen: reine `PostMessage`-Simulation (testet nicht die echte Nutzergeste) und ein zweiter Desktop auf demselben Rechner (synthetische Eingaben wirken nur auf dem aktiven Eingabedesktop).

## Pflichtauflagen
1. Bis auf Weiteres kein automatisierter GUI-Test mit Eingaben auf dem Arbeitsdesktop.
2. Vor jedem Lauf in einer isolierten Umgebung: Umgebungssperre (Empfehlung 2), F2 und F3 entfernt, F5–F7 behoben.
3. Kopfkommentar und `S3-toolchain.md` korrigieren.
4. Das Single-Instance-Testskript vorlegen, falls es erneut laufen soll.
5. Geänderten Stand erneut unabhängig prüfen lassen.

## Testbewertung
Es gibt keinen Test der Schutzlogik. Ein Nachweis „bei Abbruch wurde keine Eingabe gesendet“ fehlt; F2 und F5 zeigen, dass er heute nicht bestehen würde.

## Restrisiken
Nur statisch geprüft; das Laufzeitverhalten (Vordergrundsperre, Snap Assist, DPI, `LumoTray`-Overlay) ist nicht verifiziert. Welcher Skriptstand beim Vorfall und beim abgebrochenen Lauf lief, ist nicht belegbar.

## Abschluss
**KEINE FREIGABE** für die Ausführung auf dem Nutzer-Desktop. Erneute Prüfung, wenn entweder der Eingabeteil entfernt ist oder die Auflagen 2 und 3 erfüllt sind.
