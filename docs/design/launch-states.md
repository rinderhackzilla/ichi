# Launch und Session-Tracking: Zustände und Texte (T2, Desktop)

**Rolle:** Creative Director · **Stand:** 2026-12-09 · **Status:** abgestimmt (PO-Freigabe 2026-12-09), nicht implementiert
**Umfang:** Desktop, nur Maus und Tastatur. Controller und Fullscreen folgen in einer eigenen Aufgabe; dort gelten creative-foundation.md §7.1 und interaction-press-hold.md.
**Bezug:** ADR-0007 (Launch, Tracker, Status, Fokus), ADR-0004 (technische Einträge, O-TC2/O-TC3), ADR-0001 (kein Kill-Pfad), ADR-0013 neu (R1/R2 entfallen), ADR-0016 (Quellen, manuelle Spiele) · creative-foundation.md §4.3, §4.7.1, §6.5, §6.6, §7.1 · empty-states.md §4 · E4, E5, D2

Dieses Dokument präzisiert creative-foundation.md §7.1 für T2. Bei Widerspruch gilt dieses Dokument; §7.1 verweist hierher.

**Nachtrag 2026-12-10 (E2 neu, E7 neu, ADR-0016):**
- `notInstalled`: kein Start, kein Play-Knopf, Doppelklick/Ctrl+Enter öffnen die Details; Text und Karte siehe creative-foundation.md §7.1.
- Nur Spiele hinzugefügter, aktiver Plattformen sind startbar; `SOURCE_NOT_CONFIGURED` hat einen Katalogtext (§7.1), ist aber nur ein Wettlauf.
- Die Epic-Regel „nur im Dev-Build“ (§7, AK-LS12) ist gegenstandslos: R2 entfällt. Epic-Spiele starten wie Steam-Spiele, sobald Epic hinzugefügt ist.
- Manuelle Spiele (früher „lokal“) starten über ihre Exe; die Texte für „lokal“ gelten für sie.

**Umfang T2 (PO 2026-12-09):**
- **Quellen:** Steam und Epic. Der Epic-Startweg kommt mit Unit-Tests; AK-LS12 wird mit der Epic-Adapter-Aufgabe abgenommen (O-T2-1). **Keine lokalen Spiele** in T2 (O-T2-2); die Texte für „lokal“ bleiben für später stehen.
- **Schnellstart** per Doppelklick und Ctrl+Enter auf der Karte ist Teil von T2 (O-T2-5).
- **Umstufung:** Command und Korrektur-UI sind **nicht** T2 (O-T2-3). §6 bleibt als Vorgabe für die Aufgabe, die die Umstufung einführt; T2 liefert nur den Tracker-Zustand, auf dem die Sperre beruht.
- **Vordergrund nach Spielende** ist immer aktiv, ohne Einstellung (O-T2-4).
- **Nur-Lese-Datenbank** (empty-states.md ES-10): Spiele starten trotzdem, Sessions werden nicht geschrieben (A2). Die Karte zeigt „Startet …“ und „Läuft“ wie sonst; nach dem Ende gibt es keinen Toast „Gespielt“, weil nichts gespeichert wurde. Der Banner ES-10 erklärt das bereits.

---

## 1. Grundsätze

- **Der Status kommt vom Core** (`game_status_changed`, ADR-0007). Die UI leitet nichts selbst ab und zeigt keinen Zustand vorab, auch nicht „Startet …“ vor der Antwort von `game_launch`. Ausnahme: Der geklickte Button ist bis zur Antwort deaktiviert, gegen Doppelstarts.
- **Fehlertexte ohne Codes.** Der Code erscheint nur hinter [Details] (für Support und Logs).
- **Nichts Falsches behaupten.** „Läuft“ heißt: ICHI sieht einen Prozess des Spiels. Bei Recovery und externen Starts sagt die UI „erkannt“, nicht „gestartet“.
- **ICHI beendet nie ein Spiel** (ADR-0001). Es gibt keine Aktion „Beenden“.
- **Kein Fokus-Stealing.** ICHI holt sich nur nach Spielende nach vorn, best effort, und nie mit Umgehung der Windows-Sperre (ADR-0007).

## 2. Zustände je Karte und Spieldetails

