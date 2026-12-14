# ADR-0008: Controller-Input-Architektur

- Status: **Accepted** (2026-12-08). Bedingungen: Spike S1 bestätigt den Implementierungsort Rust/`gilrs` (sonst gilt der Fallback hinter demselben Vertrag), dazu Latenz, Fokus- und Hintergrundverhalten, Steam-Input-Doppelungen, Familienerkennung und Vibration (`gilrs::ff` unter Windows [A]). Die Druck/Halten-Regeln sind mit der CD-Spezifikation abgeglichen.
- Bezug: E8 (Zurück-Regeln und Haltegesten gelten produktweit); CD-Konzept §6.1–6.5 und §11.1; CD-Spezifikation `docs/design/interaction-press-hold.md` (Worktree creative-director, Stand 2026-12-08), im Folgenden **PH**
- Präzisiert 2026-12-09 (Abgrenzung zu ADR-0007 bei der T2-Vorbereitung, PO-Entscheidung E1): Gating-Bedingung im Kontext an die Entscheidung angeglichen; Zuordnung von Launch und „Zum Spiel wechseln“ zu den Aufgaben.

## Kontext
- Die UI konsumiert ausschließlich semantische Aktionen; rohe Buttons sieht sie nicht.
- Gebraucht werden Phasen (down, up, repeat, hold, cancel), eine Analogachse zum Scrollen, die Gerätefamilie für die Glyphen, eine tauschbare Belegung von Bestätigen und Zurück sowie konfigurierbare Werte für Repeat, Stick, Halten und Entprellung.
- Hält ICHI nicht den Fokus oder ist ein Spiel im Vordergrund, dürfen keine Eingaben wirken (siehe „Gating“). Ein laufendes Spiel allein sperrt die Eingaben nicht: Ist ICHI bei `running` im Vordergrund, wirken sie, z. B. für „Zum Spiel wechseln“ (ADR-0007).
- Die Haltegesten gelten produktweit (E8), sind aber abschaltbar.

## Optionen
1. **Rohinput und Aktions-Mapping in Rust** (`gilrs`; Windows.Gaming.Input bzw. XInput), Fokus, Back-Stack und Druck/Halten-Auswertung im Frontend.
2. Alles im Frontend über die WebView2-Gamepad-API. Einfacher, aber [A] fokusabhängig, und eine erste Nutzerinteraktion ist nötig.
3. `windows`-Crate mit XInput direkt. Minimal, aber nur Xbox-kompatible Controller und keine VID/PID.

## Entscheidung
Option 1, vorbehaltlich S1. **Fallback** ist Option 2 hinter **demselben** Vertrag. Die UI ändert sich dann nicht.

### Aktionssatz
`navigate.up|down|left|right`, `confirm`, `back`, `context`, `filter`, `tab.prev|next`, `page.prev|next`, `menu`, `view`
- `Home`: gestrichen, Guide bleibt OS bzw. Steam vorbehalten.
- `Search`: gestrichen, im Fullscreen-MVP gibt es keine Textsuche.
- `quickLaunch` ist keine Aktion, sondern `confirm` + `hold` auf einer GameCard im Fullscreen (PH §5).

### Events und Commands
```ts
// Rust → Frontend
input_action { action: Action; phase: "down"|"up"|"repeat"|"hold"|"cancel"; source: "gamepad"; deviceId: number; t: number }
input_axis   { axis: "scroll.y"; value: number; t: number }   // -1..1 nach Deadzone, nur solange ≠ 0, max. 60 Hz
input_device { deviceId: number; connected: boolean; family: "xbox"|"playstation"|"nintendo"|"generic"; supportsRumble: boolean }
// Frontend → Rust
input_config_get() -> InputConfig
input_config_set(InputConfig) -> ()           // wirkt sofort, ohne Neustart
input_rumble { deviceId; low: 0..1; high: 0..1; durationMs }   // fire-and-forget, Fehler werden still ignoriert (optional, s. u.)
```

### Phasenregeln der Engine (Abgleich mit PH §7.1)

