# ICHI – Creative Foundation (Kickoff)

**Rolle:** Creative Director · **Stand:** 2026-12-08 · **Status:** Konzeptvorschlag, nicht implementiert
**Grundlage:** Rollenprofil 02, Kickoff-Auftrag `task_1fb5099aa2fb`. Es gibt noch kein PRD, keine TERMINOLOGY und keine ADRs. Fehlende Vorgaben sind als **[A-n] Annahme** markiert und in §13 gesammelt. Produktweite Grundsätze sind als **[Vorschlag]** markiert.

Alle Farbkontraste in §5.1 sind nach WCAG 2.x berechnet, nicht geschätzt.

---

## 0. Kurzfassung

- **Leitidee „Der Horizont“:** 一 ist ein einzelner waagerechter Strich. ICHI nutzt ihn als *funktionales* Zeichen und nicht als Dekoration. Er markiert die Auswahl, er zeigt Fortschritt („ein Strich zieht sich durch“), und im Fullscreen bildet er die Horizontlinie, auf der die Spiele stehen.
- **Rahmen statt Bühne:** Die UI ist ruhig, fast farblos und warm-dunkel. Die Farbe kommt aus dem Artwork der Spiele. Die einzige Markenfarbe ist **Shu-Zinnober** (`#F0603A`), und sie bleibt der Primäraktion und der Markierung des aktiven Elements vorbehalten.
- **Zwei Kompositionen mit einer Sprache:**
  - Desktop ist dicht, maus- und tastaturorientiert und verwaltend.
  - Fullscreen ist eine Szene auf der Horizontlinie, controller-first und für 10 Fuß Abstand gebaut.
  - Beide teilen dieselben Tokens; Fullscreen fügt eine eigene Skalenstufe hinzu.
- **Eine Schriftfamilie:** Inter (SIL OFL 1.1, lokal gebündelt) mit Optical-Size-Achse. CJK-Titel laufen über die mitgelieferten Windows-11-Systemschriften.
- **Controller:** Die UI kennt nur semantische Aktionen (`confirm`, `back`, `context`, `filter`, `tabPrev/Next` …). Es gibt genau einen Fokus. Die Fokuswiederherstellung läuft über stabile IDs, und an der Wurzel beendet `back` den Modus nie ohne Rückfrage.

---

## 1. Designziel

| | Desktop | Fullscreen |
|---|---|---|
| **Nutzerproblem** | „Meine Spiele liegen in 4–6 Launchern verstreut. Ich will sie an *einem* Ort finden, ordnen, verwalten und starten.“ | „Ich sitze auf dem Sofa oder halte ein Handheld. Ich will mit dem Controller in Sekunden etwas starten, ohne zu Maus oder Tastatur zu greifen.“ |
| **Primärgerät** | Maus und Tastatur | Gamepad (Tastatur als Ersatz, Maus geduldet) |
| **Primäraufgabe** | Suchen, filtern, Details prüfen, Quellen konfigurieren | Weiterspielen, stöbern, starten |
| **Informationsdichte** | hoch, aber gegliedert | niedrig, mit einem Fokusobjekt pro Moment |
| **Betrachtungsabstand** | 50–70 cm | 2,5–3 m (TV) oder 30–40 cm (Handheld) |

**Erfolgskriterium (Designebene):**
- Von der Fullscreen-Home zum Start des zuletzt gespielten Spiels braucht es höchstens **2 Eingaben** (`confirm` auf der Kachel und `confirm` auf „Spielen“, oder direkt Schnellstart, siehe §6.6).
- Im Desktop findet man jedes Spiel einer Bibliothek mit 2.000 Titeln mit höchstens **4 Tastenanschlägen** nach `Ctrl+K`.

---

## 2. Leitidee, Markenidentität und Art Direction

### 2.1 Markencharakter

| ICHI ist … | … und darum nicht |
|---|---|
| **ruhig**: der Rahmen um die Spiele | laut, neon, RGB, „Gamer-Ästhetik“ |
| **präzise**: klare Raster, exakte Kanten, tabellarische Zahlen | verspielt, verschnörkelt, unklar |
| **cineastisch**: großes Artwork, Licht aus dem Bild, langsame Überblendungen | statisch-bürokratisch wie ein Admin-Dashboard |
| **ehrlich**: zeigt nur, was existiert und funktioniert | ein Shop, der Inhalte verkaufen will |
| **eins**: ein Ort, eine Aktion, ein Fokus | ein Launcher von vielen mit eigenem Feed, Freunden und Werbung |

**Tonalität der Texte:** kurz, im Aktiv, ohne Ausrufezeichen und ohne Emoji. Beispiele: „Spielen“, „Startet …“, „Läuft seit 12 min“, „Steam ist nicht erreichbar. Lokale Spiele bleiben startbar.“

### 2.2 Die Rolle des Zeichens 一

一 („eins“) ist ein einzelner waagerechter Strich. Er wird **ausschließlich funktional** eingesetzt, in vier festen Rollen:

| # | Rolle | Ort | Form |
|---|---|---|---|
| 1 | **Signet** | App-Icon, Titelleiste, Splash | Balken im Verhältnis 8:1. Linkes Ende rechtwinklig, rechtes Ende um 15 % verjüngt (eine Andeutung des Pinselabsetzens, aber geometrisch gezeichnet) |
| 2 | **Auswahlmarke** | aktives Navigationselement, aktiver Tab, ausgewählter Filterchip | Strich von 2 px (Desktop) bzw. 4 px (Fullscreen) in `accent` |
| 3 | **Fortschritt** | Laden, „Startet …“, Import | Strich, der von links nach rechts läuft. Indeterminiert läuft ein Segment durch; mit reduzierter Bewegung pulsiert stattdessen die Deckkraft (siehe §5.6) |
| 4 | **Horizont** | Fullscreen-Home | Die Coverleiste steht auf einer 1 px feinen Linie bei 62 % der Bildhöhe. Es ist die einzige „Szenen“-Linie im Produkt |

**Regeln:**
- Pro Bildschirm gibt es **höchstens eine** Auswahlmarke je Navigationsebene.
- 一 erscheint nie als Muster, Wasserzeichen, Hintergrundtextur oder Kalligrafie-Pinselstrich.
- Der Glyph 一 als *Schriftzeichen* erscheint nur im „Über“-Dialog („ICHI · 一 · eins“). Das Signet ist immer ein Vektor und kommt nie aus einer Schrift.
- Japanisches Ornament ist ausgeschlossen: keine Kirschblüten, keine Torii, keine Pinselschriften und keine Hanko-Siegel.

**Wortmarke:** „ICHI“ in Inter Display Semibold mit Tracking +0,06 em. Links davon steht das Signet im Abstand von 0,5 cap-height, mit der Signetunterkante auf der x-Höhen-Mitte.

**App-Icon:** Signet in `accent` auf einer Fläche in `bg.canvas` mit Windows-11-Eckradius. Unter 24 px wird das Signet auf 6:1 verbreitert, damit es nicht zur Linie zerfällt.

### 2.3 Bildsprache

- **Artwork ist der Inhalt.** Die UI-Fläche bleibt neutral. Farbe im Interface kommt aus dem Spiel, als Hintergrund-Artwork und als Dominanzfarbe für Platzhalter.
- **Licht von hinten:** Hero-Artwork wird nie überblendet oder getönt, sondern nur mit einem *Scrim* von `bg.canvas` (unten und links, Verlauf von 0 auf 92 %) lesbar gemacht. Der Textkontrast wird gegen das Scrim-Ende gemessen und nicht gegen das Bild.
- **Kein Live-Blur.** Wenn ein unscharfer Hintergrund gewünscht ist, berechnet der Core ihn vorab (siehe §11.2).
- **Ikonografie:** Lucide (ISC-Lizenz, lokal gebündelt), 1,5 px Strich bei 20 px bzw. 2 px bei 32 px im Fullscreen, mit runden Enden. Plattformlogos sind die einzigen Glyphen, die nicht von Lucide stammen. **[A-1]** Ob Herstellerlogos rechtlich genutzt werden dürfen, ist ungeklärt; der Fallback ist ein Textlabel („Steam“, „Epic“, „GOG“ …) im Plattform-Badge.
- **Keine Stock-Illustrationen und keine Maskottchen.** Leerzustände arbeiten mit Typografie und dem Horizont-Strich.

### 2.4 Was ICHI ausdrücklich nicht ist

1. **Kein Steam-Klon:**
   - kein Store, kein Community-Feed, keine Freundesliste im MVP
   - keine Blau-Grün-Palette
   - keine Kapsel-Banner-Wand als Startseite
   - kein „Big Picture“-Raster mit fünf gleichwertigen Zeilen
2. **Kein Admin-Dashboard:**
   - keine KPI-Kacheln und keine Datentabelle als Standardansicht
   - keine Sidebar mit zwölf gleichrangigen Einträgen
3. **Keine Gamer-RGB-Ästhetik:** keine Neon-Glows, keine Verläufe als Dekoration, keine schräg angeschnittenen „Aggro“-Formen.
4. **Kein Glas-Interface:** `backdrop-filter` nur auf maximal einem statischen Overlay gleichzeitig (siehe §8).

---

## 3. Informationsarchitektur und User Flows

### 3.1 Begriffe

**[A-2]** Bis eine TERMINOLOGY existiert, gelten diese Arbeitsbegriffe:

| Begriff | Bedeutung |
|---|---|
| **Spiel** (Game) | ein Eintrag in der Bibliothek, eindeutig pro Quelle |
| **Quelle** (Source) | eine Plattform oder ein Launcher, aus dem Spiele importiert werden (Steam, Epic, GOG, Xbox/Microsoft Store, EA, Ubisoft, Battle.net, manuell) |
| **Bibliothek** | die Menge aller Spiele aller Quellen |
| **Game Center** | Detail- und Startansicht eines Spiels (Desktop: „Spieldetails“; Fullscreen: Vollbild-Szene) |
| **Modus** | Desktop oder Fullscreen |

### 3.2 Desktop-IA

```
ICHI (Desktop)
├── Bibliothek ................ Startbereich [Vorschlag: kein separates „Home“-Dashboard]
│   ├── Weiterspielen-Leiste .. (max. 1 Zeile, nur wenn Daten zu „zuletzt gespielt“ existieren)
│   ├── Raster / Liste
│   ├── Suche (Ctrl+K, „/“)
│   ├── Filter: Quelle · Status (installiert/nicht installiert) · Favoriten
│   └── Sortierung: Name · Zuletzt gespielt · Hinzugefügt · Spielzeit*
│       └── Spieldetails (Game Center Desktop)
├── Favoriten ................. gespeicherter Filter, kein eigener Datentyp
├── Quellen ................... Status je Plattform, Import, Fehler  (Shortcut in Settings › Quellen)
├── Einstellungen
│   ├── Allgemein · Quellen · Darstellung · Controller & Fullscreen · Über
└── [Fullscreen starten]  ..... fester Eintrag unten in der Leiste, F11
```
`*` Spielzeit nur, wenn die Quelle sie liefert. Sonst wird die Sortieroption ausgeblendet und nicht leer angezeigt.

