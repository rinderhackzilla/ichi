# ADR-0001: Architekturstil, Prozessmodell und Lifecycle

- Status: **Accepted** (2026-12-08). Bedingung (Single Instance in S3): **technisch erfüllt 2026-12-08**; offen ist nur die manuelle Prüfung M1 (Vordergrund beim Start aus dem Explorer), siehe „Offene Nachweise“.
- Bezug: Leitplanken Rollenprofil; Produktentscheidungen E4, E5, E6 (präzisiert), E7; ADR-0014
- Präzisiert 2026-12-08 (Prüfbefund F1, ohne Änderung der Entscheidung): Status von ADR-0014; Provider-Requests nur auf Nutzeraktion.
- Präzisiert 2026-12-08 (Spike S3, `docs/spikes/S3-toolchain.md`): Single Instance.
- Präzisiert 2026-12-08 (Entscheidung des PV zu M1): Fokusverhalten beim zweiten Start.
- Ergänzt 2026-12-10 (ADR-0015, Accepted): Konto-Connectors als zweite optionale Netzquelle. Der Basisbetrieb bleibt offline. Ein Konto-Sync darf ohne Nutzeraktion beim Start laufen (höchstens einmal je 24 h, nur bei aktivem Konto); Provider-Requests bleiben nutzergesteuert. Steam-CDN-Bilder und Steam-Shop-Metadaten nur als Teil des Steam-Konto-Syncs (PO M4); ohne verbundenes Konto entsteht dafür kein Request.

## Kontext
ICHI ist ein Windows-11-x64-Gaming-Hub auf Basis von Tauri 2, React, TypeScript und Rust.

Verbindliche Leitplanken:
- modularer Desktop-Monolith, keine Microservices
- Hintergrundaufgaben laufen nur, solange die App läuft; kein Windows-Dienst
- laufende Spiele werden niemals von ICHI beendet
- Local First, offline nutzbar

E4 legt fest: Schließen beendet ICHI vollständig. Es gibt keinen Tray und keinen Autostart. (2026-12-13, T2a-Abschluss: Die mit den Einstellungen eingeführte Option „Fenster-X minimiert in die Taskleiste“ ist zurückgenommen, weil sie E4 aushebelt; ein optionales Minimieren beim Schließen wäre eine eigene spätere Funktion mit PO-Entscheidung.)

E5 legt fest: Extern gestartete Spiele werden erfasst, solange ICHI läuft.

## Optionen
1. **Monolith mit Logik in Rust, WebView nur Präsentation**: ein Prozess ICHI (Rust-Core) plus der WebView2-Renderer.
2. Monolith mit Logik im Frontend (TS), Rust nur als dünne Systembrücke. Dagegen spricht: Systemzugriff (Dateien, Registry, Prozesse, SQLite) müsste breit an die WebView freigegeben werden, und die Logik wäre schlechter testbar.
3. Zusätzlicher Hintergrundprozess bzw. Dienst für das Session-Tracking. Nach den Leitplanken und E4 ausgeschlossen.

## Entscheidung
Option 1.

**Prozessgrenzen**
- Der Rust-Core ist die einzige Instanz mit Zugriff auf Dateisystem, Registry, Prozessliste, SQLite und Netzwerk.
- **Netz:** Der Basisbetrieb (Bibliothek, Scan, Start, Sessions, lokales Artwork) braucht kein Netz und baut keine Verbindungen auf.
  - Netzwerkzugriff entsteht ausschließlich über optionale, vom Nutzer aktivierte und deaktivierbare Provider. Derzeit ist das nur SteamGridDB nach ADR-0014 (Accepted mit Bedingungen). Standardmäßig ist er aus.
  - Im MVP laufen Provider-Requests **nur auf Nutzeraktion**; es gibt keine Automatik.
- Die WebView zeigt an und hält nur UI-Zustand: Fokus, Back-Stack, Navigation.
- Spiele sind fremde Prozesse. ICHI beobachtet sie nur.

**Lifecycle**

