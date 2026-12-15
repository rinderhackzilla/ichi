# ICHI – Design-Grundkonzept (Creative Foundation)

**Rolle:** Creative Director · **Stand:** 2026-12-08 · **Status:** gültige Designgrundlage. Gestaltung freigegeben, sofern nicht als **[Vorschlag]** oder **[A]** (Annahme) markiert; nichts davon ist implementiert.
**Herkunft:** überarbeitetes Kickoff-Konzept (Archiv: `docs/reports/kickoff-archiv/creative-report.md`)

**Verbindliche Grundlagen:**
- Produktentscheidungen E1–E8 (E6 präzisiert) und D1–D4 vom 2026-12-08
- Akzeptierte ADRs 0001–0013 im Worktree des Architekten
- ADR-0014 SteamGridDB (Accepted mit Bedingungen, MVP-Umfang freigegeben)
- ADR-0015 (hybride Plattformintegration) und ADR-0016 (Quellenverwaltung und manuelle Spiele), beide Accepted 2026-12-10; E2 neu und E7 neu (PO 2026-12-10)
- Entscheidungen des Projektverantwortlichen vom 2026-12-08: native Titelleiste, technische Komponenten standardmäßig ausgeblendet, O-TC1–O-TC4 (§4.7)

**Teil dieses Konzepts sind außerdem** (nicht doppelt hier ausgeführt):

| Dokument | Inhalt |
|---|---|
| [interaction-press-hold.md](interaction-press-hold.md) | Kurzer Druck gegen Halten, Haltegesten (verbindlich, mit ADR-0008 abgeglichen) |
| [empty-states.md](empty-states.md) | Leerzustände für Bibliothek, Quellen, Spielzeit und Weiterspielen |
| [artwork-change.md](artwork-change.md) | Dialog „Artwork ändern“ (eigene Dateien, D1) und SteamGridDB (Einstellungen, Auswahl, Fullscreen-Anzeige) |
| [titlebar.md](titlebar.md) | native Windows-Titelleiste (MVP, entschieden); eigene Titelleiste nur als Option nach dem MVP |
| [launch-states.md](launch-states.md) | Zustände und Texte für Start und Session-Tracking (T2) |
| [account-connection.md](account-connection.md) | Kontoanbindung je Plattform: verbinden, Sync, Fehler, trennen (ADR-0015) |
| [sources-and-manual-games.md](sources-and-manual-games.md) | Quellenverwaltung (Plattformen entdecken, hinzufügen, ein-/ausschalten, entfernen) und manuelle Spiele mit SteamGridDB-Identifikation (ADR-0016) |

**Entscheidungen im Überblick:**

| # | Inhalt | Wirkung auf das Design |
|---|---|---|
| E1 | kein Zusammenführen über Plattformen | Duplikate sichtbar, Unterscheidung über das Quellen-Badge |
| E2 neu (P1, 2026-12-10) | installierte **und** gekaufte, nicht installierte Spiele | Status „Nicht installiert“ (§7.1), Filter „Installiert“ (§4.2), kein Start, kein Installieren-Button |
| E3 | Steam, Epic Games, GOG, Ubisoft Connect, Battle.net, EA app, dazu manuelle Spiele | Filter, Texte, Badges. Keine Plattform ist Pflicht; nur hinzugefügte Plattformen erscheinen (ADR-0016, sources-and-manual-games.md) |
| E4 | Schließen beendet ICHI; kein Tray, kein Autostart | keine Einstellung „Mit Windows starten“ |
| E5 | externe Starts werden erfasst, Daten bleiben lokal | Status „Läuft“ auch bei externem Start; Datenschutztext |
| E6 | externe Artwork-Anbieter nur als optionaler Provider | SteamGridDB opt-in, nur manuell, nur Desktop |
| E7 neu (2026-12-10) | keine DRM-Umgehung; eigene Zugangsdaten des Nutzers erlaubt; nur lesen; Plattformspiele starten nur über ihren Launcher | keine Plattformfunktionen außer Start (kein Installieren, kein „Im Launcher öffnen“); Konto optional je Plattform (ADR-0015) |
| E8 | Zurück-Regeln und Haltegesten produktweit | §6.4, interaction-press-hold.md |
| D1 | eigene Artwork-Dateien (Soll), Overrides mit Vorrang | artwork-change.md |
| D2 | kein „beim Spielstart minimieren“ | ICHI bleibt sichtbar hinter dem Spiel |
| D3 | Identifier `com.ichi.gaminghub` | keine Designwirkung |
| D4 | Startmodus Desktop, umstellbar | Einstellung „Startmodus“ |

Alle Farbkontraste sind nach WCAG 2.x berechnet und nicht geschätzt.

---

## 0. Kurzfassung

- **Leitidee „Der Horizont“:** 一 ist ein einzelner waagerechter Strich. ICHI nutzt ihn nur funktional: als Signet, als Auswahlmarke, als Fortschritt (auch als Halte-Fortschritt) und im Fullscreen als Horizontlinie, auf der die Spiele stehen.
- **Rahmen statt Bühne:** Die UI ist ruhig, warm-dunkel und fast farblos; die Farbe kommt aus dem Artwork. Einzige Markenfarbe ist **Shu-Zinnober** `#F0603A`, für Primäraktion und Auswahl.
- **Fallback-Cover ist Regelfall und nicht Ausnahme:**
  - Plattformen ohne lokale Bildquelle und manuelle Spiele ohne SteamGridDB-Zuordnung haben ohne eigene Wahl kein Artwork.
  - Das generierte Cover wird deshalb wie echtes Artwork gestaltet und geprüft (§5.8).
- **Zwei Kompositionen mit einer Sprache:** Desktop ist dicht und verwaltend und Startmodus (D4). Fullscreen ist eine Szene auf der Horizontlinie, controller-first und für 10 Fuß Abstand gebaut.
- **Eine Schriftfamilie:** Inter (OFL 1.1, lokal gebündelt). CJK-Titel laufen über die Windows-11-Systemschriften.
- **Controller:**
  - semantische Aktionen (ADR-0008) und genau ein Fokus
  - kurzer Druck = Primäraktion, Halten = Schnellstart (nur GameCard im Fullscreen) bzw. Fullscreen öffnen (`menu` im Desktop)
  - `back` beendet ICHI nie direkt (E8)

---

## 1. Designziel

| | Desktop | Fullscreen |
|---|---|---|
| **Nutzerproblem** | „Meine Spiele liegen in Steam, Epic und Ordnern verstreut. Ich will sie an *einem* Ort finden, ordnen und starten.“ | „Ich sitze auf dem Sofa oder halte ein Handheld. Ich will mit dem Controller in Sekunden etwas starten.“ |
| **Primärgerät** | Maus und Tastatur | Gamepad (Tastatur als Ersatz, Maus geduldet) |
| **Primäraufgabe** | suchen, filtern, Details prüfen, Quellen und Artwork verwalten | weiterspielen, stöbern, starten |
| **Informationsdichte** | hoch, aber gegliedert | niedrig, mit einem Fokusobjekt pro Moment |
| **Abstand** | 50–70 cm | 2,5–3 m (TV) oder 30–40 cm (Handheld) |

**Erfolgskriterien:**
- Fullscreen-Home → Start des zuletzt gespielten Spiels: ≤ 2 `confirm` (Cover → „Spielen“) oder **1 Halten** (Schnellstart).
- Desktop: Jedes Spiel einer Bibliothek mit 2.000 Titeln ist mit ≤ 4 Tastenanschlägen nach `Ctrl+K` gefunden.

---

## 2. Markenidentität und Art Direction

### 2.1 Markencharakter

| ICHI ist … | … und darum nicht |
|---|---|
| **ruhig**: der Rahmen um die Spiele | laut, neon, RGB, „Gamer-Ästhetik“ |
| **präzise**: klare Raster, exakte Kanten, tabellarische Zahlen | verspielt, unklar |
| **cineastisch**: großes Artwork, Licht aus dem Bild, langsame Überblendungen | ein Admin-Dashboard |
| **ehrlich**: zeigt nur, was existiert und stimmt | ein Shop, ein Feed, eine Werbefläche |
| **eins**: ein Ort, eine Aktion, ein Fokus | ein weiterer Launcher mit eigenem Feed und Freunden |

**Tonalität:** kurz, im Aktiv, ohne Ausrufezeichen und ohne Emoji. Beispiele: „Spielen“, „Startet …“, „Läuft seit 12 min“, „Steam hinzugefügt · 214 Spiele“ Unbekanntes wird als unbekannt bezeichnet („Noch keine Spielzeit erfasst“), nie als Null.

### 2.2 Das Zeichen 一

| # | Rolle | Ort | Form |
|---|---|---|---|
| 1 | **Signet** | App-Icon (auch in der nativen Titelleiste), Logo-Zeile der Navigationsleiste, Erststart | Balken 8:1, links rechtwinklig, rechtes Ende um 15 % verjüngt; immer Vektor |
| 2 | **Auswahlmarke** | aktiver Navigationseintrag, Tab, Filterchip, Typ im Artwork-Dialog | Strich, 2 px (Desktop) bzw. 4 px (Fullscreen), in `accent` |
| 3 | **Fortschritt** | Laden, „Startet …“, Einlesen, **Halte-Fortschritt** | Linie von links nach rechts; indeterminiert läuft ein Segment durch |
| 4 | **Horizont** | Fullscreen-Home | 1 px Linie bei 62 % der Bildhöhe; die oberste sichtbare Shelf steht darauf |

**Regeln:**
- Höchstens eine Auswahlmarke je Navigationsebene.
- 一 nie als Muster, Wasserzeichen, Textur oder Pinselkalligrafie. Kein japanisches Ornament: keine Kirschblüten, keine Torii, keine Hanko-Siegel.
- Den Glyph 一 als Schriftzeichen gibt es nur im „Über“-Dialog („ICHI · 一 · eins“).

**Wortmarke:** „ICHI“ in Inter Display Semibold, Tracking +0,06 em, mit dem Signet links davon.
**App-Icon:** Signet in `accent` auf `bg.canvas`, Windows-11-Eckradius; unter 24 px auf 6:1 verbreitert.

### 2.3 Bildsprache

- **Artwork ist der Inhalt.** Die UI-Fläche bleibt neutral.
- **Licht von hinten:** Artwork wird nie getönt, sondern nur mit einem Scrim von `bg.canvas` (0 → 92 %) lesbar gemacht. Kontraste werden gegen das Scrim-Ende gemessen.
- **Blur** gibt es nur auf genau einer statischen Hintergrundebene im Fullscreen (CSS `filter: blur()` auf `w300`, ADR-0010) und nie auf scrollenden oder animierten Ebenen (§5.6).
- **Ikonografie:** Lucide (ISC-Lizenz, gebündelt), 1,5 px Strich bei 20 px bzw. 2 px bei 32 px im Fullscreen.
- **Quellen-Badges:** „Steam“, „Epic Games“, „GOG“, „Ubisoft Connect“, „Battle.net“, „EA app“, „Manuell“ als **Textlabel**. Keine Herstellerlogos (PO 2026-12-10, O-SM3). „Manuell“ (früher „Lokal“) trägt das Lucide-Icon `hard-drive`.
- Keine Stock-Illustrationen und keine Maskottchen. Leerzustände arbeiten mit Typografie und Signet (empty-states.md).

### 2.4 Was ICHI ausdrücklich nicht ist

1. **Kein Steam-Klon:**
   - kein Store, kein Feed, keine Freunde
   - keine Blau-Grün-Palette
   - keine Kapsel-Wand als Startseite
   - keine fünf gleichwertigen Zeilen
2. **Kein Admin-Dashboard:**
   - keine KPI-Kacheln und keine Tabelle als Standardansicht
   - keine Sidebar mit zwölf gleichrangigen Einträgen
3. **Keine Gamer-RGB-Ästhetik:** keine Neon-Glows, keine Deko-Verläufe.
4. **Kein Glas-Interface:** kein `backdrop-filter`, kein Mica.
5. **Kein Ersatz-Launcher:** ICHI zeigt auch nicht installierte Spiele, startet Plattformspiele aber nur über ihren Launcher und verwaltet keine Installation, Updates oder Plattformfunktionen (E2 neu, E7 neu).

---

## 3. Informationsarchitektur und User Flows

### 3.1 Begriffe

**[A-2]** Bis eine TERMINOLOGY existiert, gelten diese Arbeitsbegriffe:

| Begriff | Bedeutung | Modell (ADR-0004) |
|---|---|---|
| **Spiel** | ein Eintrag in der Bibliothek. Dasselbe Spiel aus Steam und Epic sind zwei Einträge (E1) | `game` mit genau einem `platform_listing` |
| **Quelle** | eine hinzugefügte **Plattform** (Steam, Epic Games, GOG, Ubisoft Connect, Battle.net, EA app) oder **Manuell** (vom Nutzer hinzugefügte Exe) | `platform`, `platform_source` (ADR-0016) |
| **Bibliothek** | alle installierten und nicht installierten, nicht ausgeblendeten Spiele aller aktiven Quellen (E2 neu); technische Komponenten nur, wenn eingeblendet (§4.7) | Listing einer aktiven Quelle, Installation nicht `removed` oder Konto-Eintrag `owned` (ADR-0004/0016), `hidden = false`, nicht technisch |
| **Technische Komponente** | ein Eintrag, den eine Quelle als Spiel führt, der aber keins ist (z. B. Steamworks Common Redistributables) | Klassifizierung nach ADR-0004/0006; manuelle Korrektur hat Vorrang (§4.7.1) |
| **Game Center** | Detail- und Startansicht eines Spiels (Desktop: „Spieldetails“) | – |
| **Modus** | Desktop oder Fullscreen | ADR-0009 |
| **Deine Auswahl** | manuell gewähltes Artwork (Datei oder SteamGridDB), genau eine je Typ | `is_override` |

