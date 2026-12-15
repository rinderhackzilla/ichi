# Artwork ändern: eigene Dateien und SteamGridDB (Desktop)

**Rolle:** Creative Director · **Stand:** 2026-12-10 · **Status:** Spezifikation, nicht implementiert
**Bezug:** [creative-foundation.md](creative-foundation.md) §5.8 (Formate, Fallback) · D1 · E6 (präzisiert) · ADR-0010 (Overrides, Bild-URL des Core nach dem Schema ichi-img) · ADR-0014 (Accepted mit Bedingungen: Status, Vorschau, UI-Abhängigkeiten) · ADR-0011 (keine Remote-Inhalte in der WebView, CSP)

**Bilder in diesem Dokument** sind immer Bild-URLs des Core nach dem Schema ichi-img (ADR-0010/0011). Die konkrete Form (z. B. `http://ichi-img.localhost/…` unter WebView2, mit den Pfaden `/preview/<token>` und `/staging/<stagingRef>`) legt das ADR fest, nicht dieses Dokument. Die UI übernimmt die URLs unverändert aus den Commands und baut sie nie selbst zusammen. · Klarstellung des Projektverantwortlichen vom 2026-12-08 zur Priorität

**Umfang:**
- eine Desktop-Oberfläche für eigene Dateien (D1, Soll) und die manuelle Auswahl aus SteamGridDB (Provider-MVP)
- die Provider-Einstellungen
- die Anzeige im Fullscreen
- **Nachtrag 2026-12-10 (ADR-0016):** Für **manuelle Spiele** ist SteamGridDB Teil des Hinzufügens: Treffer bestätigen, danach lädt der Core automatisch Cover, Hero, Logo und Icon (Q1/Q2). Ablauf und Texte: [sources-and-manual-games.md](sources-and-manual-games.md) §4. Für Plattformspiele bleibt alles in diesem Dokument unverändert.

**Nicht im MVP:**
- automatisches Ergänzen für Plattformspiele (für manuelle Spiele nach bestätigter Zuordnung: ja, ADR-0016 Q2)
- automatisches Aktualisieren
- Artwork-Verwaltung im Fullscreen
- Drag & Drop
- Zuschneiden im Editor

---

## 1. Priorität und Begriffe (für die Oberfläche)

**Verbindliche Priorität je Spiel und Artwork-Typ:**

| Rang | Quelle | Bezeichnung in der UI |
|---|---|---|
| 1 | eigenes, manuell gewähltes Bild (Datei) | **Deine Auswahl** · Eigene Datei |
| 2 | manuell gewähltes SteamGridDB-Bild | **Deine Auswahl** · SteamGridDB |
| 3 | automatisch bezogen: Steam `librarycache`, Plattform-Konto (P3), SteamGridDB für manuelle Spiele nach Zuordnung (Q2) | **Automatisch** · Steam / {Plattform} / SteamGridDB |
| 4 | generiertes Fallback | **Standard** · Erzeugt von ICHI |

**Klarstellung (Projektverantwortlicher, 2026-12-08):**
- Pro Spiel und Typ gibt es **genau eine** aktive manuelle Auswahl.
- Eine neue manuelle Wahl (Datei oder SteamGridDB) **ersetzt** die bisherige. Rang 1 und 2 sind deshalb nie gleichzeitig aktiv.
- Die Automatik überschreibt nie eine manuelle Auswahl.

**Folge für die UI:**
- Es gibt nur **einen** Platz „Deine Auswahl“ je Typ. Die UI spricht nie von „Rang 1/2“, sondern von „Deine Auswahl“ und „Automatisch“.
- Ersetzt eine neue Wahl eine bestehende, sagt die Oberfläche das **vor** dem Übernehmen (§3.4).

**Typen und Bezeichnungen:**

| Typ (`kind`) | UI-Name | Seitenverhältnis | Wo sichtbar |
|---|---|---|---|
| `cover` | **Cover** (SteamGridDB: „Grid“, hier nur Hochformat) | 2:3 | Raster, Shelves, Weiterspielen |
| `hero` | **Banner** | ≈ 3,1:1 | Spieldetails, Fullscreen-Backdrop |
| `logo` | **Logo** | frei, transparent | über dem Banner statt des Titels |
| `icon` | **Icon** | 1:1 | Listenansicht |

„Grid“ erscheint in der UI nicht. Der SteamGridDB-Fachbegriff würde nur verwirren.

---

## 2. Einstieg

| Ort | Einstieg |
|---|---|
| Spieldetails (Desktop) | `⋯`-Menü → **Artwork ändern …** |
| Kontextmenü der Karte (Rechtsklick / Kontextmenütaste) | **Artwork ändern …** |
| Banner in den Spieldetails | **kein** Hover-Button (keine versteckte Aktion auf dem Bild) |
| Fullscreen | **kein** Einstieg (§6) |

- Der Einstieg öffnet den Dialog auf dem Typ **Cover**.
- Kommt der Einstieg über das `⋯`-Menü, während das Banner fehlt (Fallback), öffnet der Dialog direkt auf **Banner**. **[Vorschlag]**: Dort fehlt dem Nutzer am ehesten etwas.

---

## 3. Dialog „Artwork ändern“

### 3.1 Layout