### 3.3 Fullscreen-IA

```
ICHI (Fullscreen)
├── Home (Horizont)  ─────── Tab 1
│   ├── Shelf „Weiterspielen“ (zuletzt gespielt, max. 12)
│   ├── Shelf „Installiert“
│   └── Shelf „Favoriten“ (nur wenn ≥1)
├── Bibliothek (Raster) ──── Tab 2
│   └── Filter-Sheet (Y)
├── Game Center  ←── von jedem Cover via confirm
│   └── Kontextmenü (X)
├── Quick-Menü (Menu/Start) – überall erreichbar
│   ├── Zum Desktop · Einstellungen (Minimal) · ICHI beenden
└── Verlassen-Dialog (back an der Wurzel)
```
**[Vorschlag]** Fullscreen hat **zwei** Tabs (Home, Bibliothek). Die Einstellungen liegen im Quick-Menü und nicht in einem dritten Tab, weil sie selten gebraucht werden.

### 3.4 Kern-Flows

**F1 – Erststart (Desktop):**

```
Start → Leere Bibliothek (Onboarding-Zustand)
      → „Quellen hinzufügen“ → Liste erkannter Launcher (auto-detect) [A-3]
      → Auswahl bestätigen → Import läuft (Fortschrittsstrich, Zähler)
      → Bibliothek gefüllt; fehlendes Artwork lädt progressiv nach
```

**F2 – Spiel starten (Fullscreen):**

```
Home ─confirm(Cover)→ Game Center [Fokus: „Spielen“]
     ─confirm→ Zustand „Startet …“ (Strich läuft; back bricht nicht ab, s. §7.2)
     → Spiel im Vordergrund; ICHI pausiert Input [A-4]
     → Spiel beendet → ICHI im Vordergrund, Game Center, Fokus „Spielen“, Hinweis „Gespielt: 43 min“
```

**F3 – Suchen (Desktop):**

```
Ctrl+K / „/“ → Suchfeld fokussiert → tippen (Treffer live, 1 Frame Debounce bei ≤2.000 Einträgen)
→ ↓ in Ergebnisse → Enter öffnet Spieldetails / Ctrl+Enter startet direkt
→ Esc: 1× leert die Eingabe, 2× verlässt das Feld und stellt den vorherigen Fokus wieder her
```

**F4 – Moduswechsel:**

```
Desktop [Fullscreen starten | F11 | Controller-Taste „Menu“ ≥ 600 ms halten]*
  → Fullscreen-Home, Fokus auf „Weiterspielen“[0]
Fullscreen Quick-Menü › „Zum Desktop“
  → Desktop, an der zuletzt besuchten Route und Scrollposition
```
`*` Das Halten ist **[Vorschlag]** und nur aktiv, wenn ein Controller verbunden ist. Es ist abschaltbar.

---

## 4. Layout und Komponenten

### 4.1 Desktop-Raster und Fenstergrößen

| Breakpoint | Fensterbreite | Navigationsleiste | Bibliotheksraster | Spieldetails |
|---|---|---|---|---|
| `compact` | 960–1199 px | nur Icons, 64 px | Coverbreite min. 152 px | einspaltig, Info unter dem Hero |
| `regular` | 1200–1679 px | 232 px mit Labels | min. 168 px | Hero + 2 Spalten (Inhalt 2/3, Fakten 1/3) |
| `wide` | ≥ 1680 px | 232 px | min. 184 px, Inhalt max. 1600 px zentriert | wie `regular`, mehr Luft |

- Mindestfenstergröße: **960 × 600 px** (bezogen auf 100 % Skalierung). **[A-5]**
- Inhaltsrand: 32 px (`regular`/`wide`), 24 px (`compact`). Rasterabstand: 24 px horizontal, 32 px vertikal (Platz für den Titel unter dem Cover).
- Das Raster nutzt `grid-template-columns: repeat(auto-fill, minmax(var(--cover-min), 1fr))`. Die Covergröße stellt der Nutzer über die Stufen S, M und L ein (Größenregler in der Toolbar), mit M als Standard.
- Windows-Skalierung 100–200 % wird über CSS-px und die WebView2-DPI-Skalierung abgebildet, ohne eigene Logik.