### 3.2 Desktop-IA

```
ICHI (Desktop)                       Startmodus Standard (D4)
├── Bibliothek ................ Startbereich [Vorschlag O-5: kein separates Home-Dashboard]
│   ├── Weiterspielen-Leiste .. nur wenn Daten (empty-states.md ES-9)
│   ├── Raster / Liste
│   ├── Suche (Ctrl+K, „/“)  ── Titel (display_title / sort_title)
│   ├── Filter: Quelle (nur bei ≥ 2 Quellen mit Spielen) · Favoriten · Installiert
│   ├── Spiel hinzufügen … (Ctrl+N, sources-and-manual-games.md §4)
│   ├── Sortierung: Name · Zuletzt gespielt · Hinzugefügt · Spielzeit
│   └── Spieldetails (Game Center Desktop)
│       └── Artwork ändern … (artwork-change.md)
├── Favoriten ................. gespeicherter Filter
├── Quellen ................... Abkürzung zu Einstellungen › Quellen (Badge ⚠ bei Fehler)
├── Einstellungen
│   └── Allgemein · Quellen · Darstellung · Artwork · Controller & Fullscreen · Über
└── [Fullscreen] .............. fester Eintrag unten · F11 · `menu` halten (Gamepad)
```

### 3.3 Fullscreen-IA

```
ICHI (Fullscreen)
├── Home (Horizont) ──────── Tab 1
│   ├── Shelf „Weiterspielen“ (zuletzt gespielt, max. 12; nur wenn Daten)
│   ├── Shelf „Favoriten“ (nur wenn ≥ 1)
│   └── Shelf „Alle Spiele“ (zuletzt hinzugefügt zuerst)
├── Bibliothek (Raster) ──── Tab 2
│   └── Filter-Sheet (`filter`): Quelle · Favoriten · Sortierung
├── Game Center  ←── `confirm` (Tipp) auf einem Cover · Schnellstart per Halten (PH)
│   ├── Kontextmenü (`context`)
│   └── Detail-Sheet (`view`): Fakten, Artwork-Quellen
├── Quick-Menü (`menu`): Zum Desktop · Einstellungen · ICHI beenden
└── Verlassen-Dialog (`back` an der Wurzel, §6.4)
```

- **Zwei Tabs** (Home, Bibliothek). Es gibt keine Textsuche (ADR-0008) und keine Verwaltung (Artwork, Quellen).
- **Einstellungen im Fullscreen** (Quick-Menü, Minimalumfang, controllerbedienbar):
  - Haltegesten an/aus
  - Haltedauer
  - Bestätigen/Zurück tauschen
  - Vibration
  - Tastenverzögerung
  - Animationen
  - Alles andere: „Am Desktop ändern“.

### 3.4 Kern-Flows

**F1 – Erststart:** Desktop → Willkommensfläche mit Vorschlägen erkannter Plattformen → [Hinzufügen] je Plattform liest sie ein → Bibliothek (empty-states.md ES-1/ES-2, ADR-0016). Ohne Vorschlag: „Plattform hinzufügen …“ und „Spiel hinzufügen …“, keine Fehlermeldung.

**F2 – Spiel starten (Fullscreen):**

```
Home ─confirm-Tipp(Cover)→ Game Center [Fokus: „Spielen“] ─confirm→ „Startet …“
     ─confirm-Halten(Cover, 600 ms)→ Schnellstart: Cover zeigt „Startet …“, Fokus bleibt
→ Spiel im Vordergrund; ICHI pausiert Eingaben (ADR-0008) und bleibt sichtbar dahinter (D2)
→ Spielende → ICHI best effort im Vordergrund (ADR-0007), Fokus wiederhergestellt, Toast „Gespielt: 43 min“
```

**F3 – Suchen (Desktop):**

```
Ctrl+K / „/“ → tippen (live) → ↓ in die Ergebnisse
→ Enter: Spieldetails / Ctrl+Enter: Start
→ Esc: 1× leeren, 2× Feld verlassen
```

**F4 – Moduswechsel (ADR-0009):**

```
Desktop [Fullscreen | F11 | `menu` halten (Gamepad)] → Fullscreen-Home, Fokus-Einstieg (empty-states.md §6)
Fullscreen Quick-Menü › „Zum Desktop“ → Desktop an letzter Route, Scrollposition und Fokus
```

**F5 – Spiel manuell hinzufügen, bearbeiten, entfernen** (Desktop): sources-and-manual-games.md §4. Kurz:

```
Bibliothek [+] / Ctrl+N / Einstellungen › Quellen › Manuell / ES-1, ES-3
→ Dateidialog (Core, nur .exe, Q3) → Dialog „Spiel hinzufügen“
→ SteamGridDB-Treffer wählen bzw. bestätigen (Q1) oder „Ohne Zuordnung“
→ [Als „{Name}“ hinzufügen] → Karte erscheint, Fokus darauf; Artwork lädt automatisch (Q2)
```

**Entfernen** (`⋯` → „Aus ICHI entfernen …“): Dateien bleiben unberührt; erneutes Hinzufügen derselben Datei bringt die in ICHI erfasste Spielzeit und das Artwork zurück (Q5).

**F7 – Quellen verwalten** (Desktop): Einstellungen › Quellen, sources-and-manual-games.md §3.

**F6 – Artwork ändern:** siehe artwork-change.md.

---

## 4. Layout und Komponenten

### 4.1 Desktop-Raster und Fenstergrößen

| Breakpoint | Fensterbreite | Navigationsleiste | Raster (Cover min.) | Spieldetails |
|---|---|---|---|---|
| `compact` | 960–1199 px | nur Icons, 64 px | 152 px | einspaltig |
| `regular` | 1200–1679 px | 232 px mit Labels | 168 px | Banner + Fakten in 2 Spalten |
| `wide` | ≥ 1680 px | 232 px | 184 px, Inhalt max. 1600 px zentriert | wie `regular` |

- Mindestfenstergröße **960 × 600 px** **[A-5]**.
- Inhaltsrand 32 px (24 px bei `compact`), Rasterabstand 24 px horizontal und 32 px vertikal.
- Covergröße S/M/L (Soll) über `--cover-min`.
- **Titelleiste: native Windows-Titelleiste** (entschieden vom Projektverantwortlichen am 2026-12-08, titlebar.md Variante B). Sie zeigt **fest das dunkle Windows-Theme** (Fenster-Theme `Dark`, unabhängig vom Windows-App-Modus), ohne eigene Captionfarbe (ADR-0009), mit Snap Layouts und allen Fensterfunktionen vom System. Die Marke steht in der **Logo-Zeile** oben in der Navigationsleiste. Eine eigene Titelleiste ist erst nach dem MVP eine Option (titlebar.md §4.1).