Großer Dialog (`layer.modal`): max. 1040 × 760 px, mindestens 24 px Abstand zum Fensterrand. Bei der Fenstergröße `compact` füllt er den Inhaltsbereich.

```
┌─ Artwork ändern · Hollow Knight ─────────────────────────────────────────── ✕ ┐
│ ┌──────────────┐ ┌──────────────────────────────────────────────────────────┐ │
│ │▬ Cover       │ │ AKTUELL                         NEU (Vorschau)            │ │
│ │  Deine Ausw. │ │ ┌──────┐                         ┌──────┐                  │ │
│ │              │ │ │      │  Deine Auswahl ·        │      │  SteamGridDB ·   │ │
│ │  Banner      │ │ │ 2:3  │  Eigene Datei           │ 2:3  │  von „Artist“    │ │
│ │  Automatisch │ │ │      │  600 × 900              │      │  660 × 930       │ │
│ │              │ │ └──────┘                         └──────┘                  │ │
│ │  Logo        │ │ Reihenfolge: ● Deine Auswahl  ○ Steam  ○ Standard          │ │
│ │  Standard    │ │                                                            │ │
│ │              │ │ ⓘ Ersetzt deine bisherige Auswahl (Eigene Datei).          │ │
│ │  Icon        │ │ [ Übernehmen ]  [ Verwerfen ]                              │ │
│ │  Automatisch │ │ ────────────────────────────────────────────────────────── │ │
│ │              │ │ [ Datei wählen … ]   [ Zurück auf Standard ]               │ │
│ └──────────────┘ │ ────────────────────────────────────────────────────────── │ │
│                  │ SteamGridDB                                                │ │
│                  │ Zugeordnet: Hollow Knight (2017) · über Steam-ID [Ändern] │ │
│                  │ ┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐          │ │
│                  │ │    ││ ✓  ││    ││    ││    ││    ││    ││    │          │ │
│                  │ └────┘└────┘└────┘└────┘└────┘└────┘└────┘└────┘          │ │
│                  │ von A   von B  …                                          │ │
│                  │                 [ Weitere laden ]   24 von 61             │ │
│                  └──────────────────────────────────────────────────────────┘ │
│                                                                   [Schließen] │
└───────────────────────────────────────────────────────────────────────────────┘
```

**Linke Spalte: Typliste** (200 px). Je Typ:
- Name (`body.strong`)
- aktuelle Quelle (`caption`, `text.secondary`): „Deine Auswahl“, „Automatisch“ oder „Standard“
- ein Mini-Thumbnail (32 px Höhe) der aktuellen Wirkung
- Die Auswahlmarke 一 markiert den aktiven Typ.
- Ein Punkt `●` in `accent` zeigt eine **nicht übernommene** Vorschau in diesem Typ an.

**Rechte Spalte (oben): Vergleich**

| Bereich | Inhalt |
|---|---|
| **Aktuell** | das wirksame Bild im echten Seitenverhältnis (Cover 160 px breit, Banner 100 % Spaltenbreite × max. 180 px, Logo auf Banner-Ausschnitt mit Scrim, Icon 64 px in einer Listenzeile), dazu Quellen-Badge, Maße und bei SteamGridDB den Autor |
| **Neu (Vorschau)** | erscheint nur, wenn etwas zur Übernahme vorgemerkt ist. Gleiche Darstellung **im Kontext**: Cover als Karte mit Titel, Banner mit Scrim und Titel/Logo, Logo auf dem aktuellen Banner, Icon in einer Listenzeile |
| **Reihenfolge** | Kette der verfügbaren Quellen dieses Typs, die wirksame ist gefüllt (●). Nicht vorhandene Ränge werden nicht gezeigt (z. B. bei Epic: „● Deine Auswahl ○ Standard“). Tooltip: „Deine Auswahl hat immer Vorrang. Automatisch bezogene Bilder ersetzen sie nie.“ |
| **Ersetzen-Hinweis** | siehe §3.4 |
| **Aktionen der Vorschau** | [Übernehmen] (primary) · [Verwerfen] (ghost) |
| **Aktionen für den Typ** | [Datei wählen …] (secondary) · [Zurück auf Standard] (ghost; nur sichtbar, wenn eine eigene Auswahl aktiv ist) |

**Rechte Spalte (unten):** Abschnitt **SteamGridDB** (§4). Er erscheint immer, in der Form, die dem Provider-Status entspricht.

### 3.2 Ablauf: eigene Datei (D1)

1. **[Datei wählen …]** öffnet den Windows-Dateidialog (vom Core, ADR-0011). Filter: „Bilder (JPEG, PNG, WebP)“. Startordner: der zuletzt gewählte Ordner.
2. Der Core prüft die Datei (Signatur, Größe, dekodierbar; ADR-0010) und liefert eine **Vorschau ohne Übernahme** (RQ-AW1). Währenddessen zeigt „Neu“ eine Fläche in Zielgröße mit ProgressLine und dem Text „Wird geprüft …“.
3. **Gültig:** Die Vorschau erscheint mit Maßen und eventuellen Warnungen (§3.5).
4. **[Übernehmen]:** Der Core speichert die Kopie als manuelle Auswahl (ersetzt eine bestehende). „Aktuell“ aktualisiert sich, „Neu“ verschwindet, Toast „Cover geändert“.
5. **[Verwerfen]:** Die Vorschau verschwindet; nichts wurde gespeichert.