**Desktop-Shell:**

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ ▬ ICHI                                              ─   ☐   ✕   (Titelleiste) │
├────────────┬─────────────────────────────────────────────────────────────────┤
│  ▬ ICHI    │  Bibliothek                         [🔍 Suchen …   Ctrl K]       │
│            │  ─────────────────────────────────────────────────────────────── │
│ ▬ Bibliothek│ [Alle ▬] [Steam] [Epic] [GOG] [Installiert] [★]   Sort: Zuletzt ▾ │
│   Favoriten│                                              ▦ ≡   S M L         │
│   Quellen ⚠│  Weiterspielen                                                   │
│            │  ┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐                                │
│            │  │     │ │     │ │     │ │     │   (16:9 Kacheln, 1 Zeile)      │
│            │  └─────┘ └─────┘ └─────┘ └─────┘                                │
│            │  Alle Spiele · 412                                               │
│            │  ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐                      │
│            │  │2:3│ │   │ │   │ │   │ │   │ │   │ │   │                      │
│            │  └───┘ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘                      │
│            │  Titel   Titel …                                                 │
│            │  Steam ● Epic                                                    │
│────────────│                                                                  │
│ ⚙ Einstell.│                                                                  │
│ ⛶ Fullscreen│                                                                 │
└────────────┴─────────────────────────────────────────────────────────────────┘
```
Hinweise zum Wireframe:
- `▬` steht für die Auswahlmarke (一), die 12 × 2 px links neben dem aktiven Label sitzt.
- `⚠` an „Quellen“ erscheint nur, wenn eine Quelle im Fehlerzustand ist.
- Die Titelleiste ist eine eigene Fensterleiste mit Windows-Caption-Buttons. **[A-6]** Ob das Fenster dekorationslos läuft, entscheidet die Architektur.

### 4.2 Bibliothek (Desktop)

**Cover-Karte (Raster):**

```
┌──────────┐
│          │  Artwork 2:3, Radius md (8), object-fit: cover
│  COVER   │  Overlay unten rechts: Statuspunkt (läuft / Fehler), nur wenn ≠ „bereit“
│          │
└──────────┘
Titel max. 2 Zeilen, Umbruch …
Quelle · Status          (label, text.secondary)
```

- **Hover:** Das Cover hebt sich um 4 px (`translateY`), und der Schatten wechselt auf `e2`. Unten im Cover erscheint ein runder Play-Knopf von 40 px, der nur bei Status „bereit“ direkt startet.
- **Fokus (Tastatur):** Fokusring (§5.7) um das Cover. Der Titel bleibt sichtbar.
- **Lange Titel:** maximal 2 Zeilen mit Ellipse am Ende, vollständiger Titel im Tooltip nach 600 ms. Untertitel nach „:“ oder „–“ werden nicht gesondert behandelt.
- **Nicht installiert:** Das Cover läuft mit `opacity 0.55` und `saturate(0.4)`, und die Statuszeile lautet „Nicht installiert“. Die Farbe ist dabei nie das einzige Signal.

**Listenansicht** (Soll, siehe §12): Zeilenhöhe 48 px mit den Spalten Icon (1:1, 32 px) · Titel · Quelle · Status · Zuletzt gespielt · Spielzeit. Spalten ohne Daten in der gesamten Bibliothek werden ausgeblendet.

**Suche und Filter:**
- Die Suche läuft über Titel und alternative Titel, falls vorhanden **[A-7]**. Sie ist tolerant gegenüber Groß- und Kleinschreibung, Diakritika und „The“-Präfix, und Treffer werden hervorgehoben (`text.primary` mit 600 Gewicht statt Farbe).
- **Filterchips:**
  - **Quelle:** Mehrfachauswahl (ODER)
  - **Status:** Einzelauswahl
  - **Favoriten:** Umschalter
  - Filter verschiedener Gruppen werden mit UND kombiniert.
- **Aktive Filter** zeigen ein Häkchen-Icon und die Auswahlmarke als Unterstrich. Erscheint „Filter zurücksetzen“, verschwindet die Weiterspielen-Leiste, weil der Kontext dann ein gefilterter ist.
- **Ergebniszähler:** „37 von 412“ in tabellarischen Ziffern.

### 4.3 Spieldetails (Game Center, Desktop)

```
┌───────────────────────────────────────────────────────────────────────────┐
│ ← Bibliothek                                                              │
│ ┌───────────────────────────────────────────────────────────────────────┐ │
│ │ HERO ARTWORK (≈3,1:1, volle Inhaltsbreite, max. 420 px hoch)            │ │
│ │                                                                        │ │
│ │  [LOGO oder Titel display]                                             │ │
│ │  Steam · Installiert · 47 h gespielt · zuletzt vor 2 Tagen             │ │
│ │  [ ▶ Spielen ]  [☆]  [⋯]                                               │ │
│ └───────────────────────────────────────────────────────────────────────┘ │
│  Über das Spiel                         │  Details                       │
│  Beschreibung (max. 6 Zeilen, „Mehr“)   │  Quelle          Steam         │
│                                         │  Status          Installiert   │
│                                         │  Größe           62,4 GB       │
│                                         │  Ort             D:\Games\…  ⧉ │
│                                         │  Hinzugefügt     12.03.2025    │
│                                         │  Entwickler      …             │
└─────────────────────────────────────────┴────────────────────────────────┘
```

- **Primärbutton:** Es gibt genau einen pro Ansicht; Beschriftung und Verhalten richten sich nach dem Zustand (§7.1).
- **`⋯`-Menü:**
  - „Im Launcher öffnen“
  - „Installationsordner öffnen“
  - „Artwork ändern“ (Soll)
  - „Aus Bibliothek ausblenden“
- **Faktenliste:** Zeilen ohne Wert werden **nicht** gerendert und nie als „—“ oder „Unbekannt“ angezeigt. Ausnahme ist der Status.
- **Hero-Höhe:** `clamp(240px, 32vh, 420px)`. Das Logo wird höchstens 360 × 140 px groß dargestellt und unten links verankert.

### 4.4 Einstellungen (Desktop)

Zweispaltig: links die Sektionen (200 px), rechts der Inhalt (max. 720 px). Jede Einstellung besteht aus Label (body-strong), Beschreibung (caption, text.secondary) und Control rechtsbündig.

| Sektion | Inhalte (MVP) |
|---|---|
| Allgemein | Mit Windows starten · Startmodus (Desktop/Fullscreen) · Verhalten beim Spielstart (minimieren / im Hintergrund lassen) [A-4] |
| Quellen | Liste der Quellen: Status (verbunden / nicht gefunden / Fehler), Spielanzahl, letzter Import, „Jetzt importieren“, aktiv/inaktiv |
| Darstellung | Covergröße · Animationen (System folgen / reduziert / aus) · Nicht installierte Spiele anzeigen |
| Controller & Fullscreen | Erkannter Controller + Glyphen-Stil (automatisch / Xbox / PlayStation) · „Menu halten öffnet Fullscreen“ · Fullscreen-Monitor [A-8] · Testbereich (zeigt semantische Aktion live) |
| Über | Version, Lizenzen (Inter, Lucide …), Logs öffnen |

### 4.5 Fullscreen-Struktur

**Bezugsfläche und Skalierung:**
- Es wird auf **1920 × 1080** gestaltet. Alle Fullscreen-Maße werden mit `--fs-scale = clamp(0.75, min(vw/1920, vh/1080), 2)` multipliziert: 4K ergibt 2,0, 1280 × 800 (Handheld) ergibt 0,74 → 0,75.
- Liegt das Seitenverhältnis außerhalb von 16:9 (16:10, 21:9), wird über die Anzahl der Spalten oder Shelf-Elemente umbrochen und nicht skaliert.
- **Sichere Ränder:** horizontal 64 px und vertikal 48 px (× Skalierung). TV-Overscan wird nicht zusätzlich kompensiert. **[A-9]**

**Home (Horizont):**

```
┌──────────────────────────────────────────────────────────────────────────┐
│   ▬ ICHI      Home ▬   Bibliothek                         14:32  🎮      │  Topbar 72 px
│                                                                          │
│  [ BACKDROP: Hero des fokussierten Spiels, Scrim unten 92 % → 0 %       ]│
│                                                                          │
│   LOGO / TITEL (display-fs)                                              │
│   Steam · Installiert · zuletzt gestern                                  │  Infozone
│                                                                          │
│   Weiterspielen                                                          │
│ ─────────────────────────────────────────────────────────────────────── │  ← Horizont, 62 % Höhe
│   ╔═════╗ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐                             │
│   ║FOKUS║ │   │ │   │ │   │ │   │ │   │ │   │ →                           │  Shelf: Cover 2:3
│   ╚═════╝ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘                             │  Fokus ×1,08
│   Installiert ↓  (nächste Shelf angeschnitten sichtbar)                  │
│                                                                          │
│  Ⓐ Öffnen   Ⓧ Optionen   Ⓨ Filter   ☰ Menü                               │  Hinweisleiste 56 px
└──────────────────────────────────────────────────────────────────────────┘
```

- **Shelf-Verhalten:** Der Fokus bleibt an **fester Position**: das zweite Element von links ab Index ≥ 1, das erste bei Index 0. Die Leiste scrollt unter dem Fokus durch. So bleibt das Auge ruhig, und der Backdrop wechselt nur, wenn der Fokus ≥ 250 ms verweilt (spart Decodierung beim schnellen Durchscrollen).
- **Shelf-Wechsel (↕):** Die aktive Shelf rückt auf die Horizontlinie, die übrigen werden auf 40 % Deckkraft zurückgenommen.
- **Infozone:** zeigt immer das fokussierte Spiel, mit höchstens 1 Metazeile und ohne Beschreibung.

**Bibliothek (Raster):**

```
┌──────────────────────────────────────────────────────────────────────────┐
│   ▬ ICHI      Home   Bibliothek ▬                    412 Spiele · Alle  │
│                                                                          │
│   ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐ ┌───┐    ┃ A                       │
│   │   │ │   │ │   │ │   │ │   │ │   │ │   │    ┃ B   ← Buchstaben-Index  │
│   └───┘ └───┘ └───┘ └───┘ └───┘ └───┘ └───┘    ┃ C     (nur bei Sort Name)│
│   Titel des fokussierten Elements (eine Zeile, unterhalb des Fokus)      │
│   ┌───┐ ┌───┐ …                                                          │
│  Ⓐ Öffnen  Ⓧ Optionen  Ⓨ Filter  LT/RT Seite / Buchstabe  ☰ Menü         │
└──────────────────────────────────────────────────────────────────────────┘
```
- Die Spaltenanzahl ergibt sich aus der Breite: 7 bei 16:9 und 9 bei 21:9.
- Der Titel steht **nur** unter dem fokussierten Cover, damit das Raster ruhig bleibt. Fehlt das Artwork, enthält das Fallback-Cover den Titel ohnehin (§5.8).

**Game Center (Fullscreen):**

```
┌──────────────────────────────────────────────────────────────────────────┐
│ [ HERO 16:9 vollflächig, Scrim links 92 % → 0 % bei 55 % Breite        ] │
│                                                                          │
│   LOGO / TITEL                                                           │
│   Steam · Installiert · 47 h · zuletzt vor 2 Tagen                       │
│                                                                          │
│   ╔═══════════╗  ┌─────┐  ┌─────┐                                        │
│   ║ ▶ Spielen ║  │  ☆  │  │  ⋯  │       Aktionszeile, Fokus-Einstieg      │
│   ╚═══════════╝  └─────┘  └─────┘                                        │
│                                                                          │
│   Beschreibung (max. 4 Zeilen, rechter Stick scrollt im Detail-Sheet)    │
│   Größe 62,4 GB · Entwickler …                                           │
│                                                                          │
│  Ⓐ Spielen   Ⓑ Zurück   Ⓧ Optionen                                       │
└──────────────────────────────────────────────────────────────────────────┘
```

### 4.6 MVP-Komponentenliste

Legende der Zustände: D = Default, H = Hover, F = Fokus, A = Active/Pressed, S = Selected, X = Disabled, L = Loading, E = Error.

| Komponente | Varianten | Zustände | Modus |
|---|---|---|---|
| **AppShell** | desktop, fullscreen | – | beide |
| **NavRail** | expanded, collapsed | Item: D H F A S X, Badge (Warnung) | Desktop |
| **TabBar** | fullscreen-top | D F S | Fullscreen |
| **Button** | primary (accent), secondary (raised), ghost, danger; Größen sm/md/lg/fs | D H F A X L | beide |
| **IconButton** | ghost, raised; md/fs | D H F A S(Toggle) X | beide |
| **PlayButton** | Ableitung von Button-primary mit Zustandslogik §7.1 | ready, launching(L), running, error, notInstalled, unavailable(X) | beide |
| **GameCard** | cover (2:3), wide (16:9, Weiterspielen), row (Liste) | D H F A S L(Platzhalter) E(Artwork fehlt → Fallback) + Statusoverlay | beide (fs-Größe) |
| **GameShelf** | fullscreen-horizon, desktop-strip | aktiv / inaktiv, Empty (ausgeblendet) | beide |
| **GameGrid** | virtualisiert | Loading (Skeleton), Empty, Filtered-Empty, Error | beide |
| **Hero** | desktop-banner (≈3,1:1), fullscreen-backdrop (16:9) | L (Dominanzfarbe), Fallback, geladen | beide |
| **SearchField** | desktop-toolbar, command (Ctrl+K) | D H F filled X | Desktop (fs: [A-10]) |
| **FilterChip** | single, multi, toggle | D H F A S X | beide |
| **Select / Dropdown** | sort | D H F open X | Desktop |
| **SegmentedControl** | Ansicht (Raster/Liste), Covergröße | D H F S | Desktop |
| **Switch** | – | off/on × D H F X | beide |
| **SettingsRow** | mit Switch / Select / Button / Info | D F X | beide |
| **SourceStatusRow** | connected, importing(L), notFound, error, disabled | – | Desktop |
| **ProgressLine (一)** | determinate, indeterminate; sm (2 px), fs (4 px) | – | beide |
| **Badge** | platform, status (info/success/warning/danger) | – | beide |
| **Toast** | info, success, error (mit Aktion) | entering, idle, exiting | beide |
| **Dialog** | confirm, destructive | F-Falle; Default-Fokus auf sicherer Option | beide |
| **Sheet / ContextMenu** | desktop-menu, fullscreen-sheet (rechts, 480 px) | open, F | beide |
| **ButtonHintBar** | xbox, playstation, generic, keyboard | wechselt mit Eingabemodalität | Fullscreen |
| **EmptyState** | firstRun, noResults, noSources, offline | – | beide |
| **Skeleton** | cover, row, hero | statisch (kein Shimmer, siehe §5.6) | beide |
| **Tooltip** | – | delay 600 ms | Desktop |
| **FocusRing** | standard, onArtwork | – | beide |

---

## 5. Visuelle Spezifikation – Tokens

**Namensschema:** `<kategorie>.<rolle>[.<variante>]`. Im CSS werden daraus Custom Properties: `--color-bg-canvas`. **[Vorschlag]** Die Quelle ist eine JSON-Datei; daraus werden CSS-Variablen erzeugt. Wie die Generierung umgesetzt wird, entscheiden Architekt und Frontend.

### 5.1 Farbe (dark-first)

**Flächen** (Sumi-Skala, leicht warm, vier Stufen reichen):

| Token | Wert | Rolle |
|---|---|---|
| `color.bg.canvas` | `#0E0F11` | App-Hintergrund, Scrim-Ziel |
| `color.bg.surface` | `#16181B` | Navigationsleiste, Panels, Karten-Hintergrund |
| `color.bg.raised` | `#1E2024` | Secondary-Buttons, Inputs, Menüs |
| `color.bg.overlay` | `#272A2F` | Dialoge, Sheets, Tooltips |
| `color.scrim` | `#0E0F11` mit 0–92 % | Verlauf über Artwork |
| `color.backdrop` | `#000000` mit 60 % | hinter Dialogen |

**Text und Linien** (Kontrast gegen canvas / surface / raised / overlay):

| Token | Wert | canvas | surface | raised | overlay | Einsatzregel |
|---|---|---|---|---|---|---|
| `color.text.primary` | `#EDEAE4` | 15,97 | 14,81 | 13,59 | 11,99 | Titel, Fließtext |
| `color.text.secondary` | `#A9A6A0` | 7,90 | 7,33 | 6,72 | 5,93 | Metadaten, Beschreibungen |
| `color.text.tertiary` | `#85837E` | 5,06 | 4,70 | **4,31** | **3,80** | nur auf canvas/surface; auf raised/overlay nur ≥ 18,7 px semibold |
| `color.text.disabled` | `#5C5B57` | 2,82 | 2,62 | 2,40 | 2,12 | nur deaktivierte Elemente (WCAG-Ausnahme) und nie als einziger Zustandshinweis |
| `color.line.subtle` | `#2E3137` | 1,47 | 1,36 | – | – | Trennlinien (dekorativ) |
| `color.line.control` | `#70747C` | 4,09 | 3,79 | 3,48 | 3,07 | Input-Rahmen, Switch-Track off (≥ 3:1, WCAG 1.4.11) |