**Desktop-Shell:**

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ [ico] ICHI                                                      ─   ☐   ✕    │  native Titelleiste, 32 px, Theme dunkel
├────────────┬─────────────────────────────────────────────────────────────────┤
│ ▬ ICHI     │ Bibliothek                         [🔍 Suchen …   Ctrl K]        │  Logo-Zeile 56 px
│            │ ─────────────────────────────────────────────────────────────── │
│ ▬ Bibliothek│ [Alle ▬] [Steam] [Epic Games] [Manuell] [★] [Installiert] Name ▾ [+]│
│   Favoriten│                                               ▦ ≡    S M L      │
│   Quellen ⚠│                                                                  │
│            │ Weiterspielen                                                    │
│            │ ┌───┐ ┌───┐ ┌───┐                (nur mit Daten, Karten Größe S)│
│            │ └───┘ └───┘ └───┘                                                │
│            │ vor 2 Tagen …                                                    │
│            │ Alle Spiele · 412                                                │
│            │ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐                        │
│            │ │2:3│ │   │ │   │ │   │ │   │ │   │ │   │                        │
│            │ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘                        │
│            │ Titel   Titel …                                                  │
│            │ Steam   Manuell                                                  │
│────────────│                                                                  │
│ ⚙ Einstell.│                                                                  │
│ ⛶ Fullscreen│                                                                 │
└────────────┴─────────────────────────────────────────────────────────────────┘
```

Die Quellenchips erscheinen nur für Quellen mit ≥ 1 Spiel und nur, wenn es mindestens zwei solche Quellen gibt. Nicht hinzugefügte Plattformen erscheinen nirgends. [+] öffnet „Spiel hinzufügen …“.

### 4.2 Bibliothek (Desktop)

**Cover-Karte:**

```
┌──────────┐
│          │  Cover 2:3, radius.md; Fallback-Cover nach §5.8
│  COVER   │  Statuspunkt unten rechts nur bei running / error / missing / unavailable
└──────────┘
Titel max. 2 Zeilen …
Quelle · Status (nur wenn ≠ bereit)
```

| Zustand | Darstellung |
|---|---|
| Hover | Karte hebt sich um 4 px; runder Play-Knopf (40 px) unten im Cover, startet direkt, nur bei `ready` |
| Fokus (Tastatur) | Fokusring (§5.7) |
| Doppelklick / Ctrl+Enter | Start (bei `ready`) |
| Rechtsklick | Kontextmenü: Spielen · Spieldetails · Favorit · Artwork ändern … · Ausblenden · Einstufung (§4.7.1) · (lokal) Aus ICHI entfernen … |
| Lange Titel | 2 Zeilen + Ellipse, vollständig im Tooltip (600 ms) |

**Listenansicht** (Soll): Zeilenhöhe 48 px; Spalten Icon (32 px) · Titel · Quelle · Status · Zuletzt gespielt · Spielzeit. Leere Zellen bleiben leer (empty-states.md §4).

**Suche und Filter:**
- Die Suche läuft über `display_title`. Sie ist tolerant gegenüber Groß- und Kleinschreibung, Diakritika und führenden Artikeln (Normalisierung wie `sort_title`), und Treffer werden mit Gewicht 600 hervorgehoben.
- **Filter:** Quelle (Mehrfachauswahl, ODER), Favoriten (Umschalter) und **Installiert** (Umschalter, Standard aus = alle; erscheint nur, wenn es nicht installierte Spiele gibt), kombiniert mit UND.
- **Nicht installierte Spiele** (E2 neu): normal sortiert, Cover nicht abgedunkelt; in der Statuszeile der Karte „Nicht installiert“ (Icon `circle-dashed`, `text.secondary`) statt der Quelle. Sie fehlen in „Weiterspielen“, weil sie nicht startbar sind **[entschieden, PO 2026-12-10, O-NI2]**. Im Fullscreen erscheinen sie nur in der Bibliothek, nicht in der Home-Shelf „Alle Spiele“ **[entschieden, O-NI1]**.
- **Ausgeblendete Spiele** (Soll, vom Nutzer ausgeblendet über `hidden`): „Ausgeblendete anzeigen“ im Ansichtsmenü; ausgeblendete Karten tragen dann den Hinweis „Ausgeblendet“.
- **Technische Komponenten** (vom System erkannt oder vom Nutzer markiert, z. B. Steamworks Common Redistributables): standardmäßig nicht in der Bibliothek. Die Regeln für Anzeige, Zähler und Suche stehen in §4.7.
- **Zähler:** „37 von 412“.
- Die Weiterspielen-Leiste ist ausgeblendet, solange gesucht oder gefiltert wird.
- **Leerzustände:** empty-states.md ES-5/ES-6.

### 4.3 Spieldetails (Game Center Desktop)

```
┌───────────────────────────────────────────────────────────────────────────┐
│ ← Bibliothek                                                              │
│ ┌───────────────────────────────────────────────────────────────────────┐ │
│ │ BANNER (≈3,1:1, volle Inhaltsbreite, clamp(240px, 32vh, 420px))         │ │
│ │  [LOGO oder Titel]                                                     │ │
│ │  Steam · 47 h gespielt · zuletzt vor 2 Tagen                           │ │
│ │  [ ▶ Spielen ]  [☆]  [⋯]                                               │ │
│ └───────────────────────────────────────────────────────────────────────┘ │
│  Details                                                                  │
│  Status            Bereit                                                 │
│  Spielzeit         47 h 12 min · laut Steam (bzw. „Noch keine erfasst“ ⓘ)│
│  Zuletzt gespielt  12.03.2025, 21:40    (Zeile entfällt ohne Wert)        │
│  Quelle            Steam                                                  │
│  Ort               D:\SteamLibrary\…\Hollow Knight  ⧉                     │
│  Hinzugefügt       12.03.2025                                             │
│  Artwork           Cover: SteamGridDB, von „Artist“   (nur wenn ≠ Standard/Steam) │
└───────────────────────────────────────────────────────────────────────────┘
```

- **Metadaten im MVP sind nur der Titel** (ADR-0004). Es gibt keine Beschreibung, keinen Entwickler und keine Größe; diese Flächen existieren nicht.
- **Faktenzeilen ohne Wert** werden nicht gerendert. Ausnahmen: Status und Spielzeit (empty-states.md §4.2).
- `⧉` kopiert den Pfad in die Zwischenablage.
- **`⋯`-Menü:**
  - Artwork ändern …
  - Installationsordner öffnen (Core-Opener, nur Ordner, ADR-0011)
  - Ausblenden
  - Einstufung: „Als technische Komponente markieren“ bzw. „Als Spiel behandeln“, ggf. „Zurück zur automatischen Einstufung“ (§4.7.1)
  - (lokal) Aus ICHI entfernen …
- **Nicht vorhanden:** „Im Launcher öffnen“ (andere Steam-URI-Befehle sind ausgeschlossen, ADR-0013 #8) und „Spiel beenden“ (kein Kill-Pfad, ADR-0001).
- **Primärbutton** nach Zustand: §7.1.

### 4.4 Einstellungen (Desktop)

Zweispaltig: links die Sektionen (200 px), rechts der Inhalt (max. 720 px). Jede Zeile besteht aus Label, Beschreibung und Control.

| Sektion | Inhalte (MVP) |
|---|---|
| Allgemein | **Startmodus** Desktop (Standard) / Fullscreen (D4) (keine Einstellung für den Vordergrund nach Spielende: immer aktiv, PO 2026-12-09, launch-states.md §5) |
| Quellen | Gruppen Hinzugefügt · Auf diesem PC gefunden · Weitere Plattformen · Manuell; je Plattform Status, Ordner, „Installierte Spiele erkennen“, Entfernen (sources-and-manual-games.md §3) |
| Darstellung | Covergröße (Soll) · Animationen: System folgen / Reduziert / Aus · **Technische Komponenten anzeigen** (Standard aus, §4.7) · Ausgeblendete anzeigen (Soll) |
| Artwork | SteamGridDB (artwork-change.md §5) |
| Controller & Fullscreen | Controller + Glyphenstil (automatisch / Xbox / PlayStation) · **Haltegesten** an/aus · **Haltedauer** 400/600/900/1200 ms · **Tastenverzögerung** 0/150/300/500 ms · **Vibration** (nur wenn unterstützt) · Bestätigen/Zurück tauschen · Fullscreen-Monitor · Testbereich (zeigt die semantische Aktion und die Phase live) |
| Über | Version, Lizenzen (Inter, Lucide …), Logs öffnen (Core-Opener, ADR-0011). Datenschutz-Kurztext: „ICHI speichert Spielzeiten nur auf diesem PC. Erfasst werden auch Spiele, die du außerhalb von ICHI startest, solange ICHI läuft.“ (E5) |

**Entfallen:** „Mit Windows starten“ (E4), „Beim Spielstart minimieren“ (D2). Statt einer Einstellung „Nicht installierte anzeigen“ gibt es den Filter „Installiert“ (§4.2).

### 4.5 Fullscreen-Struktur

**Bezugsfläche und Skalierung:**
- Gestaltet wird auf **1920 × 1080**, mit `--fs-scale = clamp(0.75, min(vw/1920, vh/1080), 2)`.
- Liegt das Seitenverhältnis außerhalb von 16:9, wird über die Anzahl der Spalten bzw. Elemente umbrochen.
- Sichere Ränder: 64 px horizontal und 48 px vertikal (× Skalierung) **[A-9]**.

**Home (Horizont):**

```
┌──────────────────────────────────────────────────────────────────────────┐
│   ▬ ICHI      Home ▬   Bibliothek                         14:32  🎮      │  Topbar 72 px
│  [ BACKDROP: Banner des fokussierten Spiels, oben verankert, Scrim unten ]│
│   LOGO / TITEL (fs.display)                                              │
│   Steam · zuletzt gestern                                                │  Infozone
│   Weiterspielen                                                          │
│ ─────────────────────────────────────────────────────────────────────── │  Horizont 62 %
│   ╔═════╗ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐                             │
│   ║FOKUS║ │   │ │   │ │   │ │   │ │   │ │   │ →                           │  Cover 2:3, Fokus ×1,08
│   ╚═════╝ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘                             │
│   Favoriten ↓                                                            │
│  Ⓐ Öffnen · Ⓐ halten Schnellstart   Ⓧ Optionen   Ⓨ Filter   ☰ Menü      │  Hinweisleiste 56 px
└──────────────────────────────────────────────────────────────────────────┘
```

- **Shelf-Verhalten:** Fokus an fester Position (zweites Element ab Index ≥ 1). Der Backdrop wechselt erst, wenn der Fokus ≥ 250 ms verweilt. Inaktive Shelves auf 40 % Deckkraft.
- **Leere Shelves und Fokus-Einstieg:** empty-states.md §6.
- **Backdrop-Kaskade:**
  1. Banner (oben verankert, füllt den Bereich über dem Horizont, Scrim unten 92 % → 0 %)
  2. ohne Banner: Cover-`w300` mit `filter: blur(40px)`, Skalierung 1,2, Deckkraft 50 %
  3. ohne Cover: `bg.canvas` mit Verlauf in Dominanzfarbe bzw. Titel-Hue (§5.8)

**Bibliothek (Raster):**

```
┌──────────────────────────────────────────────────────────────────────────┐
│   ▬ ICHI      Home   Bibliothek ▬                    412 Spiele · Alle  │
│   ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐    ┃ A   ← Buchstaben-Index  │
│   └───┘ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘    ┃ B     (nur Sort Name)   │
│   Titel des fokussierten Elements                                        │
│  Ⓐ Öffnen · Ⓐ halten Schnellstart  Ⓧ Optionen  Ⓨ Filter  LT/RT Buchstabe  │
└──────────────────────────────────────────────────────────────────────────┘
```
7 Spalten bei 16:9, 9 bei 21:9. Der Titel steht nur unter dem fokussierten Cover.

**Game Center (Fullscreen):**

```
┌──────────────────────────────────────────────────────────────────────────┐
│ [ BANNER/Backdrop-Kaskade vollflächig, Scrim links 92 % → 0 % bei 55 %  ] │
│   LOGO / TITEL                                                           │
│   Steam · 47 h · zuletzt vor 2 Tagen                                     │
│   ╔═══════════╗  ┌─────┐  ┌─────┐                                        │
│   ║ ▶ Spielen ║  │  ☆  │  │  ⋯  │       Aktionszeile, Fokus-Einstieg      │
│   ╚═══════════╝  └─────┘  └─────┘                                        │
│  Ⓐ Spielen   Ⓑ Zurück   Ⓧ Optionen   ⧉ Details                            │
└──────────────────────────────────────────────────────────────────────────┘
```

**Detail-Sheet (`view`, rechts, 480 px × fs-scale):**
- Fakten wie im Desktop (ohne Pfad-Kopieren)
- Artwork-Quellen mit Autor
- Hinweis „Artwork lässt sich am Desktop ändern.“ (artwork-change.md §6)

### 4.6 MVP-Komponentenliste

Legende der Zustände: D Default · H Hover · F Fokus · A Pressed · S Selected · X Disabled · L Loading · E Error.

| Komponente | Varianten | Zustände | Modus |
|---|---|---|---|
| AppShell | desktop, fullscreen | – | beide |
| Native Titelleiste | keine Komponente: nur Fensterkonfiguration (Theme dunkel, Titel „ICHI“, App-Icon) | vom System | Desktop (titlebar.md §3) |
| NavRail | expanded, collapsed; mit Logo-Zeile | Item D H F A S X, Badge | Desktop |
| TabBar | fullscreen-top | D F S | Fullscreen |
| Button | primary, secondary, ghost, danger; sm/md/lg/fs | D H F A X L | beide |
| IconButton | ghost, raised; md/fs | D H F A S X | beide |
| PlayButton | aus Button-primary mit Zustandslogik §7.1 | ready, launching, running, error, missing, unavailable | beide |
| GameCard | cover, row (Liste, Soll) | D H F A(pressed) S L E + Statusoverlay + **Halte-Fortschritt** (PH §3.2) | beide |
| FallbackCover | cover, hero, icon | – | beide |
| GameShelf | fullscreen-horizon, desktop-strip | aktiv/inaktiv; leer → nicht gerendert | beide |
| GameGrid | virtualisiert; mit Gruppentrenner (empty-states.md §4.3) | L, Empty, Filtered-Empty, Error | beide |
| Hero | desktop-banner, fullscreen-backdrop | L, Fallback, geladen | beide |
| SearchField | toolbar, im Dialog | D H F filled X | Desktop |
| SecretField | API-Key (maskiert, „anzeigen“ nur bei Eingabe) | D F filled E | Desktop |
| FilterChip | multi, toggle | D H F A S X | beide |
| Select | Sortierung | D H F open X | Desktop |
| SegmentedControl | Ansicht, Covergröße (Soll) | D H F S | Desktop |
| Switch | – | off/on × D H F X | beide |
| SettingsRow | Switch / Select / Button / Info / Status | D F X | beide |
| SourceStatusRow | ok, scanning, notInstalled, error, disabled | – | Desktop |
| ProviderStatusLine | Status aus artwork-change.md §5.3 | – | Desktop |
| ProgressLine (一) | determinate, indeterminate, hold; 2 px / 4 px | – | beide |
| Badge | source, status | – | beide |
| Toast | info, success, error mit Aktion | – | beide |
| Banner | warning, danger; schließbar | – | Desktop |
| Dialog | confirm, destructive, consent (Opt-in) | Fokusfalle; Default-Fokus auf sicherer Option | beide |
| ArtworkDialog | Typliste, Vergleich, AssetGrid (Paging), CandidateList | artwork-change.md | Desktop |
| Sheet / ContextMenu | desktop-menu, fullscreen-sheet | open, F | beide |
| ButtonHintBar | xbox, playstation, generic, keyboard | wechselt mit Modalität | Fullscreen |
| EmptyState | empty-states.md | – | beide |
| Skeleton | cover, row, hero, asset | statisch | beide |
| Tooltip | – | 600 ms Verzögerung | Desktop |
| FocusRing | standard, onArtwork | – | beide |

### 4.7 Technische Komponenten

**Entscheidung des Projektverantwortlichen (2026-12-08):**
- Steamworks Common Redistributables (appid 228980) und vergleichbare technische Komponenten bzw. Werkzeuge werden **standardmäßig ausgeblendet, nicht gelöscht**.
- Eine Einstellung blendet sie ein.
- Welche Einträge als technisch gelten, legt ADR-0004 fest (ID-Liste). Die Texte sprechen allgemein von „technischen Komponenten“ und nennen nur die Redistributables als Beispiel.
- Die UI kennt das Kennzeichen pro Spiel `GameDto.isTechnical` (ADR-0004, die **wirksame** Einstufung nach manueller Korrektur), die Herkunft der Einstufung (automatisch/manuell, RQ-TC4) und die Einstellung **`show_technical_components`** (Standard `false`).

**Entscheidungen des Projektverantwortlichen (2026-12-08, Folgeauftrag):**

| # | Entscheidung |
|---|---|
| O-TC1 | Technische Komponenten sind im Fullscreen **grundsätzlich ausgeblendet**, unabhängig von der Einstellung |
| O-TC2 | Technische Komponenten können **nicht über ICHI gestartet** werden. Für sie gibt es keine Sessions und keine Spielzeit |
| O-TC3 | Der Nutzer kann die Einstufung **manuell korrigieren, in beide Richtungen**. Die manuelle Wahl ist dauerhaft und wird von Scans nie überschrieben. Sie gehört zum MVP, aber **nicht zu T1** (Gestaltung: §4.7.1) |
| O-TC4 | Automatische Einstufung **nur anhand expliziter, bekannter Merkmale und IDs**. Es gibt keine Namensmuster |

**Abgrenzung:**

| | Technische Komponente | Vom Nutzer ausgeblendet (`hidden`, Soll) |
|---|---|---|
| Wer entscheidet | das System (Einstufung nach IDs/Merkmalen); der Nutzer kann korrigieren (§4.7.1) | der Nutzer (`⋯` → „Ausblenden“) |
| Einblenden | Einstellungen › Darstellung › „Technische Komponenten anzeigen“ | Ansichtsmenü „Ausgeblendete anzeigen“ |
| Kennzeichnung bei Anzeige | Badge „Technisch“ | Hinweis „Ausgeblendet“ |

Beide Schalter sind unabhängig. Ein Eintrag, der beides ist, erscheint nur, wenn **beide** Schalter an sind.

**Einstellung `show_technical_components`**
- **Ort:** Einstellungen › Darstellung, direkt nach „Animationen“.
- **Wortlaut:**

```
Technische Komponenten anzeigen                                    [  ○ ]
Zeigt Einträge, die eine Quelle wie ein Spiel führt, die aber keine Spiele
sind, z. B. Steamworks Common Redistributables. Nur im Desktop-Modus.
Derzeit ausgeblendet: 3
```

- Die Einstellung ist **standardmäßig aus**. Sie wirkt sofort, ohne Neu-Einlesen. Gespeichert wird sie in den Einstellungen (ADR-0005).
- Die Zeile „Derzeit ausgeblendet: n“ zeigt die Anzahl technischer Einträge aller aktiven Quellen. Bei n = 0 lautet sie „Derzeit keine erkannt.“

**Wirkung, wenn die Einstellung aus ist (Standard):**

| Bereich | Verhalten |
|---|---|
| Raster, Liste, Weiterspielen, Favoriten | technische Einträge fehlen vollständig |
| Zähler „Alle Spiele · 412“, „37 von 412“ | zählt **nur** sichtbare Einträge; technische zählen weder als Treffer noch in der Gesamtzahl |
| Quellenchips | Eine Quelle, die nur technische Einträge hat, bekommt keinen Chip |
| Suche | findet technische Einträge nicht. Ist die Treffermenge **0** und passen technische Einträge zum Suchbegriff, steht unter dem Leerzustand eine Zusatzzeile (empty-states.md ES-5) |
| Einstellungen › Quellen | pro Quelle „214 Spiele“ und darunter in `caption`: „+ 3 technische Komponenten (ausgeblendet)“ |
| Leerzustände | empty-states.md ES-3 (Variante „nur ausgeblendete Einträge“) |

**Wirkung, wenn die Einstellung an ist:**
- Technische Einträge erscheinen im Raster, in der Liste und in der Suche wie Spiele und sind normal sortiert. Sie zählen im Zähler mit.
- **Karte:** Fallback- bzw. vorhandenes Cover. In der Statuszeile steht das Badge **„Technisch“** (Badge neutral: `bg.raised`, `text.secondary`, Icon `wrench` aus Lucide) statt der Quelle.
- **Spieldetails:** Banner bzw. Fallback, Faktenliste. Statt des Primärbuttons steht der Hinweis „Technische Komponente von {Quelle}. Sie wird von {Quelle} verwaltet und nicht als Spiel gestartet.“ **[entschieden, O-TC2]**. Der Hinweis bleibt auch bei manueller Einstufung gleich. Die Faktenzeilen „Spielzeit“ und „Zuletzt gespielt“ entfallen. Das `⋯`-Menü enthält nur „Installationsordner öffnen“ und die Einträge zur Einstufung (§4.7.1).
- Die Karte hat keinen Play-Knopf im Hover; Doppelklick und Ctrl+Enter öffnen die Spieldetails statt eines Starts.
- Technische Einträge erscheinen nie in „Weiterspielen“. Für sie werden keine Sessions erfasst (O-TC2); der Core lehnt einen Start mit `LAUNCH_NOT_SUPPORTED` ab (ADR-0004, Folge von O-TC2). Die UI bietet keinen Start an, der Code ist deshalb nur eine Absicherung und hat keinen eigenen Text im Katalog §7.1.

**Fullscreen** **[entschieden, O-TC1]:**
- Technische Komponenten erscheinen im Fullscreen **nie**, unabhängig von der Einstellung.
- Begründung: Der Fullscreen ist zum Spielen da, die Einstellung ist eine Verwaltungsfunktion. Die Einstellung trägt deshalb den Zusatz „Nur im Desktop-Modus“.

**Akzeptanzkriterien:**

| # | Kriterium |
|---|---|
| **AK-TC1** | Frische Installation mit Steamworks Common Redistributables (228980): Der Eintrag ist in Raster, Liste, Suche, Zähler und Quellenchips **nicht** sichtbar, ist aber in der Datenbank vorhanden (kein Löschen) |
| **AK-TC2** | Einstellungen › Darstellung zeigt „Technische Komponenten anzeigen“ mit Standard **aus** und „Derzeit ausgeblendet: n“ mit korrektem n |
| **AK-TC3** | Nach dem Einschalten erscheinen die technischen Einträge ohne Neu-Einlesen. Jeder trägt das Badge „Technisch“, und der Zähler erhöht sich genau um n |
| **AK-TC4** | Eine Suche nach „redist“ bei ausgeschalteter Einstellung zeigt den Leerzustand mit der Zusatzzeile, die die Anzahl passender technischer Einträge nennt und [Technische Komponenten anzeigen] anbietet |
| **AK-TC5** | Einstellungen › Quellen zeigt pro Quelle die Zahl der ausgeblendeten technischen Komponenten getrennt von der Spielanzahl |
| **AK-TC6** | Im Fullscreen erscheinen technische Einträge in keiner Shelf und nicht im Raster, auch nicht bei eingeschalteter Einstellung (O-TC1, entschieden) |
| **AK-TC7** | Spieldetails eines technischen Eintrags zeigen keinen Spielen-Button, sondern den Hinweistext, und keine Faktenzeilen „Spielzeit“ und „Zuletzt gespielt“. Die Karte hat keinen Play-Knopf; Doppelklick und Ctrl+Enter öffnen die Details (O-TC2, entschieden) |
| **AK-TC8** | „Technische Komponenten anzeigen“ und „Ausgeblendete anzeigen“ wirken unabhängig voneinander. Ein Eintrag, der beides ist, erscheint nur bei beiden an |

#### 4.7.1 Einstufung manuell korrigieren (O-TC3)

**Umfang:** nur Desktop. Gehört zum MVP, **nicht zu T1 und nicht zu T2** (PO O-T2-3). Die Beschriftungen in diesem Abschnitt sind verbindlich (PO B1); ADR-0004 verweist hierher. Der Fullscreen hat keinen Einstieg; er zeigt nur die Folge der Einstufung.

**Modell für die UI:** Jeder Eintrag hat eine **automatische** Einstufung (vom Scan, O-TC4) und optional eine **manuelle** (vom Nutzer). Wirksam ist die manuelle, falls gesetzt, sonst die automatische. Alle Regeln in §4.7 (Ausblendung, Zähler, Suche, Badge, Fullscreen, Start) gelten für die **wirksame** Einstufung. Ein Scan ändert nur die automatische Einstufung; die manuelle bleibt bestehen (O-TC3).

**Einstieg:**
- Spieldetails › `⋯`-Menü und gleichlautend das Kontextmenü der Karte (Rechtsklick, Kontextmenütaste, Shift+F10).
- Die Einträge stehen nach einer Trennlinie unter „Ausblenden“, vor „Aus ICHI entfernen …“.
- Einen technischen Eintrag erreicht der Nutzer nur, wenn er sichtbar ist: über die Einstellung, den Leerzustand ES-3 oder die Suchzusatzzeile ES-5. Einen zweiten Weg gibt es bewusst nicht.

**Menüeinträge nach Zustand:**

| Wirksame Einstufung | Herkunft | Menüeinträge |
|---|---|---|
| Spiel | automatisch | „Als technische Komponente markieren …“ (die Ellipse nur, wenn eine Bestätigung folgt, siehe unten) |
| Technisch | automatisch | „Als Spiel behandeln“ |
| Spiel | manuell | „Als technische Komponente markieren“ · „Zurück zur automatischen Einstufung (Technische Komponente)“ |
| Technisch | manuell | „Als Spiel behandeln“ · „Zurück zur automatischen Einstufung (Spiel)“ |

- „Zurück zur automatischen Einstufung“ nennt in Klammern immer das Ergebnis, das danach gilt. Entspricht die automatische Einstufung inzwischen der manuellen (z. B. nach einer neuen ID-Liste), lautet der Eintrag „Zurück zur automatischen Einstufung (unverändert)“. Er entfernt dann nur die manuelle Markierung.
- „Als Spiel behandeln“ bei manuell technisch und „Als technische Komponente markieren“ bei manuell Spiel heben die manuelle Wahl auf, wenn die Gegenrichtung der automatischen entspricht. Der Nutzer sieht das nicht als eigenen Schritt; danach steht keine Kennzeichnung „manuell eingestuft“ mehr. So gibt es nie eine manuelle Wahl, die der automatischen gleicht. **[Vorschlag]**

**Kennzeichnung „manuell eingestuft“:**
- **Spieldetails**, Faktenliste: neue Zeile „Einstufung“, nur bei manueller Wahl:
  - „Spiel · manuell eingestuft“
  - „Technische Komponente · manuell eingestuft“
- Ohne manuelle Wahl entfällt die Zeile (Regel „Faktenzeilen ohne Wert“, §4.3).
- **Karte:** keine zusätzliche Kennzeichnung. Die Karte zeigt nur die wirksame Einstufung (Badge „Technisch“ oder Quelle). Begründung: Die Einstufung ist eine seltene Verwaltungsangabe und gehört nicht ins Raster.

**Wirkung der Korrektur:**

| Bereich | Technisch → Spiel („Als Spiel behandeln“) | Spiel → technisch („Als technische Komponente markieren“) |
|---|---|---|
| Ausblendung, Raster, Suche | sofort sichtbar wie jedes Spiel, unabhängig von der Einstellung; Badge „Technisch“ entfällt | bei ausgeschalteter Einstellung sofort ausgeblendet; bei eingeschalteter mit Badge „Technisch“ |
| Zähler, Quellenchips, „Derzeit ausgeblendet: n“, Einstellungen › Quellen | zählt als Spiel | zählt als technische Komponente |
| Start, Sessions, Spielzeit | Spielen-Button; Sessions und Spielzeit ab jetzt (E5). Frühere Zeiträume werden nicht nachträglich erfasst | kein Start, keine neuen Sessions (O-TC2). Bereits erfasste Spielzeit bleibt gespeichert, wird aber nicht angezeigt, und erscheint wieder nach der Rückkehr zu „Spiel“ |
| Weiterspielen | erscheint, sobald eine Session existiert | verschwindet sofort |
| Favoriten | normal | die Markierung bleibt gespeichert; der Eintrag fehlt in Favoriten-Filter und -Shelf, solange er technisch ist |
| Fullscreen | erscheint wie jedes Spiel | erscheint nicht (O-TC1) |
| Leerzustände | ES-3 „nur technische Komponenten“ entfällt, wenn dadurch ein Spiel entsteht | war es das letzte sichtbare Spiel, greift ES-3 |

**Bestätigung, nur wenn nötig:**
- **Technisch → Spiel:** nie. Danach erscheint der Toast „{Titel} wird jetzt als Spiel behandelt.“ mit [Rückgängig].
- **Spiel → technisch:** Ein Bestätigungsdialog erscheint **nur**, wenn der Eintrag etwas verliert, das der Nutzer sieht: erfasste Spielzeit, Favorit oder Platz in „Weiterspielen“. Sonst gibt es keinen Dialog, sondern den Toast „{Titel} ist als technische Komponente markiert{ und ausgeblendet}.“ mit [Rückgängig]. Der Zusatz „und ausgeblendet“ steht bei ausgeschalteter Einstellung.
- Dialog:

```
Als technische Komponente markieren?
{Titel} wird nicht mehr als Spiel geführt: kein Start über ICHI,
nicht in Weiterspielen, Favoriten und im Fullscreen.
Die in ICHI erfasste Spielzeit (47 h 12 min) bleibt gespeichert und erscheint
wieder, wenn du den Eintrag später als Spiel behandelst.
                                         [Abbrechen]  [Markieren]