**Technik (ADR-0010):**
- Schritt 2 ist `artwork_preview_file(gameId, kind)` → `{stagingRef, previewUrl, width, height, hasAlpha, warnings[]}`.
- Schritt 4 ist `artwork_commit(stagingRef)`.
- Nicht übernommene Staging-Dateien löscht der Core beim Schließen des Dialogs. Eine vorgemerkte Datei-Vorschau lebt deshalb höchstens so lange wie der Dialog (passt zur Abfrage beim Schließen, §3.6).

### 3.3 Ablauf: „Zurück auf Standard“

- Der Button ist nur sichtbar, wenn eine eigene Auswahl aktiv ist. Er nennt das Ergebnis: **„Zurück auf Standard (Steam)“** bzw. **„Zurück auf Standard (Erzeugt von ICHI)“**.
- **Bestätigungsdialog** (Fokus auf [Abbrechen]):
  - Datei: „Eigenes Cover entfernen? Danach wird das Steam-Cover angezeigt. Deine Originaldatei bleibt unverändert.“ [Entfernen] [Abbrechen]
  - SteamGridDB: „Ausgewähltes Cover entfernen? Danach wird das Steam-Cover angezeigt. Du kannst es später erneut bei SteamGridDB auswählen.“
- Bei SteamGridDB mit Provider ≠ `ok` lautet der Zusatz: „Ohne Verbindung zu SteamGridDB lässt es sich nicht sofort erneut auswählen.“
- Nach dem Entfernen: Toast „Cover zurückgesetzt“, und „Aktuell“ zeigt die nächste Quelle.

### 3.4 Ersetzen-Hinweis (Klarstellung Priorität)

Erscheint im Vergleichsbereich, sobald eine Vorschau vorgemerkt ist **und** bereits eine manuelle Auswahl aktiv ist:

| Bisher aktiv | Neu vorgemerkt | Hinweis (ⓘ, `text.secondary`) |
|---|---|---|
| Eigene Datei | SteamGridDB | „Ersetzt deine bisherige Auswahl (eigene Datei). Die Originaldatei auf deinem PC bleibt erhalten.“ |
| SteamGridDB | Eigene Datei | „Ersetzt deine bisherige Auswahl (SteamGridDB, von „{Autor}“).“ |
| Eigene Datei | Eigene Datei | „Ersetzt deine bisherige Datei.“ |
| SteamGridDB | SteamGridDB | „Ersetzt dein bisher ausgewähltes SteamGridDB-Bild.“ |
| keine manuelle Auswahl | beliebig | „Hat Vorrang vor dem automatischen Bild (Steam).“ bzw. ohne automatisches Bild: kein Hinweis |

Es gibt keinen zusätzlichen Bestätigungsdialog: Der Hinweis steht direkt neben [Übernehmen].

### 3.5 Fehler und Warnungen (Datei)

**Fehler:** Die Datei wird nicht übernommen. Die Meldung erscheint inline unter [Datei wählen …] mit `danger`-Icon, und [Datei wählen …] behält den Fokus.

| Code (RQ-AW2) | Text |
|---|---|
| `ARTWORK_FORMAT_UNSUPPORTED` | „Dieses Format wird nicht unterstützt. Erlaubt sind JPEG, PNG und WebP.“ |
| `ARTWORK_TOO_LARGE` | „Die Datei ist größer als {max} MB.“ (Wert vom Core, Vorschlag 20 MB [A]) |
| `ARTWORK_FILE_NOT_FOUND` | „Die Datei wurde nicht gefunden oder ist nicht lesbar.“ |
| `ARTWORK_DECODE_FAILED` | „Die Datei ist beschädigt oder kein gültiges Bild.“ |
| `ARTWORK_WRITE_FAILED` | „Das Bild konnte nicht gespeichert werden.“ + [Erneut versuchen] |

**Warnungen:** Die Übernahme bleibt möglich. Die Warnung steht unter der Vorschau, mit `warning`-Icon.

| Fall (Code aus ADR-0010) | Text |
|---|---|
| `ARTWORK_BELOW_MIN_SIZE{min}`: kleiner als die Mindestgröße (Konzept §5.8) | „Kleiner als empfohlen ({min}). Das Bild kann unscharf wirken.“ |
| `ARTWORK_ASPECT_MISMATCH{ratio}`: Seitenverhältnis weicht ab | „Das Bild wird auf {ratio} zugeschnitten.“ Die Vorschau zeigt den tatsächlichen Zuschnitt |
| `ARTWORK_LOGO_NO_ALPHA`: Logo ohne Transparenz | „Das Logo hat keinen transparenten Hintergrund und wird mit Hintergrund angezeigt.“ |

**Eigene Datei fehlt später** (Kopie in `app_data_dir` ist verschwunden; DTO `manualMissing: true`, ADR-0010):
- Der Datensatz bleibt erhalten, angezeigt wird die nächste verfügbare Quelle. Der Core löscht nichts automatisch.
- Im Dialog zeigt „Aktuell“ das wirksame Bild plus Hinweis `warning`: „Deine Auswahl ist nicht mehr vorhanden. Es wird {nächste Quelle} angezeigt.“ mit den Aktionen [Datei wählen …] und [Auswahl entfernen].