| PH | Forderung | Haltung | Umsetzung |
|---|---|---|---|
| R1 | zusätzliche Phase `cancel` | **bestätigt** | `cancel` beendet einen Druck ohne Auslösung. Danach folgt für diesen Druck kein `up`. |
| R2 | Gerätetrennung führt zu `cancel` statt `up` | **bestätigt** | Für jede gehaltene Taste des Geräts `cancel`, danach `input_device{connected:false}`. |
| R3 | Fokusverlust bzw. Spiel im Vordergrund führt sofort zu `cancel`; beim Fokusgewinn **kein** synthetisches `up`; eine noch gehaltene Taste wirkt erst nach ihrem physischen `up` wieder | **bestätigt**. Das **ersetzt** die Regel aus dem Architect-Nachtrag §1 („beim Wiedererlangen ein `up`“). | Die Engine markiert beim Fokusgewinn alle gedrückten Tasten als *gesperrt bis Loslassen*. Sie erzeugt kein `down` mitten in einem Druck. |
| R4 | monotoner Zeitstempel `t` an jedem `input_action` | **bestätigt, mit Einschränkung** | `t` = ms seit Start der Engine, aus `std::time::Instant` (monoton). **Einschränkung:** `t` ist nur innerhalb von `source:"gamepad"` vergleichbar und **nicht** mit `performance.now()` der Tastaturereignisse im Frontend (zwei getrennte Uhren). Für das Halte-Feedback genügt das: Die UI richtet die Linie am Empfang von `down` aus. `down` und `hold` haben etwa dieselbe IPC-Latenz, und die Gleichstand-Regel (PH §7.2: Linie bleibt voll stehen, bis `hold` kommt) fängt Abweichungen ab. `t` dient der Reihenfolge, Dauern und deterministischen Tests. Eine Uhrensynchronisation ist im MVP nicht vorgesehen. |
| R5 | optional `input_rumble` + `supportsRumble` | **bestätigt als optional, nicht MVP-blockierend** | **[A]** Ob `gilrs` unter Windows zuverlässig Force Feedback liefert (Modul `gilrs::ff`; für XInput bzw. Windows.Gaming.Input), ist ungeprüft. Ebenso **[A]**, ob Steam Input Vibration abfängt. S1 prüft beides. Ohne Unterstützung gilt `supportsRumble=false`, und `input_rumble` ist wirkungslos. PH §3.5 erlaubt den ersatzlosen Wegfall. |
| R6 | `hold` genau einmal pro Druck, nach `holdMs` ab `down`, nur für Aktionen in `holdActions` (MVP `confirm`, `menu`); danach normales `up` | **bestätigt** | Das stimmt mit dem Nachtrag überein; jetzt ist es ausdrücklich „einmal pro Druck“. |
| R7 | kein `repeat` für Aktionen mit `hold` | **bestätigt** | `repeat` gibt es nur für `navigate.*` und `page.*`. |
| §7.2 | `holdGestures=false` → Engine sendet kein `hold` | **bestätigt** | Die UI liest denselben Wert über `input_config_get`, um auf GameCards auf Auslösung bei `down` umzuschalten. |
| §6/§7.2 | `debounceMs` (0/150/300/500) und `bounceFilterMs` 15 (fest) | **bestätigt** | `bounceFilterMs`: Ein `down`/`up`-Paar kürzer als 15 ms wird komplett verworfen. `debounceMs`: Ein `down` derselben Taste innerhalb der Spanne nach dem letzten `up` wird verworfen, **samt seinem `up`** (keine verwaisten `up`). **[A]** Bei Polling mit etwa 120 Hz (8,3 ms) und Zustandsabfrage über XInput bzw. WGI ist Prellen auf Poll-Ebene selten; der Filter ist trotzdem billig. |
| §2.2.4 | Gerätebindung `(source, deviceId)` | **bestätigt** | Jede Phase trägt `deviceId`. Die Bindung wertet der Fokusmanager aus. |

### Konfiguration
Gespeichert in den Settings; live änderbar über `input_config_get/set`.
```
repeatDelayMs 400 · repeatRateMs 90 · repeatFastAfterMs 1500 · repeatFastRateMs 50
stickThreshold 0.5 · stickRelease 0.3 · 8-Wege/22,5° mit Hauptachsen-Bias
swapConfirmBack false
holdMs 600 (400|600|900|1200) · holdActions ["confirm","menu"] · holdGestures true · holdRumble true
debounceMs 0 (0|150|300|500) · bounceFilterMs 15 (fest, nicht in der UI)
```
- `holdFeedbackDelayMs = min(200, holdMs/3)` wird in der UI berechnet (PH §3.1). Dafür ist kein Engine-Parameter nötig.
- `swapConfirmBack` wird in Rust angewendet; die UI sieht immer semantisch `confirm` und `back`. Halten funktioniert mit der Taste, die auf `confirm` gemappt ist (PH §6).
- Name `holdGestures` statt `holdGesturesEnabled` (Benennung nach PH).

### Tastatur, Modalität, Gerätefamilie
- **Tastatur** wird im Frontend auf dieselbe `input_action`-Struktur mit `source:"keyboard"` und `t = performance.now()` gemappt.
  - OS-Autorepeat wird ignoriert; eigene Timer arbeiten mit denselben Konfigurationswerten.
  - `cancel` bei `blur` des Fensters.
  - Enter halten = Schnellstart nur im Fullscreen (PH §4.2).
- **Modalität** (`pointer`/`keyboard`/`gamepad`) wird im Frontend-Store aus dem letzten Ereignis abgeleitet; es gibt dafür kein Rust-Event.
- **Familie per VID:** Microsoft 0x045E → xbox, Sony 0x054C → playstation, Nintendo 0x057E → nintendo, sonst generic. Unter XInput ohne VID ist die Familie xbox.
  - **[A] Risiko:** Steam Input meldet einen DualSense als Xbox-Pad (S1).