```

- „Spielzeit“ meint in diesem Abschnitt die in ICHI erfasste Spielzeit; ein Plattformwert bleibt ohnehin bei der Plattform. Die Zeile zur Spielzeit entfällt ohne ICHI-Spielzeit. Der Fokus startet auf [Abbrechen]; Esc bricht ab.
- **Sperre:** Solange der Eintrag `launching` oder `running` ist, sind beide Einstufungs-Einträge deaktiviert, mit Tooltip „Nicht möglich, solange das Spiel startet oder läuft.“ **[entschieden, PO 2026-12-09]** So endet keine laufende Session durch eine Umstufung.
- **Rückgängig** stellt den vorherigen Zustand wieder her, einschließlich Herkunft (automatisch bzw. manuell). Toastdauer und Verhalten wie bei den übrigen Toasts mit Aktion.

**Fokus nach der Korrektur:**
- In den **Spieldetails** bleibt der Fokus auf dem `⋯`-Button. Die Ansicht wechselt sofort zwischen Spielen-Button und Hinweistext; die Ansicht bleibt offen, auch wenn der Eintrag jetzt ausgeblendet ist. „← Bibliothek“ führt dann zum Raster ohne den Eintrag; der Fokus folgt dem Algorithmus in §6.5 (derselbe Index, sonst Default-Fokus).
- Im **Kontextmenü einer Karte**, die dadurch verschwindet, gilt derselbe Algorithmus: Fokus auf die Karte, die jetzt an diesem Index steht, sonst auf den Leerzustand.

**Tastatur:** Das `⋯`-Menü und das Kontextmenü öffnen mit Enter/Leertaste auf `⋯` bzw. mit Kontextmenütaste oder Shift+F10 auf der Karte (§6.6). Pfeiltasten wählen, Enter oder Leertaste löst aus, Esc schließt und gibt den Fokus an den Auslöser zurück (§6.5). Deaktivierte Einträge bleiben mit den Pfeiltasten erreichbar und geben ihren Tooltip als Beschreibung aus. Im Dialog wechselt Tab zwischen den Buttons, Enter löst den fokussierten aus. [Rückgängig] im Toast ist per Tastatur erreichbar wie bei jedem Toast mit Aktion (§4.6).

**Texte:**

| Schlüssel | Deutsch |
|---|---|
| Menü | „Als Spiel behandeln“ · „Als technische Komponente markieren“ · „Zurück zur automatischen Einstufung ({Ergebnis})“ |
| Faktenzeile | „Einstufung“: „Spiel · manuell eingestuft“ / „Technische Komponente · manuell eingestuft“ |
| Toasts | „{Titel} wird jetzt als Spiel behandelt.“ · „{Titel} ist als technische Komponente markiert.“ · „… markiert und ausgeblendet.“ · „{Titel} folgt wieder der automatischen Einstufung.“ — jeweils [Rückgängig] |
| Sperre | „Nicht möglich, solange das Spiel startet oder läuft.“ |

**Akzeptanzkriterien (nicht Teil von T1):**

| # | Kriterium |
|---|---|
| **AK-TC9** | Steamworks Common Redistributables, Einstellung an: `⋯` → „Als Spiel behandeln“ entfernt das Badge, zeigt den Spielen-Button und die Faktenzeile „Einstufung: Spiel · manuell eingestuft“ ohne Dialog. Nach dem Ausschalten der Einstellung bleibt der Eintrag sichtbar, und der Zähler zählt ihn als Spiel |
| **AK-TC10** | Ein Spiel ohne erfasste Spielzeit, nicht Favorit, nicht in Weiterspielen: „Als technische Komponente markieren“ wirkt ohne Dialog. Bei ausgeschalteter Einstellung verschwindet die Karte aus Raster, Suche und Zähler; der Toast lautet „… markiert und ausgeblendet.“ mit [Rückgängig] |
| **AK-TC11** | Ein Spiel mit erfasster Spielzeit oder als Favorit: Der Bestätigungsdialog erscheint, nennt die Spielzeit und startet mit dem Fokus auf [Abbrechen]. Esc ändert nichts |
| **AK-TC12** | Nach einem neuen Scan ist jede manuelle Einstufung unverändert, auch wenn die automatische Einstufung anders lautet (O-TC3) |
| **AK-TC13** | „Zurück zur automatischen Einstufung ({Ergebnis})“ nennt das korrekte Ergebnis, entfernt die Faktenzeile „Einstufung“ und wendet die automatische Einstufung sofort an |
| **AK-TC14** | Erfasste Spielzeit eines Spiels bleibt nach „markieren“ und anschließender Rückkehr zu „Spiel“ vollständig erhalten. Während der technischen Phase entstehen keine Sessions |
| **AK-TC15** | Ein manuell als Spiel eingestufter Eintrag erscheint im Fullscreen wie jedes Spiel. Ein manuell als technisch markierter erscheint dort nie. Der Fullscreen bietet keine Einstufungsaktion |
| **AK-TC16** | Während `launching`/`running` sind beide Einstufungs-Einträge deaktiviert und zeigen den Sperr-Tooltip |
| **AK-TC17** | Alles per Tastatur bedienbar: Kontextmenütaste oder Shift+F10 auf der Karte, Pfeiltasten, Enter, Esc; nach Esc liegt der Fokus wieder auf dem Auslöser. [Rückgängig] im Toast stellt Einstufung und Herkunft wieder her |

---

## 5. Visuelle Spezifikation – Tokens

Schema `<kategorie>.<rolle>[.<variante>]` → CSS `--color-bg-canvas`. **[Vorschlag]** Die Quelle ist eine JSON-Datei, daraus werden CSS-Variablen erzeugt.

### 5.1 Farbe (dark-first)

**Flächen:**

| Token | Wert | Rolle |
|---|---|---|
| `color.bg.canvas` | `#0E0F11` | App-Hintergrund, Scrim-Ziel |
| `color.bg.surface` | `#16181B` | Navigationsleiste, Panels |
| `color.bg.raised` | `#1E2024` | Secondary-Buttons, Inputs, Menüs, Fallback-Basis |
| `color.bg.overlay` | `#272A2F` | Dialoge, Sheets, Tooltips |
| `color.scrim` | `#0E0F11` mit 0–92 % | über Artwork |
| `color.backdrop` | `#000000` mit 60 % | hinter Dialogen |