### 3.6 Tastaturbedienung

| Taste | Wirkung |
|---|---|
| Tab / Shift+Tab | Typliste → Vergleich (Übernehmen, Verwerfen) → Datei wählen, Zurück auf Standard → SteamGridDB (Zuordnung, Suche, Raster, Weitere laden) → Schließen |
| ↑ / ↓ in der Typliste | Typ wechseln (roving tabindex) |
| Ctrl+1 … Ctrl+4 | Cover / Banner / Logo / Icon |
| Pfeiltasten im Vorschauraster | räumliche Navigation (Konzept §6.3, ohne Bump) |
| Enter / Leertaste auf einer Kachel | Kachel als Vorschau vormerken (wählt aus, übernimmt nicht) |
| Ctrl+Enter | vorgemerkte Vorschau übernehmen (wie [Übernehmen]) |
| Ctrl+O | Datei wählen |
| Esc | Konzept §6.4: Suchfeld leeren → Feld verlassen → vorgemerkte Vorschau verwerfen → Dialog schließen |

**Ungespeicherte Vorschau beim Typwechsel oder Schließen:**
- Dialog „Änderung an {Typ} übernehmen?“ mit [Übernehmen] [Verwerfen] [Abbrechen]; der Fokus liegt auf [Abbrechen].
- Es kann höchstens eine Vorschau je Typ vorgemerkt sein; Vormerkungen mehrerer Typen werden **einzeln** abgefragt.

**Gamepad im Desktop:** Bedienbar über die lineare bzw. räumliche Navigation (Konzept §6.1), aber nicht dafür optimiert. `page.prev/next` blättern im Raster (= [Weitere laden]).

---

## 4. SteamGridDB im Dialog

### 4.1 Abschnitt je Provider-Status

| Status | Darstellung im Abschnitt | Aktion |
|---|---|---|
| `disabled` | Eine Zeile `text.secondary`: „Weitere Bilder findest du optional über SteamGridDB.“ | [In den Einstellungen aktivieren] (ghost) |
| `no_key` | „SteamGridDB ist aktiviert, aber es ist kein API-Key hinterlegt.“ | [API-Key eingeben] → Einstellungen › Artwork |
| `unchecked` | Ladezustand (§4.4); der erste Request prüft den Key | – |
| `ok` | Zuordnung + Raster | – |
| `invalid_key` | `danger`: „SteamGridDB hat den API-Key abgelehnt.“ | [Einstellungen öffnen] |
| `offline` | `warning`: „Keine Verbindung zu SteamGridDB. Eigene Dateien funktionieren weiterhin.“ | [Erneut versuchen] |
| `rate_limited` | `warning`: „SteamGridDB begrenzt gerade die Anfragen. Versuch es in etwa {n} min erneut.“ (ohne `Retry-After`: „in einigen Minuten“) | [Erneut versuchen], deaktiviert bis zum Ablauf |
| `error{code}` | `danger`: „SteamGridDB ist gerade nicht verfügbar ({code}).“ | [Erneut versuchen] |

- Liefert ein Command statt des Status einen Fehler, gilt dieselbe Zeile: `PROVIDER_DISABLED` → `disabled`, `PROVIDER_NO_KEY` → `no_key`, `PROVIDER_INVALID_KEY` → `invalid_key`, `PROVIDER_OFFLINE` → `offline`, `PROVIDER_RATE_LIMITED` → `rate_limited`, `PROVIDER_ERROR` → `error` (ADR-0003).
- Ein Status ≠ `ok` betrifft **nur** diesen Abschnitt. Datei-Auswahl, Anzeige und Zurücksetzen funktionieren weiter (ADR-0014).
- Bereits geladene Kacheln bleiben bei einem Fehler beim Nachladen sichtbar.

### 4.2 Zuordnung Spiel → SteamGridDB-Spiel

Die Zuordnung wird geladen, wenn der Abschnitt zum ersten Mal sichtbar wird (Status `ok` bzw. `unchecked`), nicht schon beim Öffnen der Spieldetails.

| Lage | Anzeige |
|---|---|
| zugeordnet über Plattform-ID | „Zugeordnet: {Name} [✓ verifiziert] · über Steam-ID“ [Ändern] |
| zugeordnet über eindeutigen Titel | „Zugeordnet: {Name} [✓ verifiziert] · über den Titel“ [Ändern] |
| vom Nutzer gewählt | „Zugeordnet: {Name} [✓ verifiziert] · von dir gewählt“ [Ändern] |
| mehrdeutig / kein exakter Treffer | **Kandidatenliste** (siehe unten), es gibt noch kein Raster |
| keine Treffer | „Kein passendes Spiel gefunden. Passe den Suchbegriff an.“ + Suchfeld |

Das Kennzeichen `[✓ verifiziert]` erscheint nur bei `verified = true` und fehlt sonst ersatzlos. Die API liefert kein Erscheinungsjahr (ADR-0014, Anhang P4), deshalb zeigt die UI keine Jahreszahl.

**Kandidatenliste:**