### Gating
- Ohne Fokus von ICHI bzw. mit einem Spiel im Vordergrund werden keine Aktionen ausgeliefert. Beim Übergang dorthin wird für gehaltene Tasten `cancel` gesendet (R3).
- Polling mit etwa 120 Hz nur bei fokussiertem ICHI.

### Druck gegen Halten (Fokusmanager, Frontend): mit PH abgeglichen
- Die Regel stammt vom Architect und wurde von PH §0/§2 übernommen und präzisiert:
  - Hold-Elemente lösen bei `up` aus, sofern vorher kein `hold` kam.
  - Alle anderen Elemente lösen bei `down` aus.
  - `back` löst immer bei `up` aus.
- Die Zustandsmaschine pro Druck, die Ursprungs- und Gerätebindung, die Abbruchbedingungen (zweite Aktion, Fokuswechsel, Moduswechsel, Verfall nach `holdMs` + 10 s) und die Prüfung „erlaubt“ im Moment des Auslösens liegen **im Fokusmanager** (PH §2.3–2.4, §7.3). Die Engine liefert dafür nur Phasen, `deviceId` und `t`.
- Hold-Elemente im MVP (PH §5):
  - **H1** GameCard im Fullscreen (Halten = Schnellstart, nur bei Status `ready`, ADR-0007)
  - **H2** `menu` im Desktop, nur Gamepad (Halten = Fullscreen öffnen, ADR-0009)
- Die UI löst eine Halte-Aktion für Gamepad-Eingaben **nie** aus einem eigenen Timer aus. Maßgeblich ist das Engine-`hold` (PH §7.2).
- Akzeptanzkriterien: PH §8 (AK-PH1–PH20) gelten für Engine und Fokusmanager. Engine-seitig prüfbar sind PH7, PH14 (Timing), PH19 und PH20, mit simulierten Rohzuständen.

### Abgrenzung zu ADR-0007: Launch und „Zum Spiel wechseln“ (2026-12-09)
- **Ausgelöst** werden Start und „Zum Spiel wechseln“ immer im Frontend über dieselben Commands (`game_launch`, `game_focus_window`, ADR-0007), egal ob per Maus, Tastatur oder Controller. Die Engine kennt keine Spielaktionen; sie liefert nur `input_action`. Es gibt daher keinen zweiten Startweg für Controller.
- **T2 (Launch, PO-Entscheidung E1):** Commands, Status, Sessions und die Auslösung per Maus und Tastatur im Desktop (ADR-0007, Kriterien 1–7). Keine Abhängigkeit von dieser Engine.
- **Controller-Aufgabe (nach S1):** Engine, Fokusmanager und die Auslösung derselben Commands per Controller, darunter „Zum Spiel wechseln“ per `confirm` (ADR-0007, Kriterium C1) und der Schnellstart H1 (PH §5, AK-PH1–PH4, PH16).
- **Fullscreen-Aufgabe:** H1 und die Tastatur-Schnellstarts des Fullscreens (Enter halten, Shift+Enter; PH §4.2) setzen den Fullscreen voraus. Sie hängen an `game_launch` aus T2, gehören aber nicht zu T2.
- **Desktop-Schnellstart** per Doppelklick bzw. Ctrl+Enter (PH §4.3) ist Maus bzw. Tastatur, hängt nicht an der Engine und gehört zu T2 (PO-Entscheidung O-T2-5, 2026-12-09), ebenso der Spielen-Button.
- **Befund Widerspruchsprüfung:** Zwischen Schnellstart per Halten (E8, PH) und ADR-0007 gibt es keinen Widerspruch: H1 ist nur bei `ready` erlaubt (PH §5, AK-PH4), ein Start ist in jedem Fall genau ein `game_launch`, und ein Spiel im Vordergrund sperrt die Eingaben (Gating, PH §5 „Nach dem Schnellstart“). Der einzige Widerspruch lag im Kontext („läuft ein Spiel“ sperrt Eingaben); er hätte „Zum Spiel wechseln“ per Controller ausgeschlossen und ist oben korrigiert.

**Fokus und Back-Stack:** im Frontend (`shared/focus`), nach CD §6.3–6.5 und E8. `back` beendet ICHI nie direkt; dafür gibt es den Verlassen-Dialog.

## Konsequenzen
- Die Engine (Deadzone, Hysterese, Repeat, Hold, Cancel, Entprellung, Tausch, Sperre nach Fokusgewinn) ist in Rust unit-testbar, mit Folgen von Rohzuständen samt Zeit.
- Der Fokusmanager ist im Frontend testbar, mit simulierten `input_action`-Folgen.
- Pro Aktion fällt eine IPC-Latenz an [A, S1 misst p50 und p95; Ziel < 50 ms vom Button bis zum Fokuswechsel].
- Die Schnellstart-Latenz für einen Tipp auf einer GameCard (Auslösung bei `up`) ist bewusst in Kauf genommen (PH §4.4).

## Offene Punkte
- S1: Verhalten mit und ohne Fokus, Doppel-Input mit Steam Input, Familienerkennung, Latenz, **Force Feedback über `gilrs` unter Windows [A]**.