**Text und Linien** (Kontrast gegen canvas / surface / raised / overlay):

| Token | Wert | canvas | surface | raised | overlay | Regel |
|---|---|---|---|---|---|---|
| `color.text.primary` | `#EDEAE4` | 15,97 | 14,81 | 13,59 | 11,99 | Titel, Fließtext |
| `color.text.secondary` | `#A9A6A0` | 7,90 | 7,33 | 6,72 | 5,93 | Metadaten |
| `color.text.tertiary` | `#85837E` | 5,06 | 4,70 | 4,31 | 3,80 | auf raised/overlay nur ≥ 18,7 px semibold |
| `color.text.disabled` | `#5C5B57` | 2,82 | 2,62 | 2,40 | 2,12 | nur deaktiviert, nie einziges Signal |
| `color.line.subtle` | `#2E3137` | 1,47 | 1,36 | – | – | dekorative Trenner |
| `color.line.control` | `#70747C` | 4,09 | 3,79 | 3,48 | 3,07 | Input-Rahmen (≥ 3:1) |

**Marke und Interaktion:**

| Token | Wert | Kontrast | Rolle |
|---|---|---|---|
| `color.accent` | `#F0603A` | 5,88 auf canvas | Primärfläche, Auswahlmarke, Signet, Halte-Fortschritt |
| `color.accent.hover` | `#FF7A55` | 7,46 auf canvas | Hover/Pressed Primär |
| `color.on-accent` | `#140B08` | 5,96 auf accent | Text auf Primär (Weiß nur 3,26) |
| `color.focus` | `#F4EFE6` | 16,74 auf canvas | Fokusring außen |
| `color.focus.halo` | `= bg.canvas` | 19,18 gegen Weiß | Fokusring innen |

**Status** (immer mit Icon und Text):

| Token | Wert | canvas | overlay | Bedeutung |
|---|---|---|---|---|
| `color.status.success` | `#4FC48A` | 8,76 | 6,58 | läuft, verbunden |
| `color.status.warning` | `#E9B44C` | 10,13 | 7,61 | eingeschränkt, nicht gefunden |
| `color.status.danger` | `#FF5C70` | 6,41 | 4,81 | Fehler |
| `color.status.info` | `#72A9FF` | 8,07 | 6,06 | Hinweise, Einlesen |

**Konflikt Zinnober gegen `danger`:** Die beiden Farben werden nie ohne Icon oder Text unterschieden. Fehler-Buttons sind `secondary` mit danger-Icon; die `danger`-Fläche gibt es nur in destruktiven Bestätigungen (entschieden durch den CD).

**Interaktions-Overlays:**
- `state.hover`: Weiß 6 %
- `state.pressed`: Weiß 10 %
- `state.selected`: Weiß 8 % + Auswahlmarke
- `state.disabled.opacity`: 0,40

Ein Light Theme ist nicht im MVP. Die Tokens sind semantisch benannt und dafür vorbereitet.

### 5.2 Typografie

| Rolle | Schrift | Lizenz / Verfügbarkeit |
|---|---|---|
| UI & Display | **Inter 4.x Variable** (wght, opsz) | SIL OFL 1.1, als `woff2` gebündelt (Latin, Latin-Ext, Kyrillisch, Griechisch, ca. 350 KB), Lizenzdatei liegt bei; kein CDN (CSP `self`, ADR-0011) |
| CJK-Fallback | Yu Gothic UI · Microsoft YaHei UI · Microsoft JhengHei UI · Malgun Gothic | Windows-Systemschriften, nicht gebündelt **[A-11]** |
| Zahlen | Inter `tabular-nums` | – |

Font-Stack:
```
"Inter", "Yu Gothic UI", "Microsoft YaHei UI", "Microsoft JhengHei UI", "Malgun Gothic", "Segoe UI", system-ui, sans-serif
```

**Desktop-Skala** (px / Zeilenhöhe):

| Token | Größe / LH | Gewicht | Tracking |
|---|---|---|---|
| `type.display` | 40 / 44 | 650 | −0,02 em |
| `type.title1` | 28 / 34 | 600 | −0,015 em |
| `type.title2` | 22 / 28 | 600 | −0,01 em |
| `type.title3` | 17 / 24 | 600 | 0 |
| `type.body` | 15 / 22 | 400 | 0 |
| `type.body.strong` | 15 / 22 | 560 | 0 |
| `type.label` | 13 / 18 | 500 | +0,005 em |
| `type.caption` | 12 / 16 | 400 | +0,01 em, Minimum |

**Fullscreen-Skala** (bei 1080p, × `--fs-scale`):

| Token | Größe / LH | Gewicht |
|---|---|---|
| `type.fs.display` | 72 / 76 | 650 |
| `type.fs.title` | 40 / 48 | 600 |
| `type.fs.headline` | 32 / 40 | 600 |
| `type.fs.body` | 26 / 36 | 400 |
| `type.fs.label` | 24 / 32 | 500 |
| `type.fs.hint` | 22 / 28 | 500, Minimum |

**Regeln:**
- Keine Großbuchstaben mit weitem Tracking (Ausnahme: Wortmarke). Kein Kursiv.
- Text auf Artwork steht auf Scrim ≥ 80 %.
- Titel mit über 40 Zeichen werden im Banner auf `title1` bzw. `fs.title` reduziert, höchstens 2 Zeilen mit `text-wrap: balance`.

### 5.3 Spacing

Die Basis ist 4 px. Im Fullscreen wird mit `--fs-scale` multipliziert.

| Token | 0 | 0.5 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 20 | 24 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| px | 0 | 2 | 4 | 8 | 12 | 16 | 20 | 24 | 32 | 40 | 48 | 64 | 80 | 96 |

Feste Zuordnungen:
- Buttons: md 8 × 16, lg 12 × 20, fs 16 × 32
- Karte → Titel: 8
- Sektionen: 48 (Desktop) bzw. 64 (Fullscreen)

### 5.4 Radien

| Token | Wert | Einsatz |
|---|---|---|
| `radius.none` | 0 | Banner, Trenner |
| `radius.sm` | 4 | Chips, Badges, Tooltips |
| `radius.md` | 8 | Cover, Inputs, Buttons md, Menüs, Vorschaukacheln |
| `radius.lg` | 12 | Dialoge, Sheets, Buttons fs |
| `radius.full` | 9999 | Switch, PlayButton rund, Statuspunkt |

### 5.5 Ebenen und Schatten

| Ebene | z | Schatten |
|---|---|---|
| `layer.base` | 0 | – |
| `layer.raised` | 1 | e1 |
| `layer.sticky` | 10 | e1 |
| `layer.dropdown` | 100 | e2 |
| `layer.sheet` | 200 | e3 |
| `layer.modal` | 300 | e3 + Backdrop |
| `layer.toast` | 400 | e2 |

```
e1: 0 1px 0 rgba(255,255,255,.04) inset, 0 2px 6px rgba(0,0,0,.35)
e2: 0 1px 0 rgba(255,255,255,.05) inset, 0 8px 24px rgba(0,0,0,.45)
e3: 0 1px 0 rgba(255,255,255,.06) inset, 0 16px 48px rgba(0,0,0,.55)
```

### 5.6 Motion

| Token | Dauer | Easing | Einsatz |
|---|---|---|---|
| `motion.instant` | 0 | – | reduzierte Bewegung „Aus“ |
| `motion.fast` | 120 ms | standard | Hover, Pressed, Fokusring, Ausblenden der Halte-Linie |
| `motion.base` | 180 ms | standard | Fokus-Skalierung, Menüs, Einblenden der Weiterspielen-Leiste |
| `motion.slow` | 280 ms | emphasized | Sheets, Dialoge, Shelf-Wechsel |
| `motion.scene` | 420 ms | standard | Backdrop-Überblendung, Moduswechsel |
| `motion.exit` | ⅔ Eintritt | exit | Schließen |

```
easing.standard   = cubic-bezier(0.2, 0, 0, 1)
easing.emphasized = cubic-bezier(0.05, 0.7, 0.1, 1)
easing.exit       = cubic-bezier(0.3, 0, 1, 1)
```

**Animationsbudget (verbindlich):**
1. Animiert werden nur `transform` und `opacity`.
2. **Statische** Filter sind erlaubt, und zwar nur einer: `filter: blur()` auf genau einer Backdrop-Ebene im Fullscreen (§4.5), nie animiert. Die Überblendung erfolgt über die Opacity zweier Ebenen. Kein `backdrop-filter`.
3. Höchstens eine Backdrop-Überblendung gleichzeitig; ein neuer Fokuswechsel bricht sie ab.
4. Keine Endlosanimationen außer ProgressLine. Kein Shimmer, kein Pulsieren, kein Video, kein Parallax.
5. Fokuswechsel bei gehaltenem D-Pad (≈ 11 Hz) ohne Frame-Drops; jede Fokus-Animation ist abbrechbar.
6. Ziel 60 fps auf Referenz-Hardware **[A-12]**; mindestens 30 fps auf Handheld bei 800p.

**Reduzierte Bewegung** (`prefers-reduced-motion` und Einstellung System/Reduziert/Aus):
- **Reduziert:** keine Positions- oder Skalierungsänderungen; Überblendungen ≤ 120 ms Opacity; indeterminierte Linie als Opacity-Puls.
- **Aus:** alle Dauern 0; die ProgressLine ist statisch; die Halte-Linie springt in 3 Stufen (PH §3.4).

### 5.7 Fokusring

| | Desktop | Fullscreen |
|---|---|---|
| Aufbau | 2 px `focus.halo` + 2 px `focus` | 3 px `focus.halo` + 4 px `focus` |
| Radius | Element + 4 | Element + 7 × fs-scale |
| Sichtbarkeit | nur bei Tastatur bzw. Gamepad (`:focus-visible`) | immer genau ein Element |
| Zusatz | – | Cover ×1,08 (gedrückt ×1,05); Buttons ×1,04 |

Der Doppelring ist auf Weiß (Halo 19,18:1), auf Schwarz (Ring 16,74:1) und auf `accent` sichtbar.

### 5.8 Artwork

**Typen** (ADR-0010: `cover`, `hero`, `logo`, `icon`):

| Typ | UI-Name | Verhältnis | Mindestgröße | Ideal | Verwendung | Fallback |
|---|---|---|---|---|---|---|
| `cover` | Cover | 2:3 | 300 × 450 | 600 × 900 | Raster, Shelves, Weiterspielen | generiertes Cover |
| `hero` | Banner | ≈ 3,1:1 | 1280 × 413 | 3840 × 1240 | Spieldetails, Fullscreen-Backdrop | Backdrop-Kaskade (§4.5) bzw. Verlauf in Dominanzfarbe |
| `logo` | Logo | frei, transparent | 400 px breit | 1600 px | statt des Titeltexts im Banner | Titeltext |
| `icon` | Icon | 1:1 | 32 × 32 | 256 × 256 | Listenansicht | Buchstaben-Kachel in Titel-Hue |

**Quellen und Priorität** je Spiel und Typ (artwork-change.md §1):
1. Deine Auswahl, genau eine: entweder eigene Datei oder SteamGridDB, die neueste ersetzt die vorige.
2. Automatisch: Steam `librarycache`, Plattform-Artwork aus dem Konto (P3) und, für manuelle Spiele nach bestätigter Zuordnung, SteamGridDB (Q2, ADR-0016). Eine automatische Ergänzung aus SteamGridDB für Plattformspiele gibt es im MVP nicht.
3. Generiertes Fallback.

