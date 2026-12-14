# Nachtrag Architect: Abgleich mit dem Creative-Konzept

Stand 2026-12-08. Status: Vorschlag. Kennzeichnung wie im Hauptbericht: **[F]** Fakt, **[A]** zu verifizierende Annahme.

Aufwand gilt für den MVP: **S** ≤ 1 Tag, **M** 2–4 Tage, **L** > 1 Woche.

## Kurzergebnis
| # | Thema | Haltung | Aufwand |
|---|---|---|---|
| 1 | Input-Vertrag | übernommen mit drei Anpassungen: `Home` und `Search` gestrichen, `quickLaunch` als Phase `hold`, Analogachse als eigenes Event | M |
| 2 | Spielzustand | übernommen. Der Status wird im Core abgeleitet und per eigenem Event gepusht. Timeout 90 s mit `error`, aber ein spät erscheinender Prozess wird trotzdem `running`. `userMessage` kommt aus dem Frontend-Katalog. | M |
| 3 | Artwork | angepasst. Im MVP: Breite/Höhe, `dominantColor`, `hasAlpha` und ein 300-w-Thumb plus Original. Kein vorgerechneter Blur. Neue Abhängigkeit: `image`-Crate. | M |
| 4 | Spielzeit/zuletzt gespielt | angepasst. Steam-Werte aus `localconfig.vdf` [A] als Startwert. Für Epic gibt es keine lokale Quelle [A]. | S–M |
| 5 | Vordergrund nach Spielende | angepasst: best effort mit Fallback „Taskleiste blinkt“, abschaltbar, keine Workarounds gegen die Foreground-Sperre | S |
| 6 | Moduswechsel/Monitor/frameless | übernommen; bestätigt das Ein-Fenster-Modell in ADR-0009. Der Zustand liegt in einem gemeinsamen Store, nicht in den Kompositionswurzeln. | M |

---

## 1. Input-Vertrag (Vorschlag für ADR-0008)

**Bereinigter Aktionssatz** (Namen wie im CD-Konzept):
`navigate.up|down|left|right`, `confirm`, `back`, `context`, `filter`, `tab.prev|next`, `page.prev|next`, `menu`, `view`

Änderungen gegenüber meinem Bericht:
- **`Home` gestrichen.** Das CD-Konzept lässt Guide ebenfalls unbelegt; der Knopf ist OS oder Steam vorbehalten.
- **`Search` gestrichen.** Im Fullscreen gibt es im MVP keine Textsuche (CD A-10). `filter` ersetzt sie.
- **`quickLaunch` ist keine eigene Aktion.** Es ist `confirm` in der Phase `hold`. Die Engine kennt `hold` generisch für alle Aktionen; was ein Hold bewirkt, entscheidet die UI. Dasselbe gilt für „Menu halten“.

**Events (Rust → Frontend):**
```ts
input_action   { action: Action; phase: "down"|"up"|"repeat"|"hold"; source: "gamepad"; deviceId: number }
input_axis     { axis: "scroll.y"; value: number /* -1..1, nach Deadzone */ }   // nur solange ≠ 0, max. 60 Hz
input_device   { deviceId: number; connected: boolean; family: "xbox"|"playstation"|"nintendo"|"generic" }
```

**Tastatur und Modalität:**
- Tastatur wird im Frontend auf **dieselbe** Struktur `input_action` mit `source:"keyboard"` gemappt. Das läuft ohne IPC.
- OS-Autorepeat (`e.repeat`) wird ignoriert; stattdessen laufen dieselben Repeat-Timer mit derselben Konfiguration. So fühlt sich die Bedienung einheitlich an.
- **`modality` wird im Frontend abgeleitet**, aus der letzten `source` bzw. dem letzten Pointer-Event. Ein Rust-Event dafür wäre redundant, weil Rust Maus und Tastatur gar nicht sieht.
- Die CD-Anforderung `{modality, gamepadFamily}` erfüllt ein Frontend-Store, der aus `input_action` und `input_device` gespeist wird.

**Gerätefamilie per VID/PID:**
- Microsoft 0x045E → xbox, Sony 0x054C → playstation, Nintendo 0x057E → nintendo, sonst generic.
- **[A]** `gilrs` stellt VID/PID unter Windows bereit; unter reinem XInput gibt es keine VID/PID, dann ist die Familie `xbox`.
- **[A] Risiko**: Steam Input virtualisiert DualSense-Controller als Xbox-Pad. Die Glyphen zeigen dann Xbox, solange Steam läuft. Das wird in Spike S1 geprüft und gegebenenfalls als bekannte Einschränkung dokumentiert.