**Marke und Interaktion:**

| Token | Wert | Kontrast | Rolle |
|---|---|---|---|
| `color.accent` | `#F0603A` (Shu-Zinnober) | 5,88 auf canvas | Primärbutton-Fläche, Auswahlmarke 一, Signet |
| `color.accent.hover` | `#FF7A55` | 7,46 auf canvas | Hover/Pressed der Primärfläche |
| `color.on-accent` | `#140B08` | **5,96** auf accent, 7,55 auf hover | Text auf Primärbutton (dunkel, nicht weiß: Weiß erreicht nur 3,26) |
| `color.focus` | `#F4EFE6` (Kinari) | 16,74 auf canvas | Fokusring außen |
| `color.focus.halo` | `= bg.canvas` | 19,18 gegen Weiß | Fokusring innen (Abstand); macht den Ring auf jedem Artwork sichtbar |

**Status** (immer mit Icon und Text, nie nur Farbe):

| Token | Wert | auf canvas | auf overlay | Bedeutung |
|---|---|---|---|---|
| `color.status.success` | `#4FC48A` | 8,76 | 6,58 | läuft, verbunden, installiert |
| `color.status.warning` | `#E9B44C` | 10,13 | 7,61 | Quelle eingeschränkt, Update nötig |
| `color.status.danger` | `#FF5C70` | 6,41 | 4,81 | Fehler, Startfehler, nicht gefunden |
| `color.status.info` | `#72A9FF` | 8,07 | 6,06 | Hinweise, Import läuft |

**Bekannter Konflikt:** `accent` (Zinnober) und `danger` (Rosarot) liegen im selben Farbbereich. Sie sind deshalb **nie** ohne Icon oder Text zu unterscheiden. Der Fehler-Button ist daher `secondary` mit danger-Icon und kein roter Flächenbutton; nur die destruktive Bestätigung im Dialog ist `danger`.

**Interaktions-Overlays** (werden über die Fläche gelegt und nicht als eigene Farbe definiert):

| Token | Wert |
|---|---|
| `state.hover` | `#FFFFFF` 6 % |
| `state.pressed` | `#FFFFFF` 10 % |
| `state.selected` | `#FFFFFF` 8 % + Auswahlmarke |
| `state.disabled.opacity` | 0,40 |
| `state.dragged` | – (kein Drag & Drop im MVP) |

**Light Theme:** nicht Teil des MVP (siehe §12). Die Tokens sind semantisch benannt, sodass ein Light Theme später allein über eine zweite Wertetabelle möglich ist.

### 5.2 Typografie

**Schriftwahl:**

| Rolle | Schrift | Lizenz | Verfügbarkeit / Bündelung |
|---|---|---|---|
| UI & Display | **Inter 4.x Variable** (wght 100–900, opsz 14–32) | SIL Open Font License 1.1 – Bündeln, Einbetten und Weitergeben in kommerzieller Software erlaubt; die Lizenzdatei muss beiliegen | als `woff2` im App-Bundle (Latin + Latin-Ext + Kyrillisch + Griechisch, ca. 350 KB). Keine Google-Fonts-CDN, kein Netzwerkzugriff |
| CJK-Fallback | **Yu Gothic UI** (JA), **Microsoft YaHei UI** (ZH-Hans), **Microsoft JhengHei UI** (ZH-Hant), **Malgun Gothic** (KO) | Windows-Systemschriften, werden **nicht** gebündelt, sondern nur referenziert | Teil der Windows-11-Standardinstallation **[A-11 – auf einer frischen Win11-Installation verifizieren]** |
| Zahlen | Inter mit `font-variant-numeric: tabular-nums` | – | – |
| Mono | keine im MVP | – | Pfade in Inter. Erst bei Bedarf: JetBrains Mono (OFL) |

Font-Stack:
```
"Inter", "Yu Gothic UI", "Microsoft YaHei UI", "Microsoft JhengHei UI", "Malgun Gothic", "Segoe UI", system-ui, sans-serif
```

Inter wird gewählt, weil die Schrift auf Windows-ClearType- und DirectWrite-Rendering in kleinen Größen sehr gut lesbar ist, tabellarische Ziffern und eine Optical-Size-Achse mitbringt und mit einer Familie auskommt. Den Charakter von ICHI liefern Layout, Raum und das 一-Signet, nicht eine Display-Schrift.

**Desktop-Skala** (px bei 100 %, Zeilenhöhe in px):

| Token | Größe / LH | Gewicht | Tracking | Einsatz |
|---|---|---|---|---|
| `type.display` | 40 / 44 | 650 | −0,02 em | Titel im Hero ohne Logo |
| `type.title1` | 28 / 34 | 600 | −0,015 em | Seitentitel |
| `type.title2` | 22 / 28 | 600 | −0,01 em | Sektionen |
| `type.title3` | 17 / 24 | 600 | 0 | Kartentitel groß, Dialogtitel |
| `type.body` | 15 / 22 | 400 | 0 | Fließtext |
| `type.body.strong` | 15 / 22 | 560 | 0 | Labels in Settings |
| `type.label` | 13 / 18 | 500 | +0,005 em | Buttons, Chips, Kartentitel |
| `type.caption` | 12 / 16 | 400 | +0,01 em | Metadaten, Hilfetext. **Minimum im Desktop** |

**Fullscreen-Skala** (px bei 1920 × 1080, wird mit `--fs-scale` multipliziert):

| Token | Größe / LH | Gewicht | Einsatz |
|---|---|---|---|
| `type.fs.display` | 72 / 76 | 650 | Spieltitel ohne Logo |
| `type.fs.title` | 40 / 48 | 600 | Screen-Titel, Shelf-Titel aktiv |
| `type.fs.headline` | 32 / 40 | 600 | Fokus-Titel unter dem Cover, Dialogtitel |
| `type.fs.body` | 26 / 36 | 400 | Beschreibung, Menüpunkte |
| `type.fs.label` | 24 / 32 | 500 | Buttons, Tabs, Metazeile |
| `type.fs.hint` | 22 / 28 | 500 | Hinweisleiste. **Minimum im Fullscreen** |

**Regeln:**
- Keine Großbuchstaben mit weitem Tracking für Labels; die einzige Ausnahme ist die Wortmarke.
- Kein Kursivschnitt in der UI.
- Text auf Artwork hat mindestens `type.label` (Desktop) bzw. `type.fs.label` (Fullscreen) und steht immer auf Scrim ≥ 80 %.
- Bei Titeln mit über 40 Zeichen wird `display` im Hero auf `title1` (Desktop) bzw. `fs.title` (Fullscreen) reduziert, höchstens 2 Zeilen mit `text-wrap: balance`.

### 5.3 Spacing

Die Basis ist 4 px. Im Fullscreen werden alle Werte mit `--fs-scale` multipliziert, und es gelten die Stufen ab `space.4`.

| Token | 0 | 0.5 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 20 | 24 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| px | 0 | 2 | 4 | 8 | 12 | 16 | 20 | 24 | 32 | 40 | 48 | 64 | 80 | 96 |

Feste Zuordnungen:
- Innenabstand Button: md 8 × 16, lg 12 × 20, fs 16 × 32
- Abstand Karte → Titel: 8
- Sektionsabstand: 48 (Desktop) bzw. 64 (Fullscreen)
- Inhaltsrand: §4.1 und §4.5

### 5.4 Radien

| Token | Wert | Einsatz |
|---|---|---|
| `radius.none` | 0 | Hero (randabfallend), Trennlinien |
| `radius.sm` | 4 | Chips (klein), Badges, Tooltips |
| `radius.md` | 8 | Cover, Inputs, Buttons md, Menüs |
| `radius.lg` | 12 | Dialoge, Sheets, Buttons fs, Weiterspielen-Kacheln |
| `radius.full` | 9999 | Switch, PlayButton rund, Statuspunkt |

**Prinzip:** zurückhaltend gerundet, nicht „pillig“. Der Fokusring folgt dem Radius des Elements plus seinem eigenen Offset.

### 5.5 Ebenen und Schatten

| Ebene | z-index | Schatten | Einsatz |
|---|---|---|---|
| `layer.base` | 0 | `e0` – | Inhalt |
| `layer.raised` | 1 | `e1` | Karten (Hover), Sticky-Toolbar |
| `layer.sticky` | 10 | `e1` | Toolbar, Navigationsleiste |
| `layer.dropdown` | 100 | `e2` | Menüs, Select, Tooltip |
| `layer.sheet` | 200 | `e3` | Fullscreen-Sheet, Kontextmenü |
| `layer.modal` | 300 | `e3` + Backdrop | Dialoge |
| `layer.toast` | 400 | `e2` | Toasts |

Schatten (auf dunklem Grund mit oberer Lichtkante statt starker Schatten):

```
e1: 0 1px 0 rgba(255,255,255,.04) inset, 0 2px 6px rgba(0,0,0,.35)
e2: 0 1px 0 rgba(255,255,255,.05) inset, 0 8px 24px rgba(0,0,0,.45)
e3: 0 1px 0 rgba(255,255,255,.06) inset, 0 16px 48px rgba(0,0,0,.55)
```
Im Fullscreen gibt es keinen Schatten am fokussierten Cover; die Hervorhebung leisten Skalierung und Ring.

### 5.6 Motion

| Token | Dauer | Easing | Einsatz |
|---|---|---|---|
| `motion.instant` | 0 ms | – | reduzierte Bewegung, Zustandswechsel ohne Ortswechsel |
| `motion.fast` | 120 ms | `standard` | Hover, Pressed, Fokusring |
| `motion.base` | 180 ms | `standard` | Fokus-Skalierung, Chips, Menüs öffnen |
| `motion.slow` | 280 ms | `emphasized` | Sheets, Dialoge, Shelf-Wechsel |
| `motion.scene` | 420 ms | `standard` | Backdrop-Überblendung, Moduswechsel |
| `motion.exit` | 2/3 der Eintrittsdauer | `exit` | alles Schließen |

```
easing.standard   = cubic-bezier(0.2, 0, 0, 1)
easing.emphasized = cubic-bezier(0.05, 0.7, 0.1, 1)
easing.exit       = cubic-bezier(0.3, 0, 1, 1)
```

