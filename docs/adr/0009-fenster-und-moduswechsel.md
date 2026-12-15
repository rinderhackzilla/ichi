# ADR-0009: Fenster und Moduswechsel

- Status: **Accepted** (2026-12-08). Bedingung (eigene Titelleiste aus S3): **erledigt 2026-12-08 durch Entscheidung des Projektverantwortlichen**: native Windows-Titelleiste im MVP (siehe „Titelleiste“).
- Bezug: E4, E8, D2, D4; ADR-0001, ADR-0002, ADR-0007, ADR-0008; CD-Konzept §11.3 und A-6
- Präzisiert 2026-12-08 (Entscheidung B des Projektverantwortlichen): Titelleiste nativ.

## Kontext
- Es gibt zwei eigenständige UI-Kompositionen, Desktop und Fullscreen.
- Der Moduswechsel soll ohne Neustart und ohne Verlust von Route, Scrollposition und Fokus funktionieren.
- Fullscreen soll auf einem wählbaren Monitor laufen.
- Der CD wünschte eine eigene Titelleiste (frameless). Für den MVP ist die native Titelleiste entschieden (PV, 2026-12-08).
- Schließen beendet ICHI (E4). `back` beendet ICHI nie direkt (E8).

## Optionen
1. **Ein Fenster, zwei lazy geladene Kompositionswurzeln**; der Navigationszustand je Modus liegt in einem gemeinsamen Store.
2. Zwei Fenster. Bringt Zustandssynchronisation, doppelten Speicher und Fokuswechsel.
3. Ein Fenster, beide Wurzeln dauerhaft gemountet und versteckt. Doppelte DOM-Bäume und Listener.

## Entscheidung
Option 1.

**Zustand**
- Route-Stack, Scrollposition und Fokus-ID **je Modus** liegen in `shared/` (Store).
- Die inaktive Wurzel wird entfernt und beim Zurückwechseln aus dem Store wiederhergestellt.

**Wechsel zu Fullscreen**
1. Geometrie des Desktop-Fensters merken.
2. Fenster auf den Zielmonitor verschieben (`set_position`).
3. `set_fullscreen(true)` aufrufen. Das ergibt randloses Vollbild, nicht exklusiv [A].
- Ein laufender Druck wird beim Moduswechsel abgebrochen (ADR-0008).
- Auslöser: der Navigationseintrag, F11 oder `menu` halten im Desktop (ADR-0008, H2).

**Zurück zum Desktop:** `set_fullscreen(false)`, gemerkte Geometrie wiederherstellen.

**Monitore**
- Command `monitors_list` → `{id, name, isPrimary, width, height, scaleFactor}`.
- Persistiert werden Name plus Auflösung und Position als Wiedererkennung [A: Namen sind nicht stabil]. Fallback ist der primäre Monitor.
- DPI-Wechsel kommen über `ScaleFactorChanged`.

**Titelleiste** (umgestellt 2026-12-08, Entscheidung B des Projektverantwortlichen)
- *Entscheidung PV:* Für den MVP gilt die **native Windows-Titelleiste**. Eine eigene Titelleiste wird im MVP nicht umgesetzt. Windows-Snap-Layouts und native Fensterfunktionen haben Vorrang.
- *Technische Umsetzung (Entscheidung Architect):*
  - Fensterkonfiguration in `tauri.conf.json`: `decorations: true` (Standard), kein `data-tauri-drag-region`, keine eigenen Caption-Buttons. Damit stellt Windows Snap Layouts (Hover über Maximieren, Win+Z), Aero Snap, Win+Pfeil, Doppelklick, Systemmenü und DPI-Skalierung selbst bereit.
  - Die Capability `core:window:allow-internal-toggle-maximize` entfällt (ADR-0011).
  - **Dark Mode der nativen Leiste:** Tauri setzt das Fenster-Theme über `theme` in der Fensterkonfiguration bzw. zur Laufzeit über `Window::set_theme(Some(Theme::Dark | Theme::Light))`; unter Windows schaltet tao damit den dunklen Rahmen der Titelleiste (DWM, „immersive dark mode“) [A: Laufzeitverhalten unter Tauri 2.13 in T1 sichtprüfen]. `theme: None` folgt dem Windows-Systemthema.
  - Welches Theme die Leiste zeigt (fest dunkel, Systemthema oder App-Thema), entscheidet der CD; technisch sind alle drei Varianten mit `set_theme` abgedeckt. Eine frei gewählte Akzentfarbe der Leiste (DWM-Attribut `DWMWA_CAPTION_COLOR`, nur Windows 11) bräuchte eigenen Win32-Code außerhalb der Tauri-API und ist im MVP **nicht vorgesehen**.
  - Im Fullscreen ist die Titelleiste durch `set_fullscreen(true)` ausgeblendet; beim Zurückwechseln erscheint sie wieder.
- *Erledigt:* Die Bedingung aus S3 (akzeptable eigene Titelleiste) ist **durch die PV-Entscheidung erledigt**. Die manuellen Prüfungen **M2–M6 entfallen für den MVP**.
- *Nach dem MVP, nur mit eigener Freigabe:* eigene Titelleiste (frameless) und das Drittanbieter-Plugin `tauri-plugin-decorum` 1.1.1 (in S3 nicht geprüft). Grundlage wären dann die S3-Befunde (Fensterstile bleiben erhalten; Snap-Layouts-Flyout voraussichtlich nicht vorhanden; Doppelklick braucht die Capability oben) und eine erneute Prüfung M2–M6.
- Die Titelleiste ist nicht Teil von T1 und blockiert T1 nicht.

**Startmodus (D4, entschieden):** Standard ist **Desktop**. In den Einstellungen ist auf Fullscreen umstellbar.

**Spielstart (D2, entschieden):** Es gibt **keine** Option „beim Spielstart minimieren“. ICHI bleibt sichtbar hinter dem Spiel (ADR-0007, Vordergrund nach Spielende).

**Beenden**
- Desktop: Fenster-X oder Alt+F4.
- Fullscreen: Verlassen-Dialog.
- Beides führt zum Lifecycle „Schließen“ nach ADR-0001. Es gibt keinen Tray.

## Konsequenzen
- Keine Synchronisation zwischen Fenstern.
- Der Store für den Navigationszustand ist Pflicht für beide Wurzeln.
- Der Moduswechsel ist ein reiner Fenster- und Root-Wechsel; der Core ist davon unberührt.

## Offene Nachweise
- ~~S3 (Teil Titelleiste), M2–M6~~ → für den MVP entfallen (PV-Entscheidung B, 2026-12-08).
- T1 bzw. erste Fensteraufgabe: Sichtprüfung des dunklen Titelleisten-Rahmens per `set_theme`.
- `set_fullscreen` bei unterschiedlicher DPI pro Monitor: in S3 nicht geprüft (nur ein Monitor), bleibt offen.