**Konfiguration** (in Settings persistiert; `input_config_get/set` wird sofort ohne Neustart wirksam, für das Tuning in der Design QA):
```
repeatDelayMs 400 · repeatRateMs 90 · repeatFastAfterMs 1500 · repeatFastRateMs 50 · holdMs 600
stickThreshold 0.5 · stickRelease 0.3 · axisBias main (8-Wege, 22,5°) · swapConfirmBack false
```
- `swapConfirmBack` wird **in Rust** angewendet. Die UI sieht immer semantisch `confirm` und `back`; die Glyphen-Zuordnung bekommt sie über die Settings.
- `repeat` wird nur für `navigate.*` und `page.*` erzeugt. `hold` wird nur für `confirm` und `menu` erzeugt (über die Konfiguration erweiterbar).

**Gating** wie im Hauptbericht: Ohne Fokus von ICHI oder mit einem Spiel im Vordergrund werden keine Events gesendet. Beim Wiedererlangen des Fokus wird für alle gehaltenen Buttons ein `up` erzeugt, damit kein hängendes Repeat entsteht.

**Konflikt mit dem CD-Konzept, zu klären mit dem CD:**
- §6.2 verlangt, dass `confirm` bei *down* auslöst, und dass ein Hold von 600 ms auf `confirm` den Schnellstart auslöst. Beides gleichzeitig geht nicht: Ein Auslösen bei *down* hat bereits aktiviert, bevor der Hold erkannt wird.
- Vorschlag:
  - Auf Elementen mit Hold-Funktion (Cover, Shelf) löst `confirm` bei *up* aus, sofern vorher kein `hold` kam.
  - Überall sonst löst `confirm` bei *down* aus.
- Die Engine liefert alle Phasen; die Regel liegt im Fokusmanager.

## 2. Spielzustand

**Ableitung:** im Core (`ichi-core::library::status`), als reine Funktion. Die Reihenfolge ist zugleich die Priorität:
1. `launching` / `running`: aus der Session-Zustandsmaschine, nur im Speicher
2. `error`: im Speicher, bis zu „Erneut versuchen“, zum nächsten erfolgreichen Start oder zum App-Neustart
3. `missing`: `Installation.state = missing`, oder die Exe wurde beim Startversuch nicht gefunden
4. `unavailable`: Adapter-Status `NotInstalled` oder `error` (Launcher fehlt)
5. `ready` / `notInstalled`: ob eine Installation existiert. Laut Produktannahme P2 ist `notInstalled` im MVP leer, bleibt aber im Enum.

**Zur Regel „Events tragen nur IDs“:**
- Diese Regel wird präzisiert: Der Spielstatus ist klein, ändert sich häufig und ist zeitkritisch. Er wird deshalb **vollständig** gepusht. Ganze Objekte (Titel, Artwork, Metadaten) werden weiterhin per Command geholt.
- `library_list` und `game_get` enthalten den Status ebenfalls, damit beim ersten Laden kein Event nötig ist.
```ts
game_status_changed { gameId; status: GameStatus; runningSince?: string /*ISO*/; errorCode?: ErrorCode; errorParams?: Record<string,string> }
session_ended       { gameId; durationMinutes: number }   // für den Toast „Gespielt: 43 min“
```

**`userMessage`:** Vorschlag zur Anpassung. Der Core liefert einen stabilen `errorCode` plus Parameter (z. B. `{launcher:"Epic Games Launcher", path:"D:\\…"}`). Den lesbaren Satz erzeugt das **Frontend** aus seinem Sprachkatalog (DE/EN, CD A-17). Dann gibt es Übersetzungen nicht doppelt, in Rust und in TS.

Codes für den MVP:
- `LAUNCH_TIMEOUT`
- `LAUNCHER_NOT_FOUND`
- `EXE_NOT_FOUND`
- `URI_HANDLER_FAILED`
- `SPAWN_FAILED`
- `INTERNAL`

**Timeout:**
- Übernommen: **90 s → `error` (`LAUNCH_TIMEOUT`)**. Der Wert ist konfigurierbar.
- Anpassung: Erscheint der Prozess nach dem Timeout doch noch (Steam-Update beim ersten Start, Redistributables), wechselt der Status von `error` direkt zu `running`, und die Session wird mit `origin=ichi_launch` erfasst.
- Der Fehlertext muss das zulassen, etwa: „Kein Spielprozess gefunden. Der Launcher arbeitet eventuell noch.“