| Zustand | Auslöser (Core) | Primärbutton Details | Sekundärzeile Details | Karte (Overlay am Coverfuß) | Hover-Play-Knopf · Doppelklick/Ctrl+Enter |
|---|---|---|---|---|---|
| **Startbereit** | `ready` | ▶ **Spielen** | Spielzeit, zuletzt gespielt (empty-states.md §4) | – | Start |
| **Startet** | `launching` | **Startet …** (deaktiviert, ProgressLine) | Steam/Epic: „Warte auf {Launcher} …“ · lokal: „Warte auf das Spiel …“ | ProgressLine | kein Knopf · nichts |
| **Läuft** (über ICHI) | `running`, Session `origin=ichi_launch` | **Zum Spiel wechseln** | „Läuft seit 14:20 · 12 min“ | Punkt `success` + „Läuft“ | kein Knopf · Zum Spiel wechseln |
| **Läuft** (extern erkannt) | `running`, `origin=detected` | **Zum Spiel wechseln** | „Läuft · erkannt um 14:20 · 12 min“ | Punkt `success` + „Läuft“ | kein Knopf · Zum Spiel wechseln |
| **Startzeit überschritten** | `error`, `LAUNCH_TIMEOUT` | ↻ **Erneut versuchen** | Text §4 + [Details] | Punkt `danger` | kein Knopf · nichts |
| **Start fehlgeschlagen** | `error`, übrige Codes | ↻ **Erneut versuchen** | Text §4 + [Details] | Punkt `danger` | kein Knopf · nichts |
| **Technischer Eintrag** | effektive Einstufung `technical` | kein Button, Hinweistext (creative-foundation.md §4.7) | – | Badge „Technisch“ | kein Knopf · öffnet Details |

- `unavailable` und `missing` bleiben wie in creative-foundation.md §7.1.
- „12 min“ zählt im Frontend aus `runningSince` hoch, einmal pro Minute; unter 1 min steht „gerade gestartet“ bzw. „gerade erkannt“.
- **Kontextmenü der Karte** (Rechtsklick, Kontextmenütaste, Shift+F10): Der erste Eintrag folgt dem Primärbutton: „Spielen“ / „Startet …“ (deaktiviert) / „Zum Spiel wechseln“ / „Erneut versuchen“.
- **Bildschirmleser:** Statuswechsel werden in einer `status`-Region angesagt: „{Titel} startet.“, „{Titel} läuft.“, „{Titel} wurde beendet. Gespielt: 43 min.“, „{Titel} konnte nicht gestartet werden.“ Der Fokus bleibt dabei, wo er ist.

### 2.1 Übergänge

```
ready ─Spielen→ launching ─(Prozess ≤ 90 s)→ running ─(Prozessende)→ ready + Toast „Gespielt: 43 min“
launching ─(90 s)→ error(LAUNCH_TIMEOUT) ─(Prozess erscheint doch)→ running   (ohne Nutzeraktion)
error ─Erneut versuchen→ launching
ready ─(externer Start erkannt)→ running (detected)
ICHI-Start, Spiel läuft schon → running (detected)
```

### 2.2 Startzeit überschritten (LAUNCH_TIMEOUT)

- Nach 90 s wechselt die Karte auf „Startzeit überschritten“. Erscheint der Prozess später, springt sie **ohne Nutzeraktion** auf „Läuft“ (über ICHI); der Fehlertext verschwindet, es gibt keinen weiteren Toast.
- [Erneut versuchen] ist sofort aktiv (O-LS1) und startet erneut über den Launcher. Der Fehlertext enthält bereits den Hinweis „{Launcher} arbeitet eventuell noch“ (Katalog creative-foundation.md §7.1).

### 2.3 Extern gestartet und nach Recovery

- Externe Starts (E5) sehen aus wie über ICHI gestartete; nur die Sekundärzeile sagt „erkannt um“.
- **Nach dem Neustart von ICHI** (nach Schließen oder Absturz) beginnt für ein noch laufendes Spiel eine neue Session ab Erkennung (ADR-0007). Die UI zeigt „Läuft · erkannt um {Zeit}“. Die Zeit, in der ICHI nicht lief, wird nicht gezählt.
- Die geschlossene alte Session (`ichi_closed` bzw. `recovered_crash`) erzeugt **keinen** Toast und keinen Hinweis. Die Spielzeit ist einfach die Summe der Sessions. **[entschieden, O-LS2]**
- Beim Spielende einer erkannten Session gibt es denselben Toast „Gespielt: {Dauer}“. Die Dauer ist die Dauer dieser Session, nicht die ganze Spielzeit.