```
Welches Spiel ist gemeint?
[ Hollow Knight                          ] [Suchen]
  ○ Hollow Knight                         ✓ verifiziert
  ○ Hollow Knight: Silksong               ✓ verifiziert
  ○ Hollow Knight Voidheart Edition
  Keines davon? Passe den Suchbegriff an.
```

- Das Suchfeld ist mit `display_title` vorbelegt. Gesucht wird per Enter bzw. [Suchen], **nicht live**: Das schont das Rate-Limit, und die Anfragen bleiben vorhersehbar. Mindestens 2 Zeichen.
- **Kandidaten** (`{remoteGameId, name, verified}`) erscheinen als Textliste: Name (`body`) und rechts das Badge **„✓ verifiziert“** (Badge `status.info`, Icon und Text), nur bei `verified = true`.
  - Die Reihenfolge entspricht der API-Antwort. Es wird nicht nach `verified` umsortiert, weil die Relevanz der Suche wichtiger ist als das Kennzeichen.
  - Tooltip am Badge: „Von SteamGridDB als offizieller Spieleintrag bestätigt.“ **[A: Bedeutung von `verified` laut API-Dokumentation bestätigen]**
  - Es gibt keine Bilder je Kandidat, das würde zusätzliche Requests kosten.
- **Gleichnamige Kandidaten** (gleicher `name`, mehrfach): Sie werden **nicht** zusammengefasst. Hinter dem Namen steht in `caption`, `text.tertiary` „SteamGridDB-ID {remoteGameId}“, damit sie unterscheidbar bleiben. Das gilt nur in diesem Fall, sonst wird keine ID gezeigt.
- Ein Klick oder Enter auf einen Kandidaten setzt die Zuordnung (`link_source=user`) und lädt das Raster.
- **[Ändern]** öffnet die Kandidatenliste mit Suchfeld. Im Menü steht zusätzlich „Zuordnung lösen“; danach wird beim nächsten Öffnen neu abgeglichen.
- **Hinweis zur Zuordnung** (`caption`): „Die Zuordnung betrifft nur Artwork. Spiele werden dadurch nicht zusammengeführt.“ (E1)

### 4.3 Vorschauraster

- **Kacheln** im Seitenverhältnis des Typs:
  - Cover: 112 × 168 px
  - Banner: 280 × 90 px
  - Logo: 200 × 100 px, auf `bg.raised` mit Banner-Scrim, damit transparente Logos lesbar sind
  - Icon: 72 × 72 px
- **Unter der Kachel** (`caption`, `text.secondary`, eine Zeile, Ellipse): `{Breite}×{Höhe} · von {Autor}`. Fehlt der Autor, wird nur die Größe angezeigt.
- **Bilder** kommen **ausschließlich** als Vorschau-URL des Core (Schema ichi-img, ADR-0010/0014). Die UI lädt nie eine Remote-URL.
- **Filter** sind fest und nicht in der UI: Cover nur Hochformat, keine NSFW- und Humor-Inhalte, keine Animationen **[A: API-Filter verifizieren]**.
- **Zustände einer Kachel:**

  | Zustand | Darstellung |
  |---|---|
  | Default | Bild |
  | Hover / Fokus | Fokusring (Konzept §5.7) |
  | Vorgemerkt | Rahmen 2 px `accent` + Häkchen-Icon oben rechts; „Neu“ zeigt das Bild |
  | Aktuell aktiv | Badge „Aktuell“ unten links, nicht erneut vormerkbar (Enter wirkt nicht; Tooltip „Bereits ausgewählt“) |
  | Vorschau defekt | Fläche `bg.raised` mit „Vorschau nicht verfügbar“, nicht fokussierbar |

- **Paging:**
  - Erste Seite beim Öffnen; dann [Weitere laden] am Ende. Es gibt **kein** Endlos-Scrollen (Rate-Limit, Tastaturzugänglichkeit).
  - Seitengröße vom Core **[A]**.
  - Daneben steht „24 von 61“, falls die Gesamtzahl bekannt ist, sonst nichts.
  - Nach dem Nachladen bleibt der Fokus auf der ersten neuen Kachel.
- **Übernehmen** einer vorgemerkten Kachel:
  - [Übernehmen] zeigt eine ProgressLine im Button: „Wird geladen …“. Der Core lädt das Original, verarbeitet es und speichert es als Nutzerwahl.
  - **Erfolg:** wie §3.2 Schritt 4.
  - **Fehler:** inline unter dem Vergleich: „Das Bild konnte nicht geladen werden.“ [Erneut versuchen]. Die Vorschau bleibt vorgemerkt.

### 4.4 Lade-, Leer- und Fehlerzustände des Rasters

| Zustand | Darstellung |
|---|---|
| Zuordnung lädt | Zeile mit ProgressLine: „Suche bei SteamGridDB …“ |
| Raster lädt (erste Seite) | 8 statische Skeleton-Kacheln im Typformat (erst nach 150 ms) |
| Nachladen | ProgressLine im Button [Weitere laden], die vorhandenen Kacheln bleiben |
| leer | „Für dieses Spiel gibt es bei SteamGridDB keine {Typ-Plural}.“ – Datei-Auswahl bleibt der Weg |
| Fehler erste Seite | Status-Text nach §4.1 anstelle des Rasters |
| Fehler beim Nachladen | inline unter dem Raster, [Erneut versuchen] |