| Phase | Verhalten |
|---|---|
| Start | 1. Single Instance: Ein zweiter Start bringt die laufende Instanz in den Vordergrund und beendet sich (`tauri-plugin-single-instance` =2.5.5, als **erstes** Plugin registriert; Callback: `show`, bei minimiertem Fenster `SW_RESTORE`, dann `SetForegroundWindow`; bei verweigerter Aktivierung `request_user_attention`, siehe „Fokusverhalten beim zweiten Start“).<br>2. Logging initialisieren.<br>3. DB öffnen und migrieren (ADR-0005).<br>4. Recovery (siehe unten).<br>5. Fenster im eingestellten Startmodus anzeigen (ADR-0009), mit der gecachten Bibliothek.<br>6. Hintergrund-Tasks starten. |
| Hintergrund-Tasks | Scan beim Start und auf Anforderung, Session-Polling (ADR-0007), Input-Polling (ADR-0008), Artwork-Verarbeitung (ADR-0010). Provider-Requests (ADR-0014) sind im MVP **keine** Hintergrund-Tasks: Sie laufen nur als Folge einer Nutzeraktion (Key prüfen, suchen, Vorschau, auswählen), es gibt keine automatische Ergänzung oder Aktualisierung. Alle Tasks laufen als Tokio-Tasks im App-Prozess und hängen an einem gemeinsamen `CancellationToken`. Es gibt keinen Dienst, keine geplanten Aufgaben, keinen Autostart. |
| Schließen (E4) | Fenster-X, Alt+F4, der Verlassen-Dialog im Fullscreen und „ICHI beenden“ beenden die App:<br>1. Token abbrechen.<br>2. Offene Sessions mit `ended_at = jetzt` und `end_reason = ichi_closed` schließen.<br>3. DB flushen und schließen, mit höchstens 2 s Timeout.<br>4. Prozess endet.<br>**Kein** Eingriff in Spielprozesse. |
| Absturz | Offene Sessions bleiben ohne `ended_at`. Beim nächsten Start werden sie mit `ended_at = last_seen_at` und `end_reason = recovered_crash` geschlossen. WAL schützt die DB-Konsistenz. |
| Recovery beim Start | Läuft ein Spiel weiter, beginnt eine **neue** Session (`origin = detected`) ab dem Zeitpunkt der Erkennung. Die Zeit, in der ICHI nicht lief, wird nicht gezählt (E5). |

**Garantie: Spiele werden nie beendet.**
- Kein Code-Pfad ruft `TerminateProcess`, `taskkill`, `Child::kill` oder Ähnliches auf fremde oder gestartete PIDs auf.
- Es gibt kein Job-Objekt um Spiele.
- Lokale Exes werden detached und mit `CREATE_BREAKAWAY_FROM_JOB` gestartet. Steam und Epic werden per URI gestartet (ADR-0007).
- Es werden keine `Child`-Handles über den Start hinaus gehalten.
- Kein `tauri-plugin-shell` für Spielstarts.

## Konsequenzen
- **Positiv:**
  - Eine Quelle der Wahrheit.
  - Der Core ist ohne UI testbar.
  - Minimale Rechte für die WebView.
  - Ohne aktivierten Provider ist ICHI vollständig offline.
- **Negativ:** Während ICHI geschlossen ist, wird keine Spielzeit erfasst (E4/E5, akzeptiert).
- **Prüfbar:**
  - ICHI regulär schließen, per Task-Manager beenden oder aus IDE oder Terminal gestartet beenden: Das Spiel läuft in allen drei Fällen weiter.
  - Ein zweiter Start von ICHI öffnet kein zweites Fenster.
  - Ohne aktivierten Provider baut ICHI keine Netzwerkverbindung auf.
  - Ein Grep-Check prüft auf Kill-APIs und auf die verbotenen Fokus-APIs („Fokusverhalten beim zweiten Start“). Ist-Stand: vorhanden als lokales Skript `scripts/check-forbidden-apis.ps1` (seit 2026-12-08); die Einbindung in eine CI ist offen (R-05 im README).

## Single Instance nach Spike S3 (2026-12-08)
- *Durch Spike nachgewiesen (S3, Tauri 2.13.0, Plugin 2.5.5):*
  - Die zweite Instanz beendet sich (Exit 0, ca. 110 ms) und übergibt argv korrekt, auch mit Leerzeichen.
  - Die erste Instanz wird wiederhergestellt (`unminimize`), `set_focus` liefert Ok; es läuft genau eine Instanz, auch beim gleichzeitigen Doppelstart.
  - **Nicht nachgewiesen:** Vordergrund. Im automatisierten Test (Start aus einer Hintergrund-Shell) blockierte die Windows-Vordergrundsperre. Beim Start aus Explorer oder Startmenü sollte das Plugin das Recht weitergeben (laut Quelltext); das prüft M1.
  - Mutex und Fenstername leiten sich aus dem `identifier` ab (`{identifier}-sim`, sitzungslokal).