## 3. „Zum Spiel wechseln“

- Nur bei `running`, nur auf Nutzeraktion (Klick, Enter, Leertaste, Doppelklick, Ctrl+Enter, Kontextmenü). Aufruf `game_focus_window(gameId)`.
- Der Button ist bis zur Antwort deaktiviert (gegen Mehrfachklicks), danach wieder aktiv.
- **Erfolg:** Das Spielfenster liegt vorn. ICHI zeigt nichts weiter.
- **Fehlschlag** (`FOCUS_WINDOW_FAILED`): Text inline unter dem Button, `text.secondary` mit Icon `info` (kein `danger`: Das Spiel läuft, nur der Wechsel ging nicht):

  > „Das Spielfenster konnte nicht nach vorn geholt werden. Wechsle über die Taskleiste oder mit Alt+Tab zum Spiel.“

  - Bei Aufruf aus dem Kontextmenü einer Karte erscheint derselbe Text als Toast (info, ohne Aktion).
  - **Kein automatischer zweiter Versuch.** Der Button bleibt aktiv; ein neuer Klick ist ein neuer, manueller Versuch. Der Text verschwindet beim nächsten Versuch oder bei Statuswechsel.
  - Der Text nennt keine Gründe (exklusives Vollbild, Fenster eines anderen Prozesses, Anti-Cheat), weil ICHI den Grund nicht sicher kennt.

## 4. Fehlertexte beim Start

Die Texte stehen im Katalog creative-foundation.md §7.1 und bleiben unverändert; keiner enthält einen Code. Ergänzt wird nur:

| Code (nur intern) | Text |
|---|---|
| `GAME_BUSY` (Start oder Umstufung abgelehnt, ADR-0003) | Toast (info): „Nicht möglich, solange das Spiel startet oder läuft.“ Der Status ändert sich nicht. Bei `game_launch` ist das nur ein Wettlauf, weil der Button bei `launching`/`running` deaktiviert ist |
| `LAUNCH_NOT_SUPPORTED` | kein Text. Die UI bietet für technische Einträge keinen Start an; kommt der Code trotzdem, wird er nur protokolliert |
| unbekannter Code | „Das Spiel konnte nicht gestartet werden.“ (wie `SPAWN_FAILED`) |

- [Details] öffnet ein kleines Popover: „Fehlercode: {code}“ und [Logs öffnen] (ADR-0011/0012). Nur dort steht der Code.
- `{Launcher}` ist „Steam“ bzw. „Epic Games“.

## 5. Vordergrund nach Spielende

- Beim Ende einer Session versucht der Core, ICHI nach vorn zu holen (`set_focus`, ADR-0007). Gelingt das nicht innerhalb von 500 ms, blinkt der Taskleisteneintrag (`request_user_attention`). Mehr passiert nicht; ICHI erzwingt den Vordergrund nie.
- **Die UI dazu:**
  - Der Fokus liegt auf dem Primärbutton des Spiels, wenn dessen Details offen sind, sonst auf der Karte (creative-foundation.md §6.5). Der Fokus springt **nicht**, wenn der Nutzer in ICHI inzwischen woanders ist (z. B. in den Einstellungen).
  - Der Toast „Gespielt: {Dauer}“ wird erst angezeigt, wenn das ICHI-Fenster den Fokus hat. Kommt ICHI nicht nach vorn, wartet der Toast, bis der Nutzer ICHI aktiviert. So geht er nicht ungesehen verloren. **[entschieden, O-LS4]**
  - Enden mehrere Sessions, während ICHI im Hintergrund ist, erscheint ein Toast je Spiel, höchstens drei; danach „und {n} weitere“.
- **Keine Einstellung** (O-T2-4): ICHI versucht nach Spielende immer, nach vorn zu kommen, sonst blinkt die Taskleiste.

## 6. Umstufung während Start oder Session (PO-Entscheidung 2026-12-09)

**Nicht T2** (O-T2-3). Gilt für die Aufgabe, die die Umstufung einführt. Beschriftungen nach creative-foundation.md §4.7.1 (PO B1).