### 4.5 Namensnennung

- **[A-AW1]** Ob die Nutzungsbedingungen von SteamGridDB eine Namensnennung verlangen, ist ungeprüft (ADR-0014). Das Design nennt den Autor deshalb **immer**, wenn er bekannt ist. Das kostet wenig und ist fair gegenüber den Urhebern.
- **Orte:**
  - Kachel im Raster
  - „Aktuell“ und „Neu“ im Dialog
  - Faktenliste der Spieldetails: Zeile **„Artwork“** mit „Cover: SteamGridDB, von {Autor}“; nur wenn mindestens ein Typ aus SteamGridDB stammt
  - Fullscreen-Detail-Sheet (§6)
- Es gibt keinen Link zum Autorprofil im MVP (würde einen externen Link je Kachel bedeuten).

---

## 5. Einstellungen › Artwork

Neue Sektion **Artwork** in den Einstellungen (Desktop).

```
Artwork
──────────────────────────────────────────────────────────────────────
SteamGridDB verwenden                                         [  ○ ]
Optional. Sucht weitere Cover, Banner, Logos und Icons, wenn du sie
unter „Artwork ändern“ auswählst. Standardmäßig aus.

API-Key                                     Key hinterlegt   [Ersetzen] [Entfernen]
● Verbunden
Einen Key erzeugst du in deinem SteamGridDB-Konto. ↗

Welche Daten werden übertragen? ↗ (öffnet den Datenschutzhinweis erneut)
```

### 5.1 Aktivieren (Opt-in)

Der Switch „SteamGridDB verwenden“ öffnet beim Einschalten einen **Opt-in-Dialog**. Der Switch bleibt aus, bis bestätigt wurde.

```
SteamGridDB aktivieren?

ICHI fragt SteamGridDB nur, wenn du unter „Artwork ändern“ nach Bildern suchst
oder ein Spiel manuell hinzufügst. Bilder lädt ICHI automatisch nur für
manuelle Spiele, nachdem du die Zuordnung bestätigt hast.

An SteamGridDB übertragen werden:
 · der Spieltitel bzw. die Steam-App-ID des gesuchten Spiels
 · dein API-Key
 · deine IP-Adresse sowie Zeitpunkt und Umfang der Anfragen.
   Daraus lässt sich auf deine Spielebibliothek schließen.

Nicht übertragen werden Spielzeit, Spielverlauf, Dateipfade und Kontodaten.
Ausgewählte Bilder werden auf diesem PC gespeichert.

Nutzungsbedingungen und Datenschutz von SteamGridDB ↗

                                           [Abbrechen]  [Aktivieren]
```

- Der Fokus liegt auf [Abbrechen], weil es sich um eine Einwilligung handelt und nichts versehentlich bestätigt werden soll.
- Die Liste der übertragenen Daten muss mit ADR-0014 („Datenschutz“) übereinstimmen. Wird die Epic-ID übertragen **[A]**, kommt sie hier dazu. **Die finale Formulierung gehört in die rechtliche Prüfung** (O-AW3).
- **Externe Links** (↗) öffnen den Standardbrowser über den Core (Opener nur im Core, ADR-0011). Das ist eine Anforderung (RQ-AW6).
- **Ausschalten:** Es gibt keinen Dialog. Hinweis unter dem Switch: „Ausgewählte Bilder bleiben erhalten. Der Key bleibt gespeichert, bis du ihn entfernst.“

### 5.2 API-Key

| Lage | Darstellung |
|---|---|
| kein Key | Passwortfeld „API-Key einfügen“ (maskiert, mit Umschalter „anzeigen“ **nur für die eigene Eingabe**) + [Speichern] |
| Key gespeichert | Text **„Key hinterlegt“**. Der Key wird nie angezeigt, auch nicht teilweise (`sgdb_status` liefert ihn nicht). [Ersetzen] öffnet wieder das leere Eingabefeld, [Entfernen] öffnet eine Bestätigung |
| Provider aus | Die Zeile bleibt sichtbar, aber gedimmt (Inhalt `disabled`). [Entfernen] bleibt aktiv |

- Das Eingabefeld hat `autocomplete="off"` und keine Rechtschreibprüfung. Nach [Speichern] wird es sofort geleert, und der Wert verbleibt nicht im Frontend-Zustand.
- **[Entfernen]:** Bestätigung „API-Key entfernen? SteamGridDB kann dann keine Bilder mehr suchen. Bereits ausgewählte Bilder bleiben erhalten.“ [Entfernen] [Abbrechen].

### 5.3 Statusanzeige

Eine Zeile unter dem Key, mit Icon und Text (nie nur Farbe):

| Status | Icon / Farbe | Text | Aktion |
|---|---|---|---|
| `disabled` | – | (keine Zeile) | – |
| `no_key` | info | „Kein API-Key hinterlegt.“ | – |
| `unchecked` | ProgressLine | „Key wird geprüft …“ | – |
| `ok` | success | „Verbunden“ | – |
| `invalid_key` | danger | „Key ungültig. Prüfe ihn in deinem SteamGridDB-Konto.“ | [Ersetzen] |
| `offline` | warning | „Keine Verbindung. ICHI versucht es beim nächsten Bedarf erneut.“ | [Jetzt prüfen] |
| `rate_limited` | warning | „Zu viele Anfragen. Wieder verfügbar in etwa {n} min.“ | – |
| `error{code}` | danger | „Fehler bei SteamGridDB ({code}).“ | [Jetzt prüfen] |