## 3. Artwork

**Im MVP, verarbeitet einmal beim Einlesen in den Cache, im Hintergrund-Task:**
- `width`, `height`, `dominantColor` (Durchschnitt bzw. einfaches Histogramm auf 32×32 herunterskaliert, als Hex), `hasAlpha` (Farbtyp mit Alpha und mindestens ein Pixel unter 255; wird für alle Arten gespeichert, nur bei Logos genutzt).
- **Cover in zwei Größen:** Original (bei Steam typischerweise 600×900 [A]) plus ein 300-w-Thumb als JPEG q85, erzeugt im Core.
  - Begründung: 500 Titel auf iGPU (CD A-12). Das Dekodieren von 600-w-Bildern im virtualisierten Raster ist machbar, der Thumb senkt aber Speicher und Scroll-Ruckeln spürbar [A, in Design QA messen].
- Felder in der Tabelle `artwork`: `width`, `height`, `dominant_color`, `has_alpha`, `variant` (`original` | `w300`).

**Abhängigkeit:** `image` (Features `jpeg`, `png`, `webp` zum Dekodieren; `jpeg` zum Kodieren) [F: kann dekodieren, skalieren und JPEG kodieren].
- Alternative ist `imagesize`, das nur Maße liefert; das reicht nicht für Farbe und Alpha. `image` wird ohnehin gebraucht.
- Kosten: Build-Zeit und etwa 1–2 MB Binary [A].

**Nicht im MVP: vorgerechneter Blur-Backdrop.** Ersatz ist CSS `filter: blur()` auf dem 300-w-Thumb, hochskaliert. Das ist bei einem einzelnen Backdrop pro Screen günstig [A, in Design QA auf iGPU prüfen]. Ein Nachrüsten im Core wäre später eine weitere `variant` ohne Vertragsbruch.

**Auslieferung:** ADR-0010 wird hiermit konkreter. Vorschlag ist das eigene Schema `ichi-img://<artworkId>/<variant>`. Die UI bekommt so keine Pfade, und der Core kann `original` oder `w300` gezielt liefern.

## 4. Spielzeit und „zuletzt gespielt“

- **Steam [A, starke Annahme, in S4 mit echten Dateien verifizieren]:**
  - Datei: `<Steam>/userdata/<accountId>/config/localconfig.vdf`
  - Pfad darin: `UserLocalConfigStore/Software/Valve/Steam/apps/<appid>`
  - Erwartete Felder: `LastPlayed` (Unix-Zeit), `Playtime` (Minuten), `Playtime2wks`
  - Bei mehreren Nutzern unter `userdata` wird der aktive Nutzer gewählt (aus `config/loginusers.vdf`, `MostRecent=1`, bzw. aus der Registry `ActiveProcess/ActiveUser` [A]).
  - **[A]** Steam schreibt die Datei vermutlich verzögert, beim Beenden des Spiels oder von Steam. Der Wert ist also ein Startwert, keine Live-Quelle.
  - **[A]** `appmanifest_*.acf` enthält ein `LastPlayed`, das als Zweitquelle dienen kann.
- **Epic [A]:** Mir ist keine lokale Datei mit Spielzeit oder letztem Start bekannt. Epic führt Spielzeit serverseitig, nur über inoffizielle API. Im MVP gilt deshalb: Spielzeit für Epic kommt nur aus ICHI-Sessions, sonst `null`; die UI blendet sie aus (CD §11.2.2).
- **Modell:** Zwei neue Felder am Listing: `platform_playtime_min?` und `platform_last_played_at?` (Quelle: Snapshot des Adapters).
  - **Anzeige:** `playtimeMinutes` ist der Plattformwert, sofern vorhanden, sonst die ICHI-Summe. Steam zählt Starts über ICHI selbst mit; eine Addition würde **doppelt zählen**. `lastPlayedAt` ist das Maximum aus Plattformwert und ICHI-Session.
  - **Sortierung** nach Spielzeit: Spiele mit `null` stehen am Ende.

## 5. Vordergrund nach Spielende (CD §11.3.4)

- **[F]** Windows erlaubt `SetForegroundWindow` nur unter Bedingungen, etwa wenn der Prozess die letzte Eingabe erhalten hat oder selbst im Vordergrund ist. Sonst blinkt nur der Taskleisteneintrag.
- **[A]** XInput-Eingaben an ICHI zählen dafür nicht als Eingabe.
- **Realistisch ist:**
  1. Bei `session_ended` ruft der Core Tauris `set_focus()` auf.
  2. Ist ICHI nach 500 ms nicht im Vordergrund, folgt `request_user_attention` (Taskleiste blinkt).