- Solange ein Eintrag **startet** (`launching`) oder **läuft** (`running`, egal ob über ICHI oder erkannt), sind „Als Spiel behandeln“, „Als technische Komponente markieren“ und „Zurück zur automatischen Einstufung …“ im `⋯`-Menü und im Kontextmenü **deaktiviert**.
- Tooltip und Beschreibung des deaktivierten Eintrags: **„Nicht möglich, solange das Spiel startet oder läuft.“**
- Nach dem Ende (Status wieder `ready`, `error` o. a.) sind die Einträge sofort wieder aktiv, ohne Hinweis.
- Bei `error` (z. B. nach `LAUNCH_TIMEOUT`) ist die Umstufung **nicht** gesperrt. **[entschieden, O-LS3]**
- Wechselt der Status, während das Menü offen ist, aktualisiert sich der Eintrag sofort. Lehnt der Core trotzdem mit `GAME_BUSY` ab (Wettlauf), erscheint der Toast „Nicht möglich, solange das Spiel startet oder läuft.“ und nichts ändert sich.
- Damit ist O-TC5 (Sperre) entschieden; creative-foundation.md §4.7.1 ist angepasst.

## 7. Technische Einträge und Epic

- **Technische Einträge** (O-TC2): nicht startbar. Kein Spielen-Button, kein Play-Knopf, kein „Spielen“ im Kontextmenü; Doppelklick und Ctrl+Enter öffnen die Details. Sie haben nie `launching` oder `running` und keine Spielzeit (creative-foundation.md §4.7).
- **Epic:** ~~Start nur im Dev-Build~~ (seit 2026-12-10 gegenstandslos, siehe Nachtrag oben). Der Epic-Start sieht aus wie der von Steam („Warte auf Epic Games …“). Es gibt **keinen** sichtbaren Dev-Hinweis an der Karte. Bestätigungsdialoge des Epic-Launchers ändern den Status nicht; die Karte bleibt „Startet …“ bis Prozess oder Timeout.

## 8. Texte (Übersicht)

| Ort | Deutsch |
|---|---|
| Button | „Spielen“ · „Startet …“ · „Zum Spiel wechseln“ · „Erneut versuchen“ |
| Sekundärzeile | „Warte auf {Launcher} …“ · „Warte auf das Spiel …“ · „Läuft seit {Zeit} · {Dauer}“ · „Läuft · erkannt um {Zeit} · {Dauer}“ · „gerade gestartet“ · „gerade erkannt“ |
| Karte | „Läuft“ |
| Toast | „Gespielt: {Dauer}“ · „{Titel}: Gespielt: {Dauer}“ (wenn mehrere) · „und {n} weitere“ |
| Fokus | siehe §3 (Text aus creative-foundation.md §7.1) |
| Sperre | „Nicht möglich, solange das Spiel startet oder läuft.“ |

Dauerformat: < 1 h „43 min“, sonst „1 h 12 min“.

## 9. Akzeptanzkriterien (T2, manuell, Maus/Tastatur)