- Bei `invalid_key` erscheint ein Badge `⚠` **nur** am Sektionseintrag „Artwork“ in den Einstellungen. Es gibt keinen globalen Hinweis, weil der Provider optional ist.

### 5.4 Nicht in den MVP-Einstellungen

- Schalter „Automatisch ergänzen“ und „Automatisch geladene Bilder entfernen“ (ADR-0014 Stufe 2)
- eine eigene Cache-Verwaltung

---

## 6. Fullscreen: nur Anzeige

- Das Fullscreen zeigt das wirksame Artwork nach derselben Priorität. **Keine** Verwaltung, kein Menüeintrag „Artwork ändern“ und kein deaktivierter Platzhalter.
- **Detail-Sheet (`view`) im Game Center**, Abschnitt „Artwork“:
  - je Typ, der nicht „Standard“ ist: „Cover: SteamGridDB, von {Autor}“ / „Banner: Steam“ / „Logo: Eigene Datei“
  - darunter `type.fs.hint`, `text.secondary`: **„Artwork lässt sich am Desktop ändern.“**
  - Nur hier gibt es einen Hinweis. Kein Toast und kein Hinweis an Covern mit Fallback, weil es für Epic und lokale Spiele der Regelfall ist und keine Störung.
- Wird ein Artwork am Desktop geändert, während der Fullscreen in einem späteren Moduswechsel wieder aktiv wird, zeigt er das neue Bild ohne Neustart (Artwork-Änderungs-Event, RQ-AW5).

---

## 7. Anforderungen an Architect und Core

| # | Anforderung | Grund |
|---|---|---|
| RQ-AW1 | **Vorschau ohne Übernahme für Dateien:** Command im Sinne von `artwork_preview_file(gameId, kind)` → öffnet den Dateidialog, prüft und liefert `{stagingRef, previewUrl (Bild-URL des Core, Schema ichi-img, ADR-0010), width, height, hasAlpha, warnings[]}`; `artwork_commit(stagingRef)` übernimmt; nicht übernommene Staging-Dateien verfallen | Vergleich „Aktuell / Neu“ vor dem Übernehmen (§3.2) |
| RQ-AW2 | Fehlercodes für den Datei-Import (§3.5) inklusive `ARTWORK_TOO_LARGE` mit Parameter `maxMb` | Texte |
| RQ-AW3 | Wirksames Artwork je Typ mit `source` (`user_file`/`steamgriddb`/`steam_librarycache`/`fallback`), `selection`, `author?`, Maße, `dominantColor`, `hasAlpha`; dazu die Liste der **verfügbaren** Ränge je Typ und ein Kennzeichen `manualMissing`, falls die Override-Datei fehlt | Quellen-Badge, Reihenfolge-Kette, Hinweis „Auswahl nicht mehr vorhanden“ |
| RQ-AW4 | `sgdb_status` liefert bei `rate_limited` die Restzeit (`retryAfterSec?`) | Text „in etwa {n} min“ |
| RQ-AW5 | Event bei Änderung des wirksamen Artworks (`artwork_changed{gameId, kind}`) | Raster, Spieldetails und Fullscreen aktualisieren sich ohne Neuladen |
| RQ-AW6 | Command zum Öffnen fester externer Links (Nutzungsbedingungen, Key-Seite von SteamGridDB) über den Core mit Allowlist | Opener nur im Core (ADR-0011) |
| RQ-AW7 | `sgdb_list_assets` liefert `total?` und eine Kennung, ob weitere Seiten existieren | Paging-Anzeige „24 von 61“ / [Weitere laden] |
| RQ-AW8 | Kandidaten der Titelsuche mit `remoteGameId`, `name`, `verified` (ein Jahr liefert die API nicht) | Kandidatenliste |
| RQ-AW9 | Bestätigung, dass ein Ersetzen der manuellen Auswahl die vorherige Kopie entfernt bzw. ersetzt (Klarstellung Priorität) und nie zwei manuelle Datensätze je Typ wirksam sind | Konsistenz mit der Reihenfolge-Kette |

---

**Stand laut Abgleich des Architekten** (README der ADRs, 2026-12-08):

| RQ | Stand |
|---|---|
| RQ-AW1 | ADR-0010 (`artwork_preview_file` / `artwork_commit`) |
| RQ-AW2 | ADR-0010, inklusive Warnungen |
| RQ-AW3 | ADR-0010 (`manualMissing`, `availableSources[]`); die genaue DTO-Form folgt in der Umsetzung |
| RQ-AW4 | ADR-0014 |
| RQ-AW5 | ADR-0010/0003 |
| RQ-AW6 | ADR-0011 `open_external_link(linkId)` |
| RQ-AW7 | ADR-0014 (`total`, `hasMore`) |
| RQ-AW8 | ADR-0014, ohne Jahr |
| RQ-AW9 | ADR-0010/0014 |

## 8. Offene Punkte