**Darstellung:**
- `object-fit: cover`; Zuschnitt beim Cover mittig, beim Banner oben-mittig.
- **Thumbs:** Das Raster nutzt `w300`; das Original nur ab fs-scale ≥ 1,5 oder bei Covergröße L.
- **Logo:** Ein automatisches Logo erscheint nur mit `hasAlpha`. Ein Logo aus „Deine Auswahl“ wird immer gezeigt (die Wahl des Nutzers gewinnt, mit Warnung beim Auswählen).
- **Laden:** Fläche in `dominantColor` bzw. `bg.raised`; das Bild blendet mit `motion.fast` per Opacity ein.
- **Defekt oder fehlend:** sofort Fallback, ohne Fehlericon am Cover.

**Fallback-Cover** (Regelfall, gleiche Gestaltungspriorität wie echtes Artwork):

```
┌──────────────┐
│              │  bg.raised + Verlauf in der „Titel-Hue“ (Hash des display_title → Hue,
│              │  Chroma niedrig, L 18–24 %); benachbarte Karten unterscheiden sich sichtbar
│  ──────────  │  一-Horizontlinie bei 62 %, 2 px, text.tertiary
│  Hollow      │  Titel type.title3 / fs.headline, max. 4 Zeilen, balance, linksbündig
│  Knight      │
│        Steam │  Quelle caption, text.secondary
└──────────────┘
```
Fallback-Icon: Anfangsbuchstabe des `sort_title` (`type.title3`, 600) auf derselben Titel-Hue-Fläche.

---

## 6. Interaktionsspezifikation

### 6.1 Eingabemodalität

- Die zuletzt benutzte Modalität (`pointer`, `keyboard`, `gamepad`) ist aktiv. Sie wird im Frontend aus den Ereignissen abgeleitet (ADR-0008).
- **Desktop:**
  - Fokusring nur bei Tastatur oder Gamepad.
  - Kommt die erste Gamepad-Eingabe, gibt es einmal pro Sitzung den Toast „Controller erkannt – ☰ gedrückt halten öffnet den Fullscreen“.
  - Die Desktop-UI bleibt per D-Pad bedienbar, ist dafür aber nicht optimiert.
- **Fullscreen:**
  - Glyphen der aktiven Modalität: Xbox, PlayStation, generisch oder Tastatur.
  - **[A]** Steam Input kann einen DualSense als Xbox-Pad melden (ADR-0008, S1). Dann erscheinen Xbox-Glyphen; die manuelle Wahl in den Einstellungen bleibt möglich.
  - Eine Mausbewegung zeigt den Cursor 3 s, und ein Klick setzt den Fokus.

### 6.2 Semantische Aktionen und Mapping (ADR-0008)

| Aktion | Xbox | PlayStation | Tastatur (Fullscreen) | Auslösung |
|---|---|---|---|---|
| `navigate.*` | D-Pad, linker Stick | D-Pad, linker Stick | Pfeiltasten | `down` + `repeat` |
| `confirm` | A | ✕ | Enter, Leertaste | `down`; auf Hold-Elementen `up`, sofern kein `hold` (PH §2) |
| `back` | B | ○ | Esc, Backspace | `up` |
| `context` | X | □ | Kontextmenü-Taste, `X` | `down` |
| `filter` | Y | △ | `Y`, `/` | `down` |
| `tab.prev/next` | LB / RB | L1 / R1 | Q / E | `down` (zyklisch) |
| `page.prev/next` | LT / RT | L2 / R2 | Bild↑ / Bild↓ | `down` + `repeat` |
| `menu` | Menu ☰ | Options | F1 / Tab **[A-13]** | Fullscreen: `down` → Quick-Menü · Desktop: **Halten** → Fullscreen (PH H2) |
| `view` | View | Create | `I` | `down` → Detail-Sheet |
| `scroll.y` | rechter Stick | rechter Stick | – | Achse |
| – | Guide / PS | – | – | nicht belegt |

- **Schnellstart:** `confirm` halten auf einer GameCard im Fullscreen (Status `ready`). Ersatzwege ohne Halten: Shift+Enter oder `context` → „Spielen“ (erster Eintrag).
- **Einstellungen und Parameter:** ADR-0008, Abschnitt Konfiguration, und PH §3.1/§6. Vertauschte Belegung von Bestätigen und Zurück (`swapConfirmBack`) wird in Rust angewendet; die Glyphen folgen.
- **Repeat:** 400 ms Verzögerung, dann 90 ms, nach 1,5 s 50 ms. Stick 0,5 / 0,3 mit Hysterese.
- **Präzisierung zu PH §3.2:** Die Halte-Linie richtet sich am **Empfang** von `down` aus und nicht an `down.t`, weil `t` von Gamepad und Tastatur nicht vergleichbar ist (ADR-0008 R4). Maßgeblich bleibt das `hold`-Ereignis (PH §7.2).

### 6.3 D-Pad-Regeln

1. Im Fullscreen ist immer genau ein Element fokussiert.
2. Benannte Fokusregionen; erst innerhalb der Region navigieren, dann zur räumlich nächsten Region.
3. **Kein Wrap per D-Pad.** Am Rand gibt es einen Bump (2 px × 120 ms, entfällt bei reduzierter Bewegung). Nur die Tabs wechseln zyklisch.
4. Raster: Spaltenerinnerung bei kurzen Zeilen.
5. Shelves merken sich ihren Index.
6. ↑ aus der obersten Inhaltsregion führt zum **aktiven** Tab; ↓ aus der Topbar stellt den letzten Inhaltsfokus wieder her.
7. Im Game Center ist die Aktionszeile horizontal; ↑ tut nichts.
8. Das fokussierte Element liegt immer innerhalb der sicheren Ränder.
9. Deaktivierte Elemente mit Erklärung sind fokussierbar; rein dekorative nie. Gruppentrenner im Raster sind nicht fokussierbar.
10. Ein laufender Druck bricht bei Fokus- und Moduswechsel ab (PH §2.3).

### 6.4 Back-Verhalten (E8, produktweit)

`back` schließt immer die oberste Schicht:

```
1. Tooltip/Toast mit Fokus               → schließen
2. Dialog / Sheet / Menü                 → schließen (= Abbrechen), Fokus auf den Auslöser
3. Texteingabe mit Inhalt                → leeren
4. Texteingabe leer                      → Feld verlassen
5. Aktiver Filter (Fullscreen)           → bleibt (Reset nur im Filter-Sheet)
6. Screen im Stack                       → pop + Fokuswiederherstellung
7. Wurzel, Fokus nicht auf Default       → Default-Fokus + Scroll an den Anfang
8. Wurzel, Fokus auf Default             → Verlassen-Dialog
```

- Ein `back` während eines ausstehenden `confirm`-Drucks bricht nur ab (PH §2.3).
- **Verlassen-Dialog:** „Weiter in ICHI“ (Default) · „Zum Desktop“ · „ICHI beenden“. „Beenden“ schließt ICHI; laufende Spiele laufen weiter (ADR-0001).
- **Desktop:** Esc nach den Regeln 1–4 und 6; Alt+← und Maustaste 4 = Regel 6; an der Wurzel tut Esc nichts.

### 6.5 Fokus-Einstieg und Wiederherstellung

| Screen | Erster Einstieg | Rückkehr |
|---|---|---|
| Fullscreen Home | erste sichtbare Shelf [0] (empty-states.md §6) | letzter Fokus (`shelfId` + `gameId`), Scroll je Shelf |
| Fullscreen Bibliothek | erstes Element | letzter Fokus + Scrolloffset |
| Game Center | Primäraktion des Zustands | nach Spielende: Primäraktion |
| Nach Schnellstart | Fokus bleibt auf dem Cover | nach Spielende: dasselbe Cover |
| Sheet / Kontextmenü | erster Eintrag | Schließen → Auslöser |
| Dialog | sichere Option | – |
| Desktop-Bibliothek | kein Autofokus | letzte Scrollposition + zuletzt geöffnete Karte |
| Moduswechsel | – | Route, Scroll und Fokus je Modus aus dem Store (ADR-0009) |

**Algorithmus:**
1. Element mit der stabilen ID (`gameId`, `regionId`) fokussieren.
2. Fehlt es, denselben Index in der Region nehmen, begrenzt auf die vorhandenen Elemente.
3. Ist die Region leer, den Default-Fokus des Screens nehmen.
4. Ändern sich die Daten unter dem Fokus, bleibt der Fokus am Spiel.

### 6.6 Maus und Tastatur im Desktop

| Eingabe | Aktion |
|---|---|
| Ctrl+K, `/` | Suche |
| Enter auf Karte | Spieldetails |
| Ctrl+Enter, Doppelklick | Start (bei `ready`) |
| Pfeiltasten im Raster | räumliche Navigation |
| Tab / Shift+Tab | Navigationsleiste → Toolbar → Filter → Inhalt |
| Kontextmenütaste, Shift+F10, Rechtsklick | Kontextmenü der Karte |
| F11 | Fullscreen |
| Alt+←, Maustaste 4 | zurück |
| Ctrl+, | Einstellungen |
| Alt+F4, Fenster-X | ICHI beenden (E4) |

Im Desktop gibt es **keine** Haltegesten mit Maus oder Tastatur (PH §4).

---

## 7. Zustände und Edge Cases

### 7.1 Spielstatus (ADR-0007)

**Präzisierung für T2 (Desktop, Maus/Tastatur):** [launch-states.md](launch-states.md). Bei Widerspruch gilt dort.


| Status | Primäraktion | Stil | Sekundärinfo | Karten-Overlay |
|---|---|---|---|---|
| `ready` | ▶ **Spielen** | primary | Spielzeit, zuletzt gespielt | – |
| `launching` | **Startet …** (deaktiviert, ProgressLine) | primary L | „Warte auf {Launcher} …“ (Steam/Epic) | ProgressLine am Coverfuß |
| `running` | **Zum Spiel wechseln** (Label-Zusatz „Läuft · 12 min“ darunter) | secondary + success-Punkt | „Gestartet 14:20“; auch bei externem Start (E5) | Punkt + „Läuft“ |
| `error` | ↻ **Erneut versuchen** | secondary + danger-Icon | Text aus dem Katalog unten + [Details] | danger-Punkt |
| `notInstalled` (E2 neu) | kein Button; Text „Nicht installiert. Installiere es über {Plattform}.“ (Fullscreen: Fokus-Einstieg auf ☆) | – | Spielzeit, zuletzt gespielt (falls von der Plattform) | „Nicht installiert“ |
| `unavailable` | ▶ Spielen (deaktiviert, fokussierbar) | primary X | „{Launcher} wurde nicht gefunden.“ + [Quellen öffnen] (Desktop; nur bei hinzugefügten Plattformen) | „Nicht verfügbar“ |
| `missing` | manuell: **Exe neu wählen …**; Steam/Epic: **Erneut prüfen** (Fullscreen: „Am Desktop beheben“) | secondary + warning | „Installation nicht gefunden: {Pfad}“ | warning-Punkt |

**Hinweis zu `running`:**
- „Zum Spiel wechseln“ ruft `game_focus_window(gameId)` auf (ADR-0007), nur auf Nutzeraktion und ohne Foreground-Umgehung.
- Bei Erfolg liegt das Spiel vorn, und ICHI pausiert die Eingaben (ADR-0008).
- Bei `FOCUS_WINDOW_FAILED` erscheint der Katalogtext unten inline unter dem Button (Fullscreen: Toast). Der Button bleibt aktiv für einen neuen, **manuellen** Versuch; es gibt keine automatische Wiederholung.
- Ein Spiel wird nie aus ICHI beendet (ADR-0001).

**Übergänge:**

```
ready ─Start→ launching ─(Prozess)→ running ─(Ende)→ ready + Toast „Gespielt: 43 min“
launching ─(90 s, LAUNCH_TIMEOUT)→ error ─(Prozess erscheint doch)→ running
error ─Erneut versuchen→ launching
ready ─(externer Start erkannt)→ running
ready ─(Quelle NotInstalled/Error)→ unavailable ─(Quelle zurück)→ ready
ready ─(Exe/Ordner fehlt)→ missing
```

**Fehlertexte für den Start** (Katalog für ADR-0003/0007; Parameter aus `errorParams`):

| Code | Text |
|---|---|
| `LAUNCH_TIMEOUT` | „Kein Spielprozess gefunden. {Launcher} arbeitet eventuell noch.“ (lokal: „Kein Spielprozess gefunden.“) |
| `LAUNCHER_NOT_FOUND` | „{Launcher} wurde nicht gefunden. Ist er installiert?“ |
| `EXE_NOT_FOUND` | „Die Spieldatei wurde nicht gefunden: {path}“ |
| `URI_HANDLER_FAILED` | „{Launcher} konnte nicht geöffnet werden.“ |
| `SPAWN_FAILED` | „Das Spiel konnte nicht gestartet werden.“ |
| `INTERNAL` | „Beim Start ist ein interner Fehler aufgetreten.“ |
| `NOT_INSTALLED` | „Das Spiel ist nicht installiert. Installiere es über {Launcher}.“ (nur Wettlauf; die UI bietet keinen Start an) |
| `SOURCE_NOT_CONFIGURED` | „{Plattform} ist in ICHI nicht aktiv. Schalte sie unter Einstellungen › Quellen ein.“ (nur Wettlauf) |
| `FOCUS_WINDOW_FAILED` | Desktop: „Das Spielfenster konnte nicht nach vorn geholt werden. Wechsle über die Taskleiste oder mit Alt+Tab zum Spiel.“ · Fullscreen: „Das Spielfenster konnte nicht nach vorn geholt werden. Wechsle über die Taskleiste zum Spiel.“ |

- Die Codes der Adapter (`ADAPTER_UNAVAILABLE`, `SCAN_TIMEOUT`) stehen in empty-states.md §3.4.
- Die Codes für Provider und Artwork stehen in artwork-change.md §3.5 und §4.1.