- *Entscheidung Architect:*
  - Plugin `tauri-plugin-single-instance` =2.5.5 (Pin nach ADR-0003), als erstes Plugin registriert.
  - Der Callback ignoriert argv im MVP (keine Startparameter definiert); argv wird nicht geloggt.
  - Die Kollisionsprüfung des Identifiers (`com.ichi.gaminghub`, ADR-0005, D3) umfasst auch den Mutex-Namen `com.ichi.gaminghub-sim`.
  - Umgehungen der Windows-Vordergrundsperre (z. B. `AttachThreadInput`) sind nicht vorgesehen. ~~Zeigt M1 nur ein Blinken der Taskleiste, entscheidet der Projektverantwortliche, ob das genügt.~~ → entschieden 2026-12-08, siehe unten.

## Fokusverhalten beim zweiten Start (Entscheidung PV vom 2026-12-08)
- *Entscheidung PV (Reihenfolge verbindlich):*
  1. Die bestehende ICHI-Instanz wird in den Vordergrund geholt.
  2. Verhindert Windows die Aktivierung, wird die Taskleisten-Benachrichtigung (Blinken) verwendet.
  3. Kein erzwungenes Fokus-Stealing und keine simulierten globalen Eingaben.
- *Technische Umsetzung (Entscheidung Architect):*
  - Im Callback von `tauri-plugin-single-instance` auf dem Hauptfenster: `show()`, bei minimiertem Fenster `ShowWindow(SW_RESTORE)`, dann einmal `SetForegroundWindow`. Fehler dieser Aufrufe führen nicht zum Abbruch.
  - **Präzisierung 2026-12-13 (T2a-Abschluss):** Tauris `set_focus()` wird nicht verwendet. Unter Windows ruft tao (0.38) bei verweigerter Aktivierung selbst `SendInput` mit der Alt-Taste auf; dasselbe geschieht beim Erzeugen eines Fensters direkt im Fullscreen. ICHI ruft daher `SetForegroundWindow` direkt auf (`ichi_core::sessions::window::bring_to_front`) und erzeugt das Fenster bei Startmodus Fullscreen unsichtbar im Fenstermodus, schaltet dann auf Fullscreen und zeigt es. `scripts/check-forbidden-apis.ps1` meldet `set_focus`/`setFocus`/`allow-set-focus`.
  - Danach, nach 500 ms (wie ADR-0007, „Vordergrund nach Spielende“): Ist das Fenster nicht fokussiert (`is_focused()` = `false`), folgt `request_user_attention(Some(UserAttentionType::Informational))`; Tauri bildet das unter Windows auf `FlashWindowEx` ab, das Blinken endet, sobald der Nutzer ICHI aktiviert [A: genaue Flags der Tauri-Abbildung nicht geprüft]. Ein eigener `FlashWindowEx`-Aufruf ist nur nötig, falls das Tauri-Verhalten bei M1 nicht genügt.
  - **Verboten:** `AttachThreadInput`, simulierte Tasten oder Mausereignisse (z. B. Alt-Taste per `SendInput`/`keybd_event`), `SystemParametersInfo(SPI_SETFOREGROUNDLOCKTIMEOUT)`, `LockSetForegroundWindow`-Tricks, `AllowSetForegroundWindow` für fremde Prozesse, Hooks, `SetWindowPos(HWND_TOPMOST)` als Ersatz für den Fokus. Das ergänzt die Kill-API-Prüfung um einen Grep-Check auf diese APIs (`scripts/check-forbidden-apis.ps1`, lokal; CI offen, R-05).
- *Nachweis:* **M1** führt der Projektverantwortliche manuell durch. Erwartung: Start aus Explorer oder Startmenü bei verdecktem bzw. minimiertem ICHI → ICHI kommt nach vorn und hat den Tastaturfokus; lässt Windows das nicht zu → ICHI blinkt in der Taskleiste. Beides ist ein bestandenes M1, ein zweites Fenster oder Fokus-Stealing nicht.
- Das Prüfskript `spikes/s3-toolchain/titlebar-probe.ps1` (nicht in master übernommen; Sicherheitsprüfung `docs/reviews/2026-12-08-titlebar-probe-security.md`) ist abgelehnt und bleibt ausgeschlossen; es gibt keine automatisierte Eingabesimulation für M1.

## Offene Nachweise
- ~~S3: Reife und Verhalten des Single-Instance-Plugins unter Tauri 2~~ → technisch erledigt 2026-12-08.
- **M1 (Projektverantwortlicher, manuell):** zweiter Start per Doppelklick im Explorer bei verdecktem und bei minimiertem ICHI: Die vorhandene Instanz kommt nach vorn und hat den Tastaturfokus, oder sie blinkt in der Taskleiste, wenn Windows die Aktivierung verweigert (Verhalten entschieden 2026-12-08, siehe „Fokusverhalten beim zweiten Start“). Kein Blocker für T1.