**Erledigt:**
- O-AW1: Staging wird umgesetzt (ADR-0010).
- O-AW2: ADR-0010/0014 beschreiben genau eine manuelle Auswahl je Typ.

| # | Frage | Empfehlung | Betrifft |
|---|---|---|---|
| O-AW3 | Finale Formulierung des Opt-in-Hinweises und die Pflicht zur Namensnennung (Nutzungsbedingungen SteamGridDB, R1/R2) | rechtliche Prüfung | Projektverantwortlicher |
| O-AW4 | Maximale Dateigröße (Vorschlag 20 MB) | bestätigen | Architect |

---

## 9. Akzeptanzkriterien

**Eigene Datei und Dialog:**

| # | Kriterium |
|---|---|
| **AK-AW1** | Der Dialog ist über das `⋯`-Menü der Spieldetails und über das Kontextmenü der Karte erreichbar, im Fullscreen nirgends |
| **AK-AW2** | Für jeden Typ zeigt „Aktuell“ das wirksame Bild, die Quelle in Worten („Deine Auswahl · Eigene Datei“ / „Automatisch · Steam“ / „Standard · Erzeugt von ICHI“) und die Reihenfolge-Kette nur mit den verfügbaren Rängen |
| **AK-AW3** | Eine gewählte Datei wird **erst** mit [Übernehmen] wirksam. [Verwerfen] und Esc hinterlassen keine Änderung |
| **AK-AW4** | Bei bestehender manueller Auswahl steht neben [Übernehmen] der Ersetzen-Hinweis mit der bisherigen Quelle. Nach der Übernahme ist genau eine manuelle Auswahl wirksam |
| **AK-AW5** | Die Fehlerfälle Format, Größe, fehlende Datei, defekte Datei zeigen jeweils den spezifizierten Text inline. Die App bleibt bedienbar, und es wird nichts gespeichert |
| **AK-AW6** | Ein Logo ohne Transparenz kann nach einer Warnung übernommen werden. Ein Cover mit abweichendem Seitenverhältnis zeigt in der Vorschau den tatsächlichen Zuschnitt |
| **AK-AW7** | „Zurück auf Standard“ nennt die Folgequelle im Label, fragt nach (Fokus auf Abbrechen), und danach zeigt „Aktuell“ die nächste Quelle |
| **AK-AW8** | Der Dialog ist vollständig per Tastatur bedienbar (Tab-Reihenfolge §3.6, Ctrl+1–4, Ctrl+O, Ctrl+Enter, Esc-Stufen) |
| **AK-AW9** | Ungespeicherte Vorschau plus Typwechsel oder Schließen führt zu einer Abfrage; der Fokus liegt auf [Abbrechen] |
| **AK-AW10** | Eine Änderung ist ohne Neuladen in Raster, Spieldetails und Fullscreen sichtbar |

**SteamGridDB:**

| # | Kriterium |
|---|---|
| **AK-SG1** | Bei `disabled` sendet der Dialog **keinen** Request. Der Abschnitt zeigt nur die Einladungszeile |
| **AK-SG2** | Für jeden Status aus §4.1 erscheint der spezifizierte Text. Datei-Auswahl und „Zurück auf Standard“ bleiben dabei bedienbar |
| **AK-SG3** | Das Einschalten ohne Bestätigung im Opt-in-Dialog lässt den Provider aus. Der Dialog öffnet mit Fokus auf [Abbrechen] |
| **AK-SG4** | Der API-Key erscheint nach dem Speichern nirgends in der UI, auch nicht teilweise. Das Eingabefeld ist leer, und im Frontend-Zustand ist kein Key gespeichert (DevTools-Prüfung) |
| **AK-SG5** | Alle Vorschaubilder kommen als Bild-URLs des Core (Schema ichi-img, ADR-0010). Im Network-Log der WebView gibt es keine Anfrage an einen Remote-Host |
| **AK-SG6** | Eine mehrdeutige Titelsuche ordnet nicht automatisch zu. Die Kandidatenliste erscheint, und erst eine Wahl lädt das Raster |
| **AK-SG7** | Die Suche löst nur per Enter oder [Suchen] einen Request aus, nicht beim Tippen |
| **AK-SG8** | Paging: [Weitere laden] hängt Kacheln an, der Fokus liegt danach auf der ersten neuen Kachel, und es gibt kein automatisches Nachladen beim Scrollen |
| **AK-SG9** | Ist ein Autor bekannt, steht „von {Autor}“ an der Kachel, in „Aktuell“/„Neu“, in den Spieldetails (Zeile „Artwork“) und im Fullscreen-Detail-Sheet |
| **AK-SG10** | Fehler beim Übernehmen eines SGDB-Bildes: Die vorherige Auswahl bleibt wirksam, die Vorschau bleibt vorgemerkt, und es gibt [Erneut versuchen] |
| **AK-SG11** | Fullscreen: keine Möglichkeit zur Verwaltung. Das Detail-Sheet zeigt Quellen und den Hinweis „Artwork lässt sich am Desktop ändern.“ |
| **AK-SG12** | Die Kandidatenliste und die Zuordnungszeile zeigen keine Jahreszahl. „✓ verifiziert“ erscheint genau bei `verified = true`, und die Reihenfolge entspricht der API-Antwort |