- [Details] zeigt den Code und „Logs öffnen“.
- Der Toast nach einem fehlgeschlagenen Schnellstart nennt den Text plus [Details] → Game Center.

**Missing-Aktionen:** „Exe neu wählen …“ und „Erneut prüfen“ brauchen Core-Commands (RQ-F3).

### 7.2 App- und Datenzustände

- **Leer, Erststart, Einlesen, Quellenfehler, Filter leer, Spielzeit, Weiterspielen:** empty-states.md (einzige Quelle).
- **Offline:** Der Basisbetrieb ist offline (ADR-0001). Es gibt **keinen** globalen Offline-Hinweis. Netzwerkzustände kommen nur im SteamGridDB-Bereich vor (artwork-change.md §4.1).
- **Controller getrennt (Fullscreen):** Toast „Controller getrennt“, Glyphen auf Tastatur, der Fokus bleibt, ein laufender Druck wird abgebrochen (PH).
- **Fehler der Datenbank** (beim Start nicht lesbar): Vollflächige Meldung „Die Bibliothek konnte nicht geladen werden.“ [Erneut versuchen] [Logs öffnen] **[A: Recovery-Pfad nach ADR-0001/0005]**.

### 7.3 Edge Cases

| Fall | Regel |
|---|---|
| Sehr lange Titel | Karte 2 Zeilen + Ellipse; Banner `title1`/`fs.title`, max. 2 Zeilen; Fullscreen-Fokustitel 1 Zeile |
| CJK- und RTL-Titel | CJK über Fallback-Stack, Zeilenhöhe ×1,1; RTL mit `dir="auto"`, die UI bleibt LTR **[A-17]** |
| Dasselbe Spiel in Steam und Epic (E1) | zwei Karten mit Quellenbadge, nicht zusammengeführt. Die SteamGridDB-Zuordnung je Karte ist unabhängig |
| Manuelles Spiel erneut hinzugefügt | derselbe Eintrag kommt zurück, mit Spielzeit, Favorit und Artwork (Q5); Toast „wieder in deiner Bibliothek“ |
| Manuelle Exe wird später von einer Plattform gemeldet (O-16-1) | beide Einträge bleiben; Hinweis am manuellen Eintrag, der Nutzer entscheidet (sources-and-manual-games.md §5) |
| Plattform ausgeschaltet oder entfernt | ihre Spiele sind ausgeblendet, nichts wird gelöscht; erneutes Hinzufügen bringt dieselben Einträge zurück (A8) |
| Fehlende Metadaten | Zeile entfällt (§4.3) |
| Bibliothek > 2.000 Spiele | virtualisiert; Buchstaben-Index; Suche ≤ 16 ms pro Eingabe |
| Fenster 960 × 600 | Navigationsleiste kollabiert, Banner 240 px, Filter werden zu [Filter ▾] |
| Skalierung 200 % auf 1080p | Layout `compact`, vertikales Scrollen, kein Clipping |
| Ultrawide im Fullscreen | Inhalt max. 2560 × fs-scale, der Backdrop füllt die Breite |
| Handheld 1280 × 800 | fs-scale 0,75; Hinweisleiste unter 1400 px nur mit Glyphen ohne Text |
| Artwork mit falschem Verhältnis | cover-Zuschnitt; bei eigener Wahl Warnung beim Auswählen |
| Monitor beim Moduswechsel entfernt | Fallback auf den primären Monitor (ADR-0009) |

---

## 8. Accessibility und Performance

- **Kontrast:** Alle Text-Token-Paare erreichen ≥ 4,5:1 (dokumentierte Ausnahme: `text.tertiary` auf raised und overlay). UI-Grenzen ≥ 3:1. Der Fokusring ist auf jedem Hintergrund ≥ 3:1.
- **Lesbarkeit:** Desktop ≥ 12 px; Fullscreen ≥ 22 px bei 1080p und nie unter 16 physischen px.
- **Farbe** ist nie allein Träger einer Information.
- **Motion:** §5.6; nichts blinkt mit mehr als 3 Hz.
- **Haltegesten:** einstellbar und abschaltbar; keine Funktion nur per Halten (PH §6).
- **Screenreader** (Desktop, Mindestmaß):
  - Landmarks `nav`, `main`, `search`
  - Karten als `button` mit Namen „Titel, Quelle, Status“
  - `aria-live=polite` für Einlesen, Start und Statuswechsel
  - Fullscreen ohne Screenreader-Optimierung **[A-18]**
- **Hoher Kontrast:** `forced-colors` respektiert; die native Titelleiste übernimmt das System.
- **Ziele:** Desktop ≥ 32 × 32 px; Fullscreen-Fokusziele ≥ 64 × 64 px bei 1080p.
- **Performance:**
  - Thumbs `w300` im Raster.
  - Höchstens 2 decodierte Backdrops.
  - `will-change` nur während einer Animation.
  - Fonts lokal mit `font-display: block` ≤ 100 ms.
  - Blur nur nach §5.6 Regel 2.

---

## 9. Akzeptanzkriterien (Grundkonzept)

Die Kriterien der Teilspezifikationen gelten zusätzlich:
- AK-PH1–PH20 (interaction-press-hold.md)
- AK-ES1–ES12 (empty-states.md)
- AK-AW1–AW10 und AK-SG1–SG11 (artwork-change.md)
- AK-TB1, TB2, TB5, TB6 (titlebar.md, Variante B)
- AK-TC1–TC8 (§4.7), AK-TC9–TC17 (§4.7.1, nicht T1)

**Visuelles:**
- **AK-V1:** Keine Hex- oder RGB-Literale außerhalb der Token-Datei.
- **AK-V2:** Höchstens ein `primary`-Button pro Screen.
- **AK-V3:** 一 erscheint nur in den vier Rollen aus §2.2.
- **AK-V4:** Ohne Netzwerk kein Font-Request; Inter wird gerendert.
- **AK-V5:** Mit einer Test-Bibliothek zu 100 % ohne Artwork: keine leere Fläche und kein Broken-Image. Benachbarte Fallback-Cover sind unterscheidbar, und alle Titel sind lesbar.

**Desktop:**
- **AK-D1:** Ctrl+K fokussiert die Suche. Bei 2.000 Spielen dauert eine Eingabe ≤ 16 ms.
- **AK-D2:** „Steam ODER Epic“ UND „Favorit“ liefert die exakte Menge; der Zähler zeigt „n von N“. Bei nur einer Quelle mit Spielen gibt es keine Quellenchips.
- **AK-D3:** Keine Faktenzeile mit „—“ oder „Unbekannt“. Keine Flächen für Beschreibung, Entwickler oder Größe.
- **AK-D4:** Lange Titel: 2 Zeilen + Ellipse, Tooltip mit vollständigem Titel.
- **AK-D5:** Jeder Desktop-Screen ist mit Tastatur vollständig bedienbar.
- **AK-D6:** Bei 960 × 600 kein horizontales Scrollen und kein abgeschnittenes Control.
- **AK-D7:** Bei Skalierung 100–200 % kein abgeschnittener Text.
- **AK-D8:** In den Einstellungen fehlen „Mit Windows starten“ und „minimieren“. Der Startmodus steht standardmäßig auf Desktop.
- **AK-D9:** Es gibt keine Menüeinträge „Im Launcher öffnen“ und „Spiel beenden“.

**Fullscreen und Controller:**
- **AK-F1:** Immer genau ein sichtbarer Fokus.
- **AK-F2:** Alle Fullscreen-Flows sind ausschließlich mit Controller ausführbar.
- **AK-F3:** Start des zuletzt gespielten Spiels mit ≤ 2 `confirm` oder 1 Halten.
- **AK-F4:** `back` aus dem Game Center stellt den Fokus auf das Ausgangs-Cover wieder her, inklusive Scroll.
- **AK-F5:** `back` an der Wurzel beendet ICHI nie direkt; Default des Dialogs ist „Weiter in ICHI“.
- **AK-F6:** Kein D-Pad-Wrap; LB/RB zyklisch.
- **AK-F7:** 5 s gehaltenes D-Pad im Raster mit 2.000 Spielen inklusive Blur-Backdrop: ≥ 55 fps im Mittel, kein Frame > 50 ms **[A-12]**.
- **AK-F8:** Mindestgrößen des Texts bei 1080p, 4K und 800p eingehalten.
- **AK-F9:** Glyphen wechseln ≤ 1 Frame nach einem Wechsel des Gerätetyps.
- **AK-F10:** Alle interaktiven Elemente innerhalb der sicheren Ränder.

**Zustände:**
- **AK-S1:** Jeder Status aus §7.1 hat das spezifizierte Label und ist in Graustufen unterscheidbar. `notInstalled` zeigt „Nicht installiert“ und bietet keinen Start an, auch nicht per Doppelklick, Ctrl+Enter oder Halten.
- **AK-S2:** Ohne Internet funktioniert ICHI vollständig. Ausnahme ist nur der SteamGridDB-Bereich, der seinen eigenen Status zeigt.
- **AK-S3:** Startfehler zeigen den Katalogtext, der Code steht nur unter „Details“.
- **AK-S4:** Ein extern gestartetes Spiel zeigt `running` ≤ 2 Poll-Intervalle nach dem Start (ADR-0007, 3 s).

**Accessibility:**
- **AK-A1:** Alle verwendeten Kombinationen aus Text und Fläche erreichen ≥ 4,5:1 (dokumentierte Ausnahmen ≥ 3:1).
- **AK-A2:** Bei „Animationseffekte: aus“ gibt es keine Positions- oder Skalierungsanimation.
- **AK-A3:** `transition`/`animation` nur auf `transform` und `opacity`; `filter` nur statisch nach §5.6.

---

## 10. Übergabe an die Entwicklung

### 10.1 Komponenten und Daten

| Komponente | Daten (ADR-Bezug) |
|---|---|
| GameCard / GameGrid | `gameId`, `displayTitle`, `sortTitle`, `platform`, `status`, `favorite`, `hidden`, `addedAt`, `lastPlayedAt?`, `playtimeMinutes?` (ADR-0004); Cover `{url, w300Url, width, height, dominantColor, hasAlpha, source}` (ADR-0010) |
| Spieldetails / Game Center | zusätzlich Banner, Logo, Icon wie Cover; `installPath`; `runningSince?`, `errorCode?`, `errorParams?` (ADR-0007); `author?` je Artwork (ADR-0014) |
| PlayButton | `status`, `errorCode?`, `errorParams?`, `runningSince?` |
| SourceStatusRow | Adapter-Status (ADR-0006) + RQ-ES1/ES4/ES5 |
| ArtworkDialog | artwork-change.md §7 |
| ButtonHintBar | Modalität (Frontend), `input_device.family` (ADR-0008) |
| AppShell | Modus, `reducedMotion`, `fsScale`, Startmodus (D4) |
| Bibliothek (Filter) | `GameDto.isTechnical` (ADR-0004); Einstellung `show_technical_components` (§4.7) |
| Halte-Feedback | `input_action` mit `hold`/`cancel`, `holdMs` aus `input_config_get` (ADR-0008) |

### 10.2 Reihenfolge [Vorschlag]

1. Tokens, Inter, FocusRing, Button, ProgressLine
2. GameCard inklusive Fallback-Cover, virtualisiertes GameGrid
3. Desktop-Bibliothek (Suche, Filter, Sortierung mit Gruppentrenner), Spieldetails, Leerzustände
4. Fokusmanager mit Druck/Halten (PH), sobald die Input-Engine nach S1 steht
5. Fullscreen-Home, Bibliothek, Game Center, Quick-Menü, Verlassen-Dialog
6. Artwork ändern (Datei), danach SteamGridDB (abhängig von ADR-0014)

**Design QA** nach jedem Schritt mit §9:
- Screenshots bei 960 × 600, 1920 × 1080 (100 % und 150 %), 1280 × 800 und 3840 × 2160.
- Test-Bibliothek ≥ 500 Titel aus mehreren Plattformen und manuellen Spielen, davon ≥ 30 % ohne Artwork und ≥ 20 % nicht installiert, mit langen und CJK-Titeln.
- Zusätzlich ein Lauf mit **100 % Fallback**.
- Ein Lauf ganz ohne hinzugefügte Plattform (keine Warnung, AK-SM1).

---

## 11. Anforderungen an Architect und Core

**Stand der Anforderungen aus dem Kickoff:**

| Bereich | Stand |
|---|---|
| Semantische Aktionen, Phasen inklusive `hold`/`cancel`, `t`, Gerätefamilie, Konfiguration, Gating | **erfüllt** durch ADR-0008 (S1 offen) |
| Stabile `gameId`, `null` statt leerer Werte, Status-Enum mit Push | **erfüllt** durch ADR-0004/0007 |
| Artwork-Pipeline (Cache, `w300`, Maße, `dominantColor`, `hasAlpha`, Bild-URLs des Core nach dem Schema ichi-img) | **erfüllt** durch ADR-0010. Ein vorgerechneter Blur entfällt (CSS-Blur, §5.6) |
| Launch-Events, Moduswechsel ohne Zustandsverlust, Monitorwahl, Vordergrund best effort | **erfüllt** durch ADR-0007/0009 (S2/S3 offen) |
| Plattform-Spielzeit | **wieder da** (ADR-0004/0015, P4): Plattformwert vor ICHI-Spielzeit, nie addiert, jede Anzeige nennt ihre Quelle (empty-states.md §4) |

**Neue Anforderungen:**