**Animationsbudget (verbindlich):**
1. Animiert werden **nur** `transform` und `opacity`. Keine animierten `width`, `height`, `top`, `filter`, `box-shadow` oder `backdrop-filter`. Ein Schattenwechsel wird über die Opacity eines Pseudo-Elements gelöst.
2. Höchstens **eine** Backdrop-Überblendung gleichzeitig. Ein neuer Fokuswechsel während der Überblendung bricht sie ab, und das Ziel wird neu gesetzt.
3. Außer Fortschrittsanzeigen gibt es **keine Endlosanimationen**: kein Shimmer an Skeletons, kein Pulsieren an Buttons und keine Partikel.
4. Kein Autoplay-Video und kein Parallax im MVP.
5. Der Fokuswechsel muss beim gedrückt gehaltenen D-Pad (Repeat ≈ 11 Hz) ohne Frame-Drops laufen. Jede Fokus-Animation ist abbrechbar und startet vom aktuellen Wert.
6. Ziel ist **60 fps** auf der Referenz-Hardware **[A-12: iGPU-Klasse Intel Iris Xe / AMD 780M, 1080p]** und mindestens 30 fps auf Handheld bei 800p.

**Reduzierte Bewegung:** Folgt `prefers-reduced-motion` (WebView2 übernimmt die Windows-Einstellung „Animationseffekte“). Zusätzlich gibt es eine Einstellung mit „System / Reduziert / Aus“.
- **Reduziert:** Positionsänderungen (Skalierung, Verschiebung, Bump) entfallen. Überblendungen schrumpfen auf ≤ 120 ms Opacity. Die indeterminierte ProgressLine wird zu einer statischen Linie mit Opacity-Puls 0,4 ↔ 1 über 1,6 s.
- **Aus:** alle Werte 0 ms, auch die Opacity. Die ProgressLine bleibt sichtbar und statisch, und der Status wird über Text kommuniziert.

### 5.7 Fokusring

| | Desktop | Fullscreen |
|---|---|---|
| Aufbau | 2 px `focus.halo` innen + 2 px `focus` außen | 3 px `focus.halo` innen + 4 px `focus` außen |
| Offset | 0 (Halo ist der Abstand) | 0 |
| Radius | Elementradius + 4 | Elementradius + 7 (× fs-scale) |
| Sichtbarkeit | nur bei Tastatur-Modalität (`:focus-visible`) | **immer** genau ein Element sichtbar fokussiert |
| Zusatz | – | Cover ×1,08; Buttons ×1,04; Listenelemente ohne Skalierung, mit `state.selected`-Fläche |

Der Doppelring hält auf weißem Artwork (Halo 19,18:1) wie auf schwarzem (Ring 16,74:1) und auf dem Accent-Button. Der Ring allein hätte dort nur 2,85:1, der Halo trennt ihn aber.

### 5.8 Artwork

**Benötigte Formate:**

| Typ | Seitenverhältnis | Mindestgröße | Ideal | Format | Verwendung | MVP |
|---|---|---|---|---|---|---|
| **Cover** | 2:3 | 300 × 450 | 600 × 900 | JPEG/WebP/PNG | Raster, Shelf, Liste (Crop) | **Muss** |
| **Hero** | ≈ 3,1:1 (1920 × 620) | 1280 × 413 | 3840 × 1240 | JPEG/WebP | Desktop-Spieldetails | **Muss** (mit Fallback) |
| **Backdrop** | 16:9 | 1280 × 720 | 3840 × 2160 | JPEG/WebP | Fullscreen Home/Game Center. Fallback: Hero, mittig auf 16:9 skaliert und mit Scrim | Soll |
| **Logo** | frei, transparent | 400 px breit | 1600 px | PNG/WebP mit Alpha | Ersatz für den Titeltext im Hero | Soll |
| **Icon** | 1:1 | 32 × 32 | 256 × 256 | PNG/ICO | Listenansicht, Taskleiste | Kann |
| **Wide** | 16:9 | 460 × 259 | 920 × 518 | JPEG/WebP | Weiterspielen-Kacheln (Desktop). Fallback: Hero-Crop | Kann |

**Darstellungsregeln:**
- Immer `object-fit: cover`, ohne Verzerrung und ohne Letterboxing.
- Fokuspunkt des Crops: Cover mittig, Hero oben-mittig (Gesichter und Logos sitzen meist oben).
- Ein Logo wird nur angezeigt, wenn der Core es als transparent markiert. Sonst erscheint der Titeltext.

**Fallback ohne Artwork** (generiertes Cover, kein Fake-Artwork):

```
┌──────────────┐
│              │  Fläche: bg.raised, darüber ein 2-Stopp-Verlauf in der
│              │  „Titel-Hue“ (Hash des Titels → Hue, Chroma sehr niedrig, L 18–24 %)
│  ──────────  │  ← 一-Horizontlinie bei 62 % Höhe, 2 px, text.tertiary
│  Hollow      │  Titel: type.title3 / fs.headline, max. 4 Zeilen, balance,
│  Knight:     │  links ausgerichtet, Innenabstand 16 / 24
│  Silksong    │
│        Steam │  Quelle: caption, text.secondary, unten rechts
└──────────────┘
```

- **Hero-Fallback:**
  - wenn ein Cover existiert: Dominanzfarbe des Covers als Verlauf von links (60 % Deckkraft) zu `canvas`
  - ohne Cover: `bg.surface` mit Horizontlinie
- **Ladezustand:** Die Fläche zeigt die vom Core gelieferte Dominanzfarbe (oder `bg.raised`), und das Bild blendet mit `motion.fast` per Opacity ein. Kein Shimmer.
- **Fehlerzustand** (Datei defekt oder fehlend): Es wird sofort das Fallback-Cover angezeigt, ohne Fehlericon am Cover. Der Fehler erscheint nur in den Details unter „Artwork ändern“.

---

## 6. Interaktionsspezifikation

### 6.1 Eingabemodalität

- Es gibt drei Modalitäten: `pointer` (Maus/Touch), `keyboard`, `gamepad`. **Die zuletzt benutzte Modalität ist die aktive.**
- Der Wechsel wird vom Input-Layer als Event gemeldet (siehe §11.1).
- **Desktop:**
  - Der Fokusring erscheint nur bei `keyboard` oder `gamepad`.
  - Kommt Gamepad-Eingabe im Desktop an, folgt eine einmalige Toast-Einladung: „Controller erkannt – Fullscreen öffnen? ☰ gedrückt halten“. **[Vorschlag]** Die Desktop-UI bleibt dabei per D-Pad bedienbar (lineare Tab-Reihenfolge plus räumliche Navigation im Raster), ist aber nicht dafür optimiert.
- **Fullscreen:**
  - Die Hinweisleiste zeigt die Glyphen der aktiven Modalität: Xbox, PlayStation, generisch (Ⓐ = „Bestätigen“ als Text) oder Tastatur (Enter / Esc / X / Y / Q E).
  - Eine Mausbewegung zeigt den Cursor für 3 s. Hover setzt den Fokus nicht um, ein Klick schon.

### 6.2 Semantische Aktionen und Button-Mapping

**[Vorschlag]** Die UI konsumiert **ausschließlich** diese Aktionen. Rohe Buttons kennt nur der Input-Layer.

| Aktion | Xbox | PlayStation | Tastatur (fs) | Bedeutung |
|---|---|---|---|---|
| `navigate.up/down/left/right` | D-Pad, linker Stick | D-Pad, linker Stick | Pfeiltasten | räumlicher Fokuswechsel |
| `confirm` | A | ✕ | Enter, Leertaste | aktivieren |
| `back` | B | ○ | Esc, Backspace | schließen / zurück (§6.4) |
| `context` | X | □ | Kontextmenü-Taste, `X` | Optionen des fokussierten Elements |
| `filter` | Y | △ | `Y`, `/` | Filter-Sheet (Suche: [A-10]) |
| `tab.prev` / `tab.next` | LB / RB | L1 / R1 | Q / E | Haupttab wechseln (zyklisch) |
| `page.prev` / `page.next` | LT / RT | L2 / R2 | Bild↑ / Bild↓ | Seite bzw. nächster Buchstabe (Sort Name) |
| `scroll.y` | rechter Stick | rechter Stick | – | lange Texte im Detail-Sheet scrollen |
| `menu` | Menu (☰) | Options | F1 oder Tab-Taste [A-13] | Quick-Menü |
| `view` | View (⧉) | Create/Share | `I` | Infos zum fokussierten Spiel (Detail-Sheet) |
| `quickLaunch` | A **halten** 600 ms | ✕ halten | Shift+Enter | Direktstart von Cover/Shelf ohne Game Center [Vorschlag, abschaltbar] |
| – | Guide/Home/PS | – | – | **nicht belegt**; dem OS bzw. Steam vorbehalten |

Ist A/✕ so belegt (Nintendo-Layout) oder vertauscht der Nutzer Bestätigen und Zurück, erfolgt die Umbelegung im Input-Layer. Die UI zeigt die Glyphen passend dazu.

**Repeat- und Stick-Parameter** (Anforderung an den Input-Layer, siehe §11.1):
- D-Pad und Stick-Repeat: Verzögerung **400 ms**, danach **90 ms**, nach 1,5 s Halten **50 ms**.
- Stick: Auslöseschwelle 0,5, Rücksetzen bei < 0,3 (Hysterese), 8-Wege mit 22,5° Sektoren und Bevorzugung der Hauptachsen. Eine diagonale Eingabe wird im Raster als eine Achse interpretiert (die dominantere).
- Im Fullscreen wird `confirm` bei Tastendruck (*down*) ausgelöst, `back` beim Loslassen (*up*). Bei `confirm` fühlt sich der Druck sonst träge an; bei `back` verhindert das Loslassen versehentliches Mehrfach-Schließen. **[Vorschlag]**

### 6.3 D-Pad-Regeln (räumliche Navigation)