- **[A]** Im typischen Fullscreen-Fall liegt ICHI in der Z-Reihenfolge direkt hinter dem Spiel. Windows aktiviert es dann beim Spielende ohnehin. Dafür muss ICHI beim Spielstart sichtbar bleiben und darf nicht minimiert werden (betrifft CD A-4 „minimieren“).
- **Abgelehnt:** Workarounds gegen die Sperre (`AttachThreadInput`, simulierte Alt-Taste, `LockSetForegroundWindow`-Tricks). Sie sind fragil, verhalten sich wie Malware und können mit Anti-Cheat kollidieren.
- **Die Einstellung ist abschaltbar.** Die Abnahme erfolgt als Messung in Spike S2: Quote „ICHI im Vordergrund nach Spielende“ für Steam, Epic und lokal, jeweils für Fullscreen und Desktop.

## 6. Moduswechsel, Monitorwahl, frameless (CD §11.3.2/3, A-6)

- **Passt zum Ein-Fenster-Modell und stützt es:** Ohne zweites Fenster gibt es keine Zustandssynchronisation.
- **Bedingung für „kein Zustandsverlust“:** Route-Stack, Scrollposition und Fokus-ID **je Modus** liegen in einem gemeinsamen Store in `shared/`, nicht im Komponenten-State der Wurzel.
  - Beim Wechsel wird die inaktive Wurzel entfernt und beim Zurückwechseln aus dem Store wiederhergestellt. Der Mechanismus ist derselbe wie bei der Fokuswiederherstellung, die ohnehin nötig ist.
  - Beide Wurzeln versteckt gemountet zu halten wäre einfacher, verdoppelt aber DOM und Listener. Das wird nur zurückgestellt.
- **Wechsel zu Fullscreen:**
  1. Desktop-Fenstergeometrie merken.
  2. Fenster per `set_position` auf den Zielmonitor verschieben.
  3. `set_fullscreen(true)` aufrufen.
  - **[A]** Unter Windows ist Tauris `set_fullscreen` randloses Vollbild, nicht exklusiv. Das ist so gewollt.
- **Zurück:** `set_fullscreen(false)` und Geometrie wiederherstellen. Der Monitor ist dabei verschwunden? Dann wird der primäre Monitor genutzt.
- **Monitorwahl:** Ein Command `monitors_list` liefert `{id, name, isPrimary, width, height, scaleFactor}` aus `available_monitors()`.
  - **[A]** Monitor-Namen (`\\.\DISPLAYn`) sind nach dem An- und Abstecken nicht stabil. Gespeichert werden Name plus Auflösung und Position als Wiedererkennung; Fallback ist der primäre Monitor.
  - DPI-Wechsel zwischen Monitoren meldet Tauri über `ScaleFactorChanged`. Die UI liest `fsScale` aus der Viewportgröße (CD §10.1).
- **Frameless (A-6):** `decorations: false` plus eigene Titelleiste mit `data-tauri-drag-region`.
  - **[A] Risiko:** Ohne native Caption fehlen Snap-Layouts beim Hover auf „Maximieren“ und Teile des Aero-Snap-Verhaltens. Das wird in S3 geprüft.
  - Alternative: native Titelleiste mit Dark-Mode-Farbe, also weniger Markenwirkung bei null Risiko. Das ist eine Entscheidung des CD, falls S3 negativ ausfällt.
- **ADR-0009** wird um Folgendes ergänzt: Store-Pflicht für den Navigationszustand, Monitor-Persistenz, Frameless-Bedingung.

## Folgen für die Dokumente
- **ADR-0008:** Aktionssatz, Event-Payloads, Konfiguration, Gating, Regel für Hold gegen Down.
- **ADR-0007:** Status-Ableitung, `game_status_changed`, 90-s-Timeout mit spätem Übergang zu `running`, Vordergrund best effort.
- **ADR-0010:** `image`-Crate, Varianten, Metadatenfelder, `ichi-img://`.
- **ADR-0004:** Felder `platform_playtime_min` und `platform_last_played_at`.
- **Spike S4** wird erweitert um `localconfig.vdf` und `loginusers.vdf`. **S2** wird erweitert um die Vordergrund-Quote. **S3** wird erweitert um das Frameless-/Snap-Verhalten.
- **Erste Aufgabe T1 bleibt unverändert.** Status, Input und Artwork folgen später.