| # | Kriterium |
|---|---|
| **AK-LS1** | Klick auf „Spielen“: Der Button ist sofort deaktiviert; nach `launching` steht „Startet …“ mit „Warte auf {Launcher} …“ und ProgressLine an der Karte. Ein zweiter Klick startet nichts |
| **AK-LS2** | Prozess erscheint: Details zeigen „Zum Spiel wechseln“ und „Läuft seit {Zeit}“; die Karte zeigt „Läuft“. Die Minutenangabe zählt hoch |
| **AK-LS3** | Kein Prozess nach 90 s: „Erneut versuchen“ und der Timeout-Text, kein Code im Text; [Details] zeigt den Code. Erscheint der Prozess danach, springt die Ansicht ohne Nutzeraktion auf „Läuft“ |
| **AK-LS4** | Jeder Startfehler zeigt den Katalogtext (creative-foundation.md §7.1) ohne Code; „Erneut versuchen“ führt wieder zu „Startet …“ |
| **AK-LS5** | Extern gestartetes Spiel bei laufendem ICHI: „Läuft · erkannt um {Zeit}“; nach dem Ende Toast mit der Sessiondauer |
| **AK-LS6** | Spiel läuft, ICHI wird geschlossen bzw. abgestürzt und neu gestartet: „Läuft · erkannt um {Startzeit von ICHI}“; kein Hinweis auf die alte Session |
| **AK-LS7** | „Zum Spiel wechseln“ bei unterstütztem Fenster (auch minimiert) holt das Spiel nach vorn, ohne Text in ICHI |
| **AK-LS8** | Bei `FOCUS_WINDOW_FAILED` steht der Fokustext unter dem Button, ohne Code; es folgt kein automatischer zweiter Versuch, ein neuer Klick ist möglich |
| **AK-LS9** | Spielende: ICHI kommt nach vorn oder blinkt in der Taskleiste; der Toast „Gespielt: …“ erscheint, sobald ICHI den Fokus hat; der Fokus liegt auf Primärbutton bzw. Karte des Spiels, außer der Nutzer war in ICHI woanders |
| **AK-LS10** | (nicht T2, mit der Umstufungs-Aufgabe) Während „Startet …“ und „Läuft“ sind alle Einstufungs-Einträge deaktiviert und tragen den Sperrtext; nach dem Ende sind sie ohne Neuladen wieder aktiv |
| **AK-LS11** | Technischer Eintrag: kein Start über Button, Karte, Doppelklick, Ctrl+Enter oder Kontextmenü |
| **AK-LS12** | Epic (hinzugefügt): Start zeigt „Warte auf Epic Games …“; ein Bestätigungsdialog des Launchers lässt „Startet …“ stehen |
| **AK-LS14** | `notInstalled`: kein Start über Button, Karte, Doppelklick, Ctrl+Enter oder Kontextmenü; die Details zeigen „Nicht installiert. Installiere es über {Plattform}.“ |
| **AK-LS13** | Alle Aktionen per Tastatur: Enter/Leertaste auf dem Button, Ctrl+Enter auf der Karte, Kontextmenü mit Shift+F10; Statuswechsel werden angesagt, ohne den Fokus zu verschieben |

## 10. Anforderungen an Architect und Core

| # | Anforderung |
|---|---|
| RQ-LS1 | `game_status_changed` liefert bei `running` die Herkunft der Session (`origin`), damit die UI „erkannt um“ zeigen kann. Falls nicht im Event: Feld im `GameDto` |
| RQ-LS2 | `session_ended{gameId, durationMinutes}` auch für `origin=detected`; **kein** Event für `ichi_closed`/`recovered_crash` beim Neustart (oder ein Kennzeichen, damit die UI keinen Toast zeigt) |
| RQ-LS3 | **entfällt** (O-T2-4: keine Einstellung, Verhalten immer aktiv) |
| RQ-LS4 | **übernommen:** `game_set_classification` lehnt bei `launching` oder offener Session mit `GAME_BUSY` ab (ADR-0003/0004, O-TC5a). Text siehe §6 |
| RQ-LS5 | **übernommen:** Timeout in T2 fest 90 s; `LAUNCH_TIMEOUT` trägt `errorParams.timeoutSeconds`. Der Katalogtext nennt keine Zahl; nennt die UI die Dauer (z. B. in [Details]), nimmt sie den Wert aus `timeoutSeconds` |
| RQ-LS6 | **übernommen:** Doppelstart wird mit `GAME_BUSY` abgelehnt (ein Code, ein Katalogtext, §4) |

## 11. Entscheidungen des PO (2026-12-09)

| # | Frage | Entscheidung |
|---|---|---|
| O-LS1 | „Erneut versuchen“ nach `LAUNCH_TIMEOUT` sofort aktiv? | ja |
| O-LS2 | Hinweis nach Absturz von ICHI? | nein |
| O-LS3 | Umstufung auch bei `error` sperren? | nein |
| O-LS4 | Toast „Gespielt“ wartet, bis ICHI den Fokus hat? | ja |
| O-LS5 | Blinken bei ausgeschalteter Einstellung? | entfällt (keine Einstellung, O-T2-4) |
| O-LS6 | Hinweis auf mehrere laufende Spiele? | nein |
| O-T2-1 … O-T2-5, A1, A2, B1 | Umfang T2, Doppelstart mit `GAME_BUSY`, Nur-Lese-DB, Beschriftungen | siehe „Umfang T2“ oben, §4 und creative-foundation.md §4.7.1 |

Offene UX-Fragen zu T2: keine.