1. **Ein Fokus:** Im Fullscreen ist zu jedem Zeitpunkt genau ein Element fokussiert, auch während Laden, Leerzustand und Fehler (dann der Retry- oder Hilfe-Button).
2. **Fokusregionen:** Jeder Screen besteht aus benannten Regionen (z. B. `topbar`, `shelf:recent`, `shelf:installed`, `grid`, `actions`, `hintbar` (nicht fokussierbar)). Die Navigation erfolgt zuerst **innerhalb** der Region und am Rand in die räumlich nächste Region.
3. **Kein Wrap per D-Pad.** Am Rand bleibt der Fokus stehen, mit Rand-„Bump“ (2 px × 120 ms in Eingaberichtung; bei reduzierter Bewegung kein Bump). Nur `tab.prev/next` sind zyklisch.
4. **Raster:** ←/→ bewegt sich innerhalb der Zeile, ↑/↓ in derselben Spalte. Ist die Zielzeile kürzer, landet der Fokus auf dem letzten Element dieser Zeile, und die **Spaltenerinnerung** bleibt erhalten. Bei weiterem ↑/↓ wird wieder die ursprüngliche Spalte verwendet.
5. **Shelves:** Jede Shelf merkt sich ihren horizontalen Index. ↓ von Shelf A und ↑ zurück stellt beide Indizes wieder her.
6. **Regionenwechsel nach oben:** ↑ aus der obersten Inhaltsregion führt zur `topbar`, auf den **aktiven** Tab (nicht auf den nächstliegenden). ↓ aus der `topbar` stellt den letzten Inhaltsfokus wieder her.
7. **Aktionszeile im Game Center:** Sie ist horizontal. ↓ führt in die Info und Beschreibung, sofern diese fokussierbar ist (der Button „Mehr“ öffnet das Detail-Sheet). ↑ aus der Aktionszeile tut nichts, da es keine Topbar gibt.
8. **Scrollen folgt dem Fokus:** Das fokussierte Element liegt immer vollständig innerhalb der sicheren Ränder. Rasterzeilen scrollen so, dass die Fokuszeile in der oberen Hälfte steht.
9. **Deaktivierte Elemente** sind fokussierbar, wenn sie erklären, warum sie deaktiviert sind (z. B. „Spielen“ bei nicht erreichbarer Quelle, mit Begründung darunter). Rein dekorative Elemente sind nie fokussierbar.

### 6.4 Back-Verhalten (Back-Stack)

**[Vorschlag als produktweiter Grundsatz]** `back` schließt immer **die oberste Schicht**, in dieser Priorität:

```
1. Offenes Tooltip/Toast mit Fokus      → schließen, Fokus zurück
2. Offener Dialog / Sheet / Menü        → schließen (= Abbrechen), Fokus auf Auslöser
3. Texteingabe mit Inhalt               → Inhalt leeren
4. Texteingabe leer / fokussiert        → Feld verlassen, vorheriger Fokus
5. Aktiver Filter (Bibliothek fs)       → nicht durch back zurückgesetzt (bewusst; Reset im Filter-Sheet)
6. Screen im Stack (Game Center)        → pop, Fokuswiederherstellung (§6.5)
7. Wurzel-Screen, Fokus nicht auf Default → Fokus auf Default-Element + Scroll an den Anfang
8. Wurzel-Screen, Fokus auf Default      → Verlassen-Dialog
```

Der **Verlassen-Dialog** (Fullscreen) bietet „Weiter in ICHI“ (Default-Fokus) · „Zum Desktop“ · „ICHI beenden“. Ein Doppel-`back` schließt den Dialog wieder. ICHI beendet sich also **nie** durch `back` allein.

Die Tabs Home und Bibliothek liegen auf **derselben Stack-Ebene**. `back` in der Bibliothek führt nicht zu Home, sondern folgt Regel 7 bzw. 8.

**Desktop:** Esc folgt den Regeln 1–4 und 6. Alt+← und die Maustaste 4 entsprechen „Zurück“ (Regel 6). An der Wurzel tut Esc nichts.

### 6.5 Fokus-Einstieg und Fokuswiederherstellung

| Screen | Erster Einstieg | Rückkehr (back / Tab-Wechsel / Moduswechsel) |
|---|---|---|
| Fullscreen Home | Weiterspielen[0]; fehlt diese Shelf, dann Installiert[0]; fehlt auch diese: der CTA im Leerzustand | letzter Fokus (Shelf-ID + Spiel-ID), Scrollposition je Shelf |
| Fullscreen Bibliothek | erstes Element im Raster | letzter Fokus (Spiel-ID) + Scrolloffset |
| Game Center | „Spielen“ (bzw. Primäraktion des Zustands) | nach Rückkehr aus dem Spiel: Primäraktion |
| Sheet / Kontextmenü | erster Eintrag | – (beim Schließen: Fokus auf den Auslöser) |
| Dialog | **sichere** Option (Abbrechen / Weiter in ICHI) | – |
| Desktop-Bibliothek | Suchfeld nicht automatisch; der Fokus liegt im Dokument | letzte Scrollposition + Fokus auf der zuletzt geöffneten Karte |

**Wiederherstellungsalgorithmus:**
1. Element mit gespeicherter stabiler ID (`gameId` und `regionId`) existiert → fokussieren.
2. Fehlt es (Spiel entfernt, gefiltert, Import geändert) → den **Index** in derselben Region nehmen und auf `[0, len−1]` begrenzen.
3. Ist die Region leer → Default-Fokus des Screens.
4. Es gibt nie keinen Fokus. Ändern sich die Daten unter dem Fokus (Import läuft), **bleibt der Fokus am Spiel** und nicht am Index.

### 6.6 Maus und Tastatur im Desktop

| Eingabe | Aktion |
|---|---|
| Ctrl+K oder `/` | Suche fokussieren |
| Enter auf Karte | Spieldetails öffnen |
| Ctrl+Enter / Doppelklick auf Karte | Starten (bei Status „bereit“) |
| Pfeiltasten im Raster | räumliche Navigation (wie §6.3, ohne Bump) |
| Tab / Shift+Tab | lineare Reihenfolge: Navigationsleiste → Toolbar → Filter → Inhalt |
| Kontextmenütaste / Rechtsklick | Kontextmenü der Karte (dieselben Einträge wie `⋯`) |
| F11 | Fullscreen starten |
| Alt+←, Maustaste 4 | zurück |
| Ctrl+, | Einstellungen |

---

## 7. Zustände und Edge Cases

### 7.1 Spielzustände (Game Center und Karten)

**[A-14]** Die Zustandsliste wird vom Architekten bestätigt; die UI braucht mindestens diese Werte.

| Zustand | Primäraktion (Label) | Stil | Sekundärinfo | Karten-Overlay |
|---|---|---|---|---|
| `ready` (installiert) | ▶ **Spielen** | primary | Spielzeit, zuletzt gespielt | – |
| `notInstalled` | ⤓ **Installieren** → öffnet den Launcher der Quelle [A-15] | secondary | „Installation über Steam“ | Cover gedimmt + Text „Nicht installiert“ |
| `launching` | **Startet …** (deaktiviert, ProgressLine indeterminiert unter dem Label) | primary, L | „Warte auf Steam …“, falls über den Launcher | ProgressLine am Coverfuß |
| `running` | ● **Läuft** · 12 min → Aktion „Zum Spiel wechseln“ | secondary + success-Punkt | „Gestartet 14:20“ | grüner Punkt + „Läuft“ |
| `error` (Start fehlgeschlagen) | ↻ **Erneut versuchen** | secondary + danger-Icon | Fehlermeldung (1 Satz, verständlich) + „Details“ (Code, Log) | danger-Punkt |
| `unavailable` (Quelle nicht erreichbar / Launcher fehlt) | ▶ Spielen (**deaktiviert, fokussierbar**) | primary X | „Epic Games Launcher nicht gefunden“ + Link „Quellen prüfen“ | Text „Nicht verfügbar“ |
| `missing` (Spieldatei / Ordner fehlt) | **Ort suchen …** (Desktop) / „Am Desktop beheben“ (fs) | secondary + warning-Icon | „Installation nicht gefunden unter D:\…“ | warning-Punkt |

**Übergänge:**

```
notInstalled ──(Installation extern erkannt)──▶ ready
ready ──confirm──▶ launching ──(Prozess erkannt)──▶ running ──(Prozess beendet)──▶ ready (+Toast „Gespielt: 43 min“)
launching ──(Timeout [A-16] / Fehlercode)──▶ error ──retry──▶ launching
ready/notInstalled ──(Quelle weg)──▶ unavailable ──(Quelle zurück)──▶ vorheriger Zustand
ready ──(Pfad ungültig bei Start oder Scan)──▶ missing
```

„Spiel beenden“ wird im MVP **nicht** angeboten. Ein gewaltsames Beenden ist riskant (Speicherstände), und es ist ungeklärt, ob die Architektur das sauber kann (siehe §13, O-4).

### 7.2 App- und Datenzustände

| Zustand | Desktop | Fullscreen |
|---|---|---|
| **Erststart / keine Quellen** | EmptyState: Signet groß, „Noch keine Spiele“ / „ICHI sammelt deine Spiele aus Steam, Epic, GOG und weiteren Launchern.“ / [Quellen hinzufügen] | „Keine Spiele. Richte Quellen am Desktop ein.“ / [Zum Desktop] (Fokus) |
| **Import läuft** | ProgressLine unter der Toolbar + „Importiere Steam … 214“. Das Raster füllt sich live, der Fokus bleibt stabil | ProgressLine in der Topbar, kein Blockieren |
| **Laden** (Bibliothek aus DB) | Skeleton-Raster, statisch; erscheint erst nach 150 ms (kein Flackern) | Skeleton-Shelf; Fokus auf dem ersten Skeleton, das beim Laden zum Spiel wird |
| **Keine Treffer** (Suche/Filter) | „Keine Spiele für „xyz“.“ + [Filter zurücksetzen] | Gleiches; der Fokus liegt auf [Filter zurücksetzen] |
| **Fehler** (DB/Import) | Inline-Banner oben (danger-Icon, 1 Satz, [Erneut versuchen] [Details]); der Rest bleibt bedienbar | Toast + Hinweis in der Topbar; Starten bleibt möglich |
| **Offline** (kein Internet) | Dezenter Hinweis nur dort, wo er relevant ist: „Artwork kann offline nicht geladen werden.“ Kein globales Offline-Banner, weil lokales Starten weiter funktioniert | Symbol in der Topbar neben der Uhr; kein Text |
| **Quelle im Fehlerzustand** | `⚠` an Quellen in der Navigationsleiste; Zeile in Quellen mit Grund + Aktion | – (betroffene Spiele `unavailable`) |
| **Controller getrennt** (fs) | – | Toast „Controller getrennt“, Hinweisleiste auf Tastatur-Glyphen, Fokus bleibt |

### 7.3 Edge Cases