| # | Anforderung | Quelle |
|---|---|---|
| RQ-F1 | `sort_title`-Normalisierung auch für die Suche nutzbar | §4.2 · **Umsetzung** (Empfehlung des Architekten: im Frontend aus `library_list`) |
| RQ-F2 | ~~„lokales Spiel hinzufügen/entfernen“~~ → **erfüllt** durch ADR-0016 (`local_game_*`); Ergänzungen RQ-SM1–SM5 | F5 · sources-and-manual-games.md §8 |
| RQ-F3 | `missing`: lokal „Exe neu wählen“ (aktualisiert `launch_exe`), „Erneut prüfen“ (Scan der Quelle) | §7.1 · Umsetzung nach ADR-0004/0006 |
| RQ-F4 | „Installationsordner öffnen“ und „Logs öffnen“ über den Core-Opener | §4.3/§4.4 · **ADR-0011** (nur Ordner, über Kennungen) |
| RQ-F5 | „Zum Spiel wechseln“ ohne Foreground-Umgehung | §7.1 · **ADR-0007** `game_focus_window`, `FOCUS_WINDOW_FAILED` (Erfolgsquote S2) |
| RQ-TC1 | `GameDto.isTechnical` in `library_list`/`game_get` (laut ADR-0004 vorgesehen). Empfehlung: Alle Einträge werden geliefert, die UI filtert, damit der Suchhinweis ohne zusätzlichen Request geht | §4.7 |
| RQ-TC2 | Anzahl technischer Einträge pro Quelle (für Einstellungen › Quellen und „Derzeit ausgeblendet“), falls nicht aus RQ-TC1 ableitbar | §4.7 |
| RQ-TC3 | ~~Klärung Sessions und `launch_spec`~~ → **entschieden** (O-TC2): kein `launch_spec`, `game_launch` lehnt mit `LAUNCH_NOT_SUPPORTED` ab, keine Sessions; maßgeblich ist die **wirksame** Einstufung (RQ-TC4) | §4.7, O-TC2 |
| RQ-TC4 | Manuelle Einstufung (O-TC3, nicht T1): dauerhaftes Feld je Eintrag, das der Scan nie überschreibt (ADR-0004 nennt `classification_override`); `GameDto` liefert die wirksame Einstufung (`isTechnical`), die Herkunft (automatisch/manuell) und die automatische Einstufung (für „Zurück zur automatischen Einstufung ({Ergebnis})“). Command zum Setzen auf Spiel/technisch/automatisch mit Push an die UI; Ablehnung während `launching`/`running` | §4.7.1 |
| RQ-TC5 | Bei der Umstufung bleiben erfasste Sessions und Spielzeit sowie das Favoriten-Kennzeichen erhalten (nur nicht angezeigt). Sessions entstehen nur, solange die wirksame Einstufung „Spiel“ ist | §4.7.1 |
| RQ-TC6 | O-TC4: weitere automatische Merkmale nur explizit und bekannt (z. B. dokumentierte Typ-Felder einer Quelle); Namensmuster entfallen. Die UI braucht dafür nichts Neues | §4.7, ADR-0004 |
| RQ-ES1–ES6 | Leerzustände | empty-states.md §7 (Stand dort) |
| RQ-AW1–AW9 | Artwork-Dialog und SteamGridDB | artwork-change.md §7 (Stand dort) |

---

## 12. MVP-Umfang [Vorschlag, Produktentscheidung]

| Bereich | Muss | Soll | Nicht im MVP |
|---|---|---|---|
| Desktop | Shell mit nativer Titelleiste und Logo-Zeile · Einstellung „Technische Komponenten anzeigen“ (§4.7) · Einstufung manuell korrigieren (§4.7.1, nicht T1) · Bibliothek (Raster, Suche, Filter Quelle/Favoriten, Sortierung) · Spieldetails mit allen Status · Einstellungen (Allgemein, Quellen, Darstellung, Controller & Fullscreen, Über) · Leerzustände · Quellenverwaltung · manuelle Spiele hinzufügen/bearbeiten/entfernen (ADR-0016) · nicht installierte Spiele (E2 neu) | Listenansicht · Weiterspielen-Leiste · Covergrößen · Ausgeblendete · **Artwork ändern (Datei, D1)** · **SteamGridDB manuell (Einstellungen + Auswahl)** | automatisches Artwork aus SteamGridDB für Plattformspiele · Sammlungen/Tags · Statistik · Store/Feed · Social · Achievements · Light Theme · wählbare Akzentfarbe · „Im Launcher öffnen“ · „Spiel beenden“ · Tray/Autostart · eigene Titelleiste (Option nach dem MVP, titlebar.md) |
| Fullscreen | Home · Bibliothek · Game Center · Filter-Sheet · Quick-Menü mit Minimal-Einstellungen · Verlassen-Dialog · Hinweisleiste · Fokusmanager · Druck/Halten | Favoriten-Shelf · Buchstaben-Index · Detail-Sheet (`view`) · Vibration | Textsuche · Artwork-Verwaltung · Video · Sound · Overlay im Spiel |

---

## 13. Annahmen und offene Punkte

### 13.1 Annahmen (aktiv)

| # | Annahme |
|---|---|
| A-2 | Arbeitsbegriffe §3.1 bis zur TERMINOLOGY |
| A-5 | Mindestfenster 960 × 600 |
| A-9 | Kein Overscan-Ausgleich |
| A-11 | CJK-Systemschriften sind auf Windows 11 vorinstalliert (auch N-Editionen prüfen) |
| A-12 | Referenz-Hardware iGPU Iris Xe / Radeon 780M bei 1080p; Handheld 800p |
| A-13 | Tastatur-Ersatz für `menu` im Fullscreen: F1 oder Tab |
| A-17 | Sprache Deutsch/Englisch, LTR |
| A-18 | Kein Screenreader im Fullscreen (MVP) |
| A-ES1–ES4 | siehe empty-states.md |
| A-AW1 | Namensnennung bei SteamGridDB ist nötig (vorsorglich immer gezeigt) |

### 13.2 Aufgelöst seit dem Kickoff

| Früher | Aufgelöst durch |
|---|---|
| A-3 Launcher-Erkennung | ADR-0006 (`detect`); Einlesen nach Bestätigung bleibt O-ES1 |
| A-4 minimieren | D2 (gestrichen) |
| A-6 frameless | ADR-0009 + titlebar.md |
| A-7 alternative Titel | entfallen (nur `display_title`, ADR-0004) |
| A-8 Monitorwahl | ADR-0009 |
| A-10 keine Textsuche im Fullscreen | ADR-0008 (`Search` gestrichen) |
| A-14 Zustandsmodell | ADR-0007 |
| A-1 Plattformlogos | PO 2026-12-10: Textlabels (O-SM3) |
| A-15 Installieren über Launcher | E7 neu: kein Installieren über ICHI |
| A-16 Timeout 90 s | ADR-0007 |
| O-1 Textsuche Fullscreen | ADR-0008 |
| O-2 nicht installierte Spiele | E2 neu (P1, 2026-12-10): werden angezeigt |
| O-12 „Lokales Spiel hinzufügen“ | ADR-0016 + sources-and-manual-games.md |
| O-15 Fallback ohne R2 | gegenstandslos (E7 neu, R1/R2 entfallen) |
| O-ES1 Einlesen nach Bestätigung | ADR-0016: Einlesen nur nach [Hinzufügen] je Plattform |
| O-NI1 nicht installierte Spiele im Fullscreen | PO 2026-12-10: nur in der Fullscreen-Bibliothek, nicht in der Home-Shelf „Alle Spiele“ |
| O-NI2 Weiterspielen | PO 2026-12-10: nicht installierte Spiele erscheinen nicht in „Weiterspielen“ |
| O-SM2 „Beide behalten“, O-SM3 Logos | PO 2026-12-10: dauerhaft; Textlabels, keine Herstellerlogos |
| O-3 Artwork-Quelle | E6 präzisiert + ADR-0010/0014 |
| O-4 Spiel beenden | ADR-0001 (kein Kill-Pfad) |
| O-6 Duplikate zusammenführen | E1 |
| O-7 Haltegesten / O-8 Back-Regeln | E8 |
| O-10 Zinnober trotz `danger`-Nähe | CD-Entscheidung, kein Einspruch |
| O-11 „Zum Spiel wechseln“ | ADR-0007 (`game_focus_window`, Fallback `FOCUS_WINDOW_FAILED`) |
| O-13 Ordner und Logs öffnen | ADR-0011 (Opener im Core, nur Ordner) |
| O-AW1 Staging, O-AW2 eine manuelle Auswahl | ADR-0010/0014 (artwork-change.md §8) |
| Titelleiste (A-6, ADR-0009) | Projektverantwortlicher 2026-12-08: native Titelleiste (B) im MVP |
| Umgang mit Redistributables und Werkzeugen | Projektverantwortlicher 2026-12-08: standardmäßig ausgeblendet, Einstellung zum Einblenden (§4.7) |
| O-TC1 Fullscreen | PV 2026-12-08: technische Komponenten im Fullscreen grundsätzlich ausgeblendet |
| O-TC2 Start | PV 2026-12-08: kein Start über ICHI, keine Sessions, keine Spielzeit |
| O-TC3 Korrektur | PV 2026-12-08: manuelle Einstufung in beide Richtungen, dauerhaft, vom Scan nie überschrieben; im MVP, nicht T1 (§4.7.1). Abweichend von der früheren CD-Empfehlung „nicht im MVP“ |
| O-TC4 Kriterien | PV 2026-12-08: automatische Einstufung nur nach expliziten, bekannten Merkmalen und IDs; keine Namensmuster |

### 13.3 Offene Punkte

| # | Frage | Empfehlung | Wer |
|---|---|---|---|
| O-5 | Desktop-Startbereich = Bibliothek (kein Home-Dashboard)? | ja | Produkt |
| O-9 | Light Theme, wählbare Akzentfarbe | nach dem MVP | Produkt |
| O-14 | Zielplattform Windows 10 ja/nein (Titelleisten-Farben, Schriften) | nur Windows 11 | Produkt |
| O-SM1 | Kontoanbindung: account-connection.md (Entwurf 2026-12-10; gebraucht erst ab Schritt 6/7, O-SM4) | | CD |
| O-TC5 | Automatisches Aufheben einer manuellen Wahl, die der automatischen gleicht (§4.7.1). Die Sperre während `launching`/`running` ist entschieden (PO 2026-12-09, launch-states.md §6) | so umsetzen | CD + Architect |
| O-ES1–ES3 | siehe empty-states.md | | |
| O-AW3–AW4 | siehe artwork-change.md (rechtliche Formulierung, maximale Dateigröße) | | |

---

## 14. Änderungen gegenüber dem Kickoff-Konzept

**Entfernt oder überholt:**
- **Quelle Xbox/Microsoft Store** (E3; GOG, Ubisoft, Battle.net und EA sind seit 2026-12-10 wieder Teil von E3).
- **„Installieren“-Button, gedimmte Karten, Einstellung „Nicht installierte anzeigen“, Shelf „Installiert“** (E7 neu: keine Installation über ICHI; stattdessen Status „Nicht installiert“ und Filter „Installiert“, E2 neu).
- **Hinweise auf nicht gefundene, nicht hinzugefügte Launcher** (ADR-0016, A1).
- **„Mit Windows starten“** (E4) und **„beim Spielstart minimieren“** (D2).
- **Spielzeit nur aus ICHI-Sessions** (Stand 2026-12-08): seit 2026-12-10 ersetzt durch Plattformwert vor ICHI-Spielzeit (ADR-0015, P4; empty-states.md §4). Die Sortierregel „ausblenden bei < 10 % Daten“ ist ersetzt durch Gruppentrenner und Hinweis.
- **Metadaten:** Beschreibung, Entwickler, Installationsgröße und alternative Titel (im MVP nur der Titel, ADR-0004).
- **Artwork-Typen `backdrop` und `wide`:** ersetzt durch die Backdrop-Kaskade bzw. Cover-Karten in der Weiterspielen-Leiste. Der vorgerechnete Blur ist ersetzt durch statischen CSS-Blur (ADR-0010).
- **Offline-Hinweise zum Artwork und das Offline-Symbol in der Topbar:** Der Basisbetrieb ist offline.
- **Menüeinträge** „Im Launcher öffnen“ (ADR-0013 #8) und „Spiel beenden“ (ADR-0001).
- **`quickLaunch` als eigene Aktion** und „`confirm` immer bei `down`“: ersetzt durch PH bzw. ADR-0008.
- **Fehlertext „Installation über Steam“ und das Timeout als Annahme:** ersetzt durch den Fehlerkatalog (§7.1).
- **Abschnitt „Anforderungen an die Architektur“** als offene Liste: jetzt Statustabelle (§11).

**Neu:**
- Bezüge auf E1–E8, D1–D4 und die ADRs
- Fehlertext-Katalog für den Start
- Backdrop-Kaskade und Fallback-Icon
- Fallback-Cover als Regelfall
- Quellenverwaltung und manuelle Spiele mit SteamGridDB-Identifikation (ADR-0016, sources-and-manual-games.md); Quelle „Lokal“ heißt in der UI „Manuell“
- Nicht installierte Spiele: Status, Filter, Texte (E2 neu)
- Einstellungen Startmodus, Haltegesten, Tastenverzögerung, Vibration und Artwork
- Minimal-Einstellungen im Fullscreen
- Verweise auf die vier Teilspezifikationen
- Native Windows-Titelleiste (fest dunkles Theme, keine eigene Captionfarbe) mit Logo-Zeile als MVP-Shell. Eigene Titelleiste, Schließen-Hover `#C42B1C` und Caption-Glyphen Segoe Fluent Icons gelten nur noch für die Option nach dem MVP (titlebar.md)
- Technische Komponenten (§4.7) mit Einstellung, Zähler- und Suchregeln sowie AK-TC1–TC8; O-TC1–TC4 entschieden (PV 2026-12-08)
- Manuelle Einstufung in beide Richtungen (§4.7.1) mit AK-TC9–TC17