| Fall | Regel |
|---|---|
| **Sehr lange Titel** (z. B. „Warhammer 40,000: Dawn of War – Definitive Edition“) | Karte: 2 Zeilen + Ellipse. Hero: `display` → `title1`, max. 2 Zeilen, balance. Fullscreen-Fokustitel: 1 Zeile, Ellipse, vollständig im Game Center |
| **Titel in CJK / RTL** | CJK: Fallback-Stack, Zeilenhöhe ×1,1. RTL-Titel werden mit `dir="auto"` gesetzt; die App-UI bleibt LTR [A-17] |
| **Doppelte Titel aus verschiedenen Quellen** | Zwei Karten mit sichtbarem Quellen-Badge. Zusammenführen ist Produktentscheidung O-6 |
| **Fehlende Metadaten** | Zeilen werden nicht gerendert (§4.3). Die Sortierung nach Spielzeit wird ausgeblendet, wenn < 10 % der Spiele Daten haben |
| **0 Spielzeit / nie gespielt** | „Noch nicht gespielt“ statt „0 h“ |
| **Bibliothek > 2.000 Spiele** | Virtualisiertes Raster; Buchstaben-Index im Fullscreen; die Suche muss ohne Ruckeln ≤ 16 ms pro Eingabe filtern (Anforderung) |
| **Fenster am Minimum 960 × 600** | Navigationsleiste kollabiert; Hero 240 px; Toolbar bricht Filter in [Filter ▾] um |
| **Windows-Skalierung 200 % auf 1080p** | entspricht effektiv 960 × 540, also unter der Mindesthöhe → Layout `compact`, vertikales Scrollen, kein Clipping; die App überschreibt die Windows-Skalierung nicht (Akzeptanztest AK-D7) |
| **Ultrawide 21:9 / 32:9 im Fullscreen** | Inhalt max. 2560 × fs-scale breit, zentriert; der Backdrop füllt die volle Breite |
| **Handheld 1280 × 800** | fs-scale 0,75; Hinweisleiste mit Glyphen ohne Text, wenn die Breite < 1400 px ist |
| **Artwork mit transparentem Rand / falschem Seitenverhältnis** | cover-Crop; keine Prüfung auf Inhalt im MVP |

---

## 8. Accessibility und Performance

**Kontrast:**
- Alle Text-Token-Paare erfüllen WCAG AA (≥ 4,5:1). Die einzige Ausnahme ist `text.tertiary` auf `raised` und `overlay`; das ist durch die Einsatzregel in §5.1 geregelt.
- UI-Grenzen erreichen ≥ 3:1 (`line.control`).
- Der Fokusring liegt auf jedem Hintergrund bei ≥ 3:1 (der Doppelring garantiert das).

**Lesbarkeit:**
- Mindestens 12 px im Desktop.
- Im Fullscreen mindestens 22 px bei 1080p (≈ 0,7° Sehwinkel bei 3 m auf 55″) und nie unter 16 physischen px (Handheld).

**Weitere Anforderungen:**
- **Farbe ist nie allein Träger:** Status hat immer Icon und Text, Auswahl hat Häkchen plus Marke, nicht installiert hat einen Text.
- **Motion:** §5.6. Es gibt keine blinkenden oder schnell wechselnden Inhalte (> 3 Hz).
- **Screenreader** (Desktop, Mindestmaß MVP): semantische Landmarks (`nav`, `main`, `search`); Karten als `button` mit zugänglichem Namen „Titel, Quelle, Status“; `aria-live=polite` für Import und Start. Für Fullscreen gibt es im MVP keine Screenreader-Optimierung **[A-18]**.
- **Ziele:** Desktop-Klickziele ≥ 32 × 32 px (Icons ≥ 24 px Icon in 32 px Fläche). Fullscreen-Fokusziele ≥ 64 × 64 px bei 1080p.

**Performance-Leitplanken:**
- `backdrop-filter` ist auf scrollenden oder animierten Ebenen verboten; erlaubt nur auf maximal einem statischen Overlay. Bevorzugt wird ein vorgerechneter Blur vom Core.
- Bilder: Das Raster lädt Thumbnails (Cover 300 w); 600 w nur ab fs-scale ≥ 1,5 oder bei Covergröße L. Hero und Backdrop werden in Bildschirmauflösung angefordert und nie größer.
- Höchstens 2 Backdrop-Bilder decodiert im Speicher (aktuell und nächstes).
- `will-change` nur am fokussierten Element und nur während der Animation.
- Fonts: 1 variable Datei + 1 Italic-freie Teilmenge, `font-display: block` ≤ 100 ms (lokal, kein FOUT).

---

## 9. Akzeptanzkriterien

Jedes Kriterium muss manuell oder automatisiert prüfbar sein. Die Messmethode steht in Klammern.

**Markenidentität und Visuelles:**
- **AK-V1:** Im Produkt kommen nur die Farbwerte aus §5.1 vor (Code-Suche: keine Hex- oder RGB-Literale außerhalb der Token-Datei).
- **AK-V2:** Pro Screen gibt es höchstens einen `primary`-Button (Sichtprüfung aller MVP-Screens).
- **AK-V3:** 一 erscheint nur in den vier Rollen aus §2.2 (Sichtprüfung).
- **AK-V4:** Alle Schriften werden lokal geladen; die App macht beim Start ohne Netzwerk keinen Font-Request und rendert Inter (DevTools Network + Computed Font).
- **AK-V5:** Kein Spiel ohne Cover zeigt eine leere Fläche oder ein Broken-Image-Icon. Es erscheint das Fallback-Cover mit lesbarem Titel (Test-Bibliothek mit 20 % fehlenden Covern).

**Desktop:**
- **AK-D1:** Ctrl+K fokussiert die Suche aus jedem Bibliotheks- und Detail-Zustand. Treffer aktualisieren sich bei 2.000 Spielen in ≤ 16 ms pro Tastenanschlag (Performance-Profil).
- **AK-D2:** Filterkombination „Steam ODER GOG“ UND „Installiert“ liefert exakt die erwartete Menge. Der Zähler zeigt „n von N“.
- **AK-D3:** Faktenzeilen ohne Daten werden nicht gerendert; kein „—“ und kein „Unbekannt“ außer beim Status.
- **AK-D4:** Lange Titel (≥ 80 Zeichen) brechen auf der Karte nach 2 Zeilen mit Ellipse um, und der Tooltip zeigt den vollständigen Titel.
- **AK-D5:** Mit reiner Tastatur ist jeder Desktop-MVP-Screen vollständig bedienbar, und der Fokusring ist sichtbar.
- **AK-D6:** Bei 960 × 600 und 100 % gibt es kein horizontales Scrollen und kein abgeschnittenes Control.
- **AK-D7:** Bei Windows-Skalierung 100, 125, 150, 175 und 200 % gibt es keinen abgeschnittenen Text in Navigationsleiste, Toolbar, Karten und Settings.

**Fullscreen und Controller:**
- **AK-F1:** Im Fullscreen ist zu jedem Zeitpunkt genau ein Element sichtbar fokussiert, einschließlich Leerzustand, Laden und Fehler (automatischer Test: nach jeder Aktion gilt `document.activeElement` ≠ body und das Element ist sichtbar).
- **AK-F2:** Jeder Fullscreen-MVP-Flow (F2, Filter, Quick-Menü, Verlassen) ist **ausschließlich** mit Controller vollständig ausführbar.
- **AK-F3:** Vom Start im Fullscreen braucht das zuletzt gespielte Spiel ≤ 2 `confirm`-Eingaben bis zum Startbefehl.
- **AK-F4:** `back` aus dem Game Center stellt den Fokus auf genau das Cover wieder her, von dem aus es geöffnet wurde, inklusive Shelf-Scrollposition (auch nachdem sich die Bibliothek im Hintergrund geändert hat).
- **AK-F5:** `back` an der Wurzel beendet ICHI nie direkt. Der zweite `back` mit Default-Fokus öffnet den Verlassen-Dialog, dessen Default „Weiter in ICHI“ ist.
- **AK-F6:** Das D-Pad wrappt nie. LB und RB wechseln die Tabs zyklisch.
- **AK-F7:** Beim Halten des D-Pads (5 s) im Raster mit 2.000 Spielen laufen ≥ 55 fps im Mittel, und kein Frame dauert > 50 ms auf der Referenz-Hardware [A-12].
- **AK-F8:** Bei 1920 × 1080 ist jeder Text ≥ 22 px. Bei 3840 × 2160 skaliert alles ×2 ohne Unschärfe; bei 1280 × 800 ist der Text ≥ 16 px.
- **AK-F9:** Die Glyphen der Hinweisleiste wechseln ≤ 1 Frame nach der ersten Eingabe eines anderen Gerätetyps (Xbox ↔ PlayStation ↔ Tastatur).
- **AK-F10:** Alle interaktiven Elemente liegen innerhalb der sicheren Ränder; das fokussierte Element ist nie teilweise verdeckt.

**Zustände:**
- **AK-S1:** Jeder Zustand aus §7.1 hat eine eigene Primäraktion mit dem dort spezifizierten Label. Die Zustände sind auch ohne Farbwahrnehmung unterscheidbar (Graustufen-Screenshot).
- **AK-S2:** Ohne Internet startet ein installiertes, lokal startbares Spiel ohne Fehlermeldung. Offline-Hinweise erscheinen nur bei Artwork- und Metadaten-Aktionen.
- **AK-S3:** Ein Startfehler zeigt einen Satz in Alltagssprache. Der technische Code steht nur unter „Details“.

**Accessibility und Motion:**
- **AK-A1:** Alle Kombinationen aus Text-Token und Fläche, die im Produkt vorkommen, erreichen ≥ 4,5:1 (Ausnahme: dokumentierte Large-Text-Fälle ≥ 3:1).
- **AK-A2:** Mit Windows „Animationseffekte: aus“ findet keine Positions- oder Skalierungsanimation statt (Sichtprüfung + CSS-Audit `prefers-reduced-motion`).
- **AK-A3:** Kein `transition` oder keine `animation` betrifft andere Eigenschaften als `transform` und `opacity` (CSS-Lint-Regel).

---

## 10. Übergabe an die Entwicklung

### 10.1 Komponenten und benötigte Daten

| Komponente | Benötigte Daten |
|---|---|
| GameCard / GameGrid | `id`, `title`, `sortTitle`, `sourceId`, `state`, `coverUrl?` (+ `dominantColor?`, `width`, `height`), `isFavorite`, `lastPlayedAt?` |
| Hero / Game Center | zusätzlich `heroUrl?`, `backdropUrl?`, `logoUrl?` (+ `logoHasAlpha`), `description?`, `developer?`, `playtimeMinutes?`, `installSizeBytes?`, `installPath?`, `addedAt` |
| PlayButton | `state`, `stateDetail?` (lesbare Meldung), `errorCode?`, `runningSince?` |
| SourceStatusRow | `sourceId`, `displayName`, `status`, `gameCount`, `lastImportAt?`, `errorMessage?` |
| ButtonHintBar | `activeModality`, `gamepadFamily` (xbox / playstation / nintendo / generic) |
| AppShell | `mode`, `reducedMotion` (System + App-Einstellung), `fsScale` (aus der Viewportgröße) |

### 10.2 Abhängigkeiten und Reihenfolge

**[Vorschlag]**
1. Token-Datei + Inter-Bündelung + FocusRing + Button bilden die Basis.
2. Danach GameCard (inkl. Fallback-Cover) und virtualisiertes GameGrid.
3. Danach Desktop-Bibliothek inkl. Suche und Filter sowie die Desktop-Spieldetails.
4. Parallel ab Schritt 2, sobald der Input-Layer existiert: **Fokusmanager** (Regionen, räumliche Navigation, Back-Stack, Wiederherstellung). Er ist die riskanteste Komponente und sollte früh mit echten Daten getestet werden.
5. Dann Fullscreen-Home, Fullscreen-Bibliothek, Game Center und Quick-Menü.

**Design QA:** Nach jedem Schritt prüft der Creative Director anhand von §9, mit Screenshots bei 960 × 600, 1920 × 1080 (100 % und 150 %) sowie 1280 × 800 und 3840 × 2160 (Fullscreen). Getestet wird mit einer Test-Bibliothek mit echten Daten: ≥ 500 Titel, lange Titel, CJK-Titel und 20 % ohne Artwork.

---

## 11. Anforderungen an die Architektur

Die folgenden Punkte sind Bedarf aus Design- und UX-Sicht, keine Lösungsvorgabe. Die Umsetzung entscheidet der Architekt.

### 11.1 Input-Engine

1. **Semantische Aktionen** (§6.2) als Events ins Frontend, mit `action`, `phase` (down/up/repeat) und `source` (gamepad/keyboard). Rohe Buttons erreichen die UI nicht.
2. **Repeat und Stick** wie in §6.2: Verzögerung und Raten, Deadzone mit Hysterese, Hauptachsen-Bias. Die Werte sollen konfigurierbar sein (für Tuning in der Design QA).
3. **Modalitätswechsel** als Event: `{modality, gamepadFamily}`. Die Gerätefamilie wird anhand von Vendor- und Produkt-ID erkannt (für die Glyphen).
4. **Eingaben pausieren**, solange ein Spiel im Vordergrund läuft oder ICHI keinen Fokus hat. Kein Durchreichen von Controller-Eingaben an das ICHI-Fenster im Hintergrund.
5. **Halten** als eigene Phase (`hold` nach 600 ms) für `quickLaunch` und „Menu halten“.
6. Belegung von Bestätigen und Zurück tauschbar (Nintendo-Layout bzw. Nutzerwunsch).

### 11.2 Daten und Artwork

1. **Stabile `gameId`** über Re-Importe hinweg. Davon hängt die Fokuswiederherstellung ab (AK-F4).
2. **Explizite Nullbarkeit** für alle optionalen Felder aus §10.1. Die UI rendert fehlende Felder nicht und braucht daher `null` statt leerer Strings oder einer 0.
3. **`state`-Enum** mindestens wie in §7.1, dazu ein Push-Event bei jedem Wechsel. Kein Polling durch die UI.
4. **Artwork-Pipeline im Core:**
   - lokaler Cache, die UI lädt nie direkt aus dem Netz
   - je Bild Breite, Höhe und `dominantColor`, für Logos zusätzlich `hasAlpha`
   - mindestens zwei Größen pro Cover (300 w, 600 w)
   - Auslieferung über ein lokales Asset-Protokoll
   - optional ein vorgerechneter, unscharfer Backdrop
5. **`sortTitle`** (ohne Artikel und Sonderzeichen) und optionale alternative Titel für die Suche.
6. Status je Quelle als Push-Event (connected / importing (n) / notFound / error + Meldung).

### 11.3 Launch-Lifecycle und Fenster

1. Die Events `launching → running(since) → exited(durationMinutes)` bzw. `failed(code, userMessage)`. Die `userMessage` ist ein lesbarer Satz, der Code kommt separat.
2. **Moduswechsel Desktop ↔ Fullscreen** ohne Neustart und ohne Verlust des Frontend-Zustands (Route, Scrollposition, Fokus).
3. Fullscreen auf einem wählbaren Monitor (randloses Vollbild); Information über DPI und Auflösung.
4. ICHI kommt nach dem Spielende wieder in den Vordergrund (abschaltbar).
5. Die Windows-Einstellung „Animationseffekte“ wird erkannt (in WebView2 meist über `prefers-reduced-motion` abgedeckt; zu verifizieren).

---

## 12. MVP-Empfehlung (Screens und Komponenten)

**[Vorschlag]** Über den Umfang entscheidet das Produkt.

| Bereich | MVP – Muss | MVP – Soll | Nicht im MVP |
|---|---|---|---|
| **Desktop** | Shell + Navigationsleiste · Bibliothek (Raster, Suche, Filter Quelle/Status/Favorit, Sortierung) · Spieldetails mit allen Zuständen §7.1 · Einstellungen (Allgemein, Quellen, Darstellung, Controller & Fullscreen, Über) · Erststart/Leerzustand | Listenansicht · Weiterspielen-Leiste · Covergrößen S/M/L · „Artwork ändern“ (aus lokalen oder alternativen Quellen) | Sammlungen/Tags · Bulk-Bearbeitung · Statistik-Dashboard · Store/Entdecken-Feed · Freunde/Social · Achievements · Light Theme · Themes/Akzentfarbe wählbar |
| **Fullscreen** | Home (Horizont mit Shelves Weiterspielen/Installiert) · Bibliothek (Raster) · Game Center · Filter-Sheet · Quick-Menü · Verlassen-Dialog · Hinweisleiste mit Glyphen · Fokusmanager komplett | Shelf Favoriten · Buchstaben-Index · `quickLaunch` (A halten) · Detail-Sheet (`view`) | Textsuche mit eigener Bildschirmtastatur [A-10] · Trailer/Video · Fullscreen-Settings über das Minimum hinaus · Musik/Sound-Design · Overlay im Spiel |
| **Komponenten** | alle als „Muss“ markierten in §4.6 (Button, IconButton, PlayButton, GameCard cover, GameGrid, GameShelf, Hero, SearchField, FilterChip, Select, Switch, SettingsRow, SourceStatusRow, ProgressLine, Badge, Toast, Dialog, Sheet, ButtonHintBar, EmptyState, Skeleton, FocusRing) | GameCard wide/row, SegmentedControl, Tooltip | Drag & Drop, Carousel mit Autoplay, Charts |

**Begründung:** Das MVP muss das Kernversprechen „eins“ einlösen: alle Spiele an einem Ort finden und starten, mit Maus und mit Controller. Alles, was Inhalte erzeugt (Feed, Social, Statistik), dient dem Versprechen nicht und kostet Fokus.

---

## 13. Annahmen und offene Entscheidungen

### 13.1 Annahmen

| # | Annahme |
|---|---|
| A-1 | Ob Plattformlogos (Steam, Epic …) genutzt werden dürfen, ist ungeklärt. Der Fallback ist ein Textlabel |
| A-2 | Arbeitsbegriffe aus §3.1 bis zur TERMINOLOGY |
| A-3 | Der Core erkennt installierte Launcher automatisch |
| A-4 | Beim Spielstart bleibt ICHI im Hintergrund (nicht beendet); einstellbar ist „minimieren“ |
| A-5 | Mindestfenstergröße 960 × 600 |
| A-6 | Eigene Titelleiste (frameless) mit Windows-Caption-Buttons |
| A-7 | Alternative Titel sind in manchen Quellen verfügbar, sonst nur `title` |
| A-8 | Der Fullscreen-Monitor ist wählbar |
| A-9 | Kein Overscan-Ausgleich; moderne TVs und Monitore zeigen 1:1 |
| A-10 | Im Fullscreen gibt es im MVP keine Textsuche; Ersatz sind Filter-Sheet, Buchstaben-Index und Sortierung |
| A-11 | Yu Gothic UI, Microsoft YaHei UI, JhengHei UI und Malgun Gothic sind auf Windows 11 vorinstalliert (zu verifizieren, auch auf N-Editionen) |
| A-12 | Referenz-Hardware: iGPU-Klasse Iris Xe / Radeon 780M bei 1080p; Handheld bei 800p |
| A-13 | Tastaturbelegung für `menu` im Fullscreen (F1 oder Tab-Taste) |
| A-14 | Zustandsmodell aus §7.1 |
| A-15 | ICHI installiert nicht selbst, sondern übergibt an den Launcher der Quelle |
| A-16 | Start-Timeout ohne Prozess (z. B. 90 s) wird zu `error` |
| A-17 | App-Sprache Deutsch/Englisch, LTR; keine RTL-UI |
| A-18 | Kein Screenreader-Support im Fullscreen im MVP |

### 13.2 Offene Entscheidungen

| # | Frage | Empfehlung | Entscheidet |
|---|---|---|---|
| **O-1** | **Textsuche im Fullscreen:** eigene Controller-Tastatur, Windows-Touch-Tastatur oder keine Suche im MVP? | Keine Suche im MVP (A-10), dafür Buchstaben-Index; danach eine eigene, minimale Tastatur | Produkt |
| **O-2** | **Nicht installierte Spiele:** standardmäßig zeigen oder ausblenden? Und ist „Installieren“ eine Übergabe an den Launcher? | Desktop zeigt sie gedimmt; Fullscreen-Home zeigt nur installierte; Übergabe an den Launcher | Produkt + Architektur |
| **O-3** | **Artwork-Quelle:** nur lokale Launcher-Caches oder zusätzlich eine Online-Datenbank (Lizenz, API-Key, Datenschutz)? | MVP lokal + generierter Fallback; Online-Quelle als eigene Entscheidung mit Nutzerzustimmung | Produkt + Architektur |
| O-4 | „Spiel beenden“ aus ICHI anbieten? | Nicht im MVP | Produkt + Architektur |
| O-5 | Desktop-Startbereich: Bibliothek direkt (Vorschlag) oder eigene Home-/Entdeckungsseite? | Bibliothek mit optionaler Weiterspielen-Leiste | Produkt |
| O-6 | Doppelte Spiele aus mehreren Quellen zusammenführen? | Nicht im MVP; Badge zeigt die Quelle | Produkt + Architektur |
| O-7 | Die Hold-Gesten (A halten = Schnellstart, Menu halten = Fullscreen) als Standard aktiv? | Ja, abschaltbar | Produkt (UX-Grundsatz) |
| O-8 | Back-Stack-Regeln §6.4 als produktweiter Grundsatz | Annehmen | Produkt + Architektur |
| O-9 | Light Theme und wählbare Akzentfarbe | Nicht im MVP; die Tokens sind vorbereitet | Produkt |
| O-10 | Darf Shu-Zinnober Markenfarbe sein trotz Nähe zu `danger`? | Ja, mit der Regel „nie ohne Icon/Text“ und Fehler-Buttons ohne rote Fläche | Creative Director (entschieden, Einspruch möglich) |
