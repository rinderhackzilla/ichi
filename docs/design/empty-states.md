# Leerzustände: Bibliothek, Quellen und Spielzeit

**Rolle:** Creative Director · **Stand:** 2026-12-10 · **Status:** Spezifikation, nicht implementiert
**Bezug:** [creative-foundation.md](creative-foundation.md) §7 und §4.7 (technische Komponenten) · ADR-0004/0015 (Spielzeit: Plattformwert vor ICHI-Spielzeit, nie addiert, `null` statt 0), ADR-0006 (Adapter-Status, fehlgeschlagener Scan ändert nichts), ADR-0007 (externe Starts werden erfasst, solange ICHI läuft), ADR-0016 (Quellenverwaltung: keine Plattform ist Pflicht, Vorschläge statt Automatik) · E2 neu, E3, E5 · [sources-and-manual-games.md](sources-and-manual-games.md)

Dieses Dokument ist die **einzige** Quelle für Leer- und Datenmangel-Zustände. Das Grundkonzept verweist hierher und wiederholt die Texte nicht.

---

## 1. Grundsätze

1. **Ehrlich statt beschönigend:** Ein fehlender Wert heißt „ICHI weiß es nicht“ und nicht „null“. Deshalb steht dort nie „0 h“ und nie „Noch nicht gespielt“, wenn ICHI das gar nicht wissen kann (§4).
2. **Leer heißt ausblenden, nicht platzhalten:** Leere Shelves, Leisten und Faktenzeilen werden nicht gerendert. Eine eigene Leerzustands-Fläche gibt es nur dort, wo sonst *der ganze Inhaltsbereich* leer wäre.
3. **Jeder Leerzustand hat genau eine nächste Aktion** (Primärbutton), außer wenn es keine sinnvolle Aktion gibt.
4. **Fullscreen braucht immer einen Fokus** (Konzept AK-F1). Jeder Leerzustand im Fullscreen hat ein fokussierbares Element.
5. **Kein Alarm für Optionales:** Fehler einer Quelle erscheinen dort, wo sie wirken: am Navigationseintrag „Quellen“, als Banner und am Spielstatus. Es gibt keine modalen Meldungen.
6. **Keine Plattform ist Pflicht** (ADR-0016, A1): Eine nicht hinzugefügte Plattform wird in keinem Leerzustand, Banner oder Badge erwähnt, auch nicht, wenn ihr Launcher fehlt. „Nicht gefunden“ gibt es nur für Plattformen, die der Nutzer hinzugefügt hat.

**Visuelle Form der Leerzustands-Fläche (Desktop):**
- vertikal zentriert im Inhaltsbereich, Breite max. 480 px
- Signet 一 in 48 px Breite, `text.tertiary`; nur bei Erststart in `accent`
- Überschrift `type.title2`, Text `type.body` in `text.secondary` (max. 2 Sätze)
- Primärbutton, optional ein Ghost-Button

**Im Fullscreen** gilt dieselbe Anordnung mit der `type.fs.*`-Skala. Der Primärbutton bekommt den Fokus.

---

## 2. Zustandsübersicht

| ID | Zustand | Auslöser (Daten) | Desktop | Fullscreen |
|---|---|---|---|---|
| ES-1 | Erststart | keine Plattform hinzugefügt, keine manuellen Spiele, Onboarding noch nicht abgeschlossen | Willkommensfläche mit Vorschlägen | nicht erreichbar (Startmodus Desktop, D4). Falls doch: wie ES-3 |
| ES-2 | Erster Import läuft | Scan aktiv, 0 Spiele in der DB | Skeleton-Raster + Fortschritt | Skeleton-Shelf + Fortschritt |
| ES-3 | Keine Spiele | keine Plattform hinzugefügt bzw. alle aus oder ohne Spiele; keine manuellen Spiele | Fläche „Keine Spiele gefunden“ | Fläche „Keine Spiele“ + [Zum Desktop] |
| ES-4 | Hinzugefügte Quelle nicht gefunden / Fehler | Adapter einer **hinzugefügten** Plattform `NotInstalled` oder `Error(code)`, die Bibliothek ist aber nicht leer | Banner + Badge an „Quellen“ + Spielstatus `unavailable` | Hinweis in der Topbar, Spielstatus `unavailable` |
| ES-5 | Leer nach Suche/Filter | Treffermenge 0, Bibliothek nicht leer | „Keine Spiele …“ + [Filter zurücksetzen] | wie Desktop, Fokus auf [Filter zurücksetzen] |
| ES-6 | Favoriten leer | Filter Favoriten aktiv, 0 Favoriten | eigener Text (§3.6) | Shelf „Favoriten“ ausgeblendet |
| ES-7 | Spielzeit `null` | keine ICHI-Session für das Spiel | „Noch keine Spielzeit erfasst“ (§4) | gleich |
| ES-8 | Sortierung mit wenig Daten | Sortierung nach Spielzeit oder „zuletzt gespielt“, viele `null` | Gruppe „ohne Daten“ am Ende + Hinweis | gleich (nur Bibliothek) |
| ES-9 | Weiterspielen leer | kein Spiel mit `lastPlayedAt` | Leiste ausgeblendet | Shelf ausgeblendet, Fokus-Einstieg §6 |
| ES-10 | Datenbank nur lesbar | `app_status().dbReadOnlyReason` = `BACKUP_FAILED` oder `DB_NEWER_VERSION` (ADR-0005) | dauerhafter Banner (§3.7) | `warning`-Icon in der Topbar (nach T1) |

---

## 3. Bibliothek und Quellen

### 3.1 ES-1 Erststart (Desktop)

Ersetzt die frühere Fassung mit vorausgewählten Quellen (ADR-0016, A2). Eingelesen wird nur, was der Nutzer einzeln hinzufügt.

```
┌──────────────────────────────────────────────────────────────────┐
│                         ━━━━━━  (Signet, accent)                 │
│                     Willkommen bei ICHI                          │
│   Füge die Plattformen hinzu, deren Spiele ICHI zeigen soll.     │
│   Alles bleibt auf diesem PC.                                    │
│                                                                  │
│   AUF DIESEM PC GEFUNDEN                                         │
│   Steam        D:\Steam                          [Hinzufügen]    │
│   GOG GALAXY   C:\Program Files (x86)\GOG Galaxy [Hinzufügen]    │
│                                                                  │
│   [Andere Plattform hinzufügen …]   [Spiel hinzufügen …]         │
│                                                                  │
│                    [ Weiter zur Bibliothek ]                     │
└──────────────────────────────────────────────────────────────────┘
```

- **Vorschläge** kommen aus `source_suggestions()` (nur erkannte, nicht hinzugefügte Plattformen). Jede Zeile hat einen eigenen [Hinzufügen]; der Nutzer bestätigt jeden Vorschlag einzeln. Nach dem Klick steht in der Zeile „wird eingelesen …“, danach „hinzugefügt · {n} Spiele“.
- **Keine Vorschläge:** Der Abschnitt „Auf diesem PC gefunden“ entfällt ersatzlos. Es gibt **keinen** Text „nicht gefunden“ und keinen Hinweis auf fehlende Launcher.
- **[Andere Plattform hinzufügen …]** öffnet Einstellungen › Quellen (Gruppe „Weitere Plattformen“, sources-and-manual-games.md §3).
- **[Spiel hinzufügen …]** startet den Ablauf für manuelle Spiele (sources-and-manual-games.md §4).
- **[Weiter zur Bibliothek]** ist immer aktiv und beendet das Onboarding (persistiert, RQ-ES6), auch ohne hinzugefügte Plattform. Danach gilt ES-2 bzw. ES-3.
- **Upgrade** mit vorhandenen Steam-Daten (Q0): kein Onboarding; Steam gilt als hinzugefügt.
- **Fokus** (Tastatur): erster [Hinzufügen], sonst [Weiter zur Bibliothek].

### 3.2 ES-2 Erster Import läuft

- **Desktop:**
  - Unter der Toolbar läuft die ProgressLine (indeterminiert), daneben `caption`: „{Plattform} wird eingelesen …“, nach Abschluss „214 Spiele gefunden“ (3 s).
  - Das Raster zeigt **statische** Skeleton-Karten, erst nach 150 ms (kein Flackern bei schnellem Scan).
  - Ergebnisse erscheinen pro Quelle, sobald deren Snapshot fertig ist. Ein Live-Zähler pro Spiel ist nicht vorgesehen, weil ADR-0006 mit Snapshots arbeitet; die Karten kommen in Blöcken.
- **Fullscreen:** ProgressLine in der Topbar. Der Fokus liegt auf dem ersten Skeleton und wandert auf das echte Element, sobald es da ist (Fokuswiederherstellung nach Index).
- **Timeout** (`error{SCAN_TIMEOUT}`): Es gilt ES-4 bzw. ES-3, wenn danach gar keine Spiele existieren.

### 3.3 ES-3 Keine Spiele

| Variante | Überschrift | Text | Primär | Sekundär |
|---|---|---|---|---|
| keine Plattform hinzugefügt, keine manuellen Spiele (Onboarding abgeschlossen) | Noch keine Spiele | Füge eine Plattform oder ein Spiel hinzu. | [Plattform hinzufügen …] | [Spiel hinzufügen …] |
| Plattformen hinzugefügt, aber alle ausgeschaltet | Keine Quelle aktiv | Schalte eine Quelle ein oder füge ein Spiel hinzu. | [Quellen öffnen] | [Spiel hinzufügen …] |
| Quellen aktiv, aber ohne Spiele | Keine Spiele gefunden | {Plattformen} melden derzeit keine Spiele. | [Erneut einlesen] | [Spiel hinzufügen …] |
| einzige hinzugefügte Plattform nicht mehr gefunden, keine Spiele in der DB | {Plattform} nicht gefunden | {Plattform} wurde im gewählten Ordner nicht gefunden. | [Ordner ändern …] | [Spiel hinzufügen …] |
| alle aktiven Quellen im Fehler und keine Spiele in der DB | Spiele konnten nicht eingelesen werden | {Quelle}: {Fehlertext aus Katalog}. | [Erneut versuchen] | [Details] |
| nur technische Komponenten vorhanden (Einstellung aus, creative-foundation.md §4.7) | Keine Spiele gefunden | {Quelle} hat nur technische Komponenten ({n}), z. B. Steamworks Common Redistributables. Installiere ein Spiel, dann erscheint es hier. | [Erneut einlesen] | [Technische Komponenten anzeigen] |
| nur vom Nutzer ausgeblendete Spiele (`hidden`) | Alle Spiele sind ausgeblendet | – | [Ausgeblendete anzeigen] | – |
| nur ausgeblendete Einträge beider Arten | Alle Einträge sind ausgeblendet | {m} ausgeblendete Spiele und {n} technische Komponenten. | [Ausgeblendete anzeigen] | [Technische Komponenten anzeigen] |

- **[Technische Komponenten anzeigen]** schaltet die Einstellung direkt um (es ist kein Umweg über die Einstellungen nötig). Danach erscheint ein Toast „Technische Komponenten werden angezeigt. Ändern unter Einstellungen › Darstellung.“
- Technische Komponenten machen die Bibliothek **nicht** „nicht leer“. Gibt es nur sie, gilt ES-3 und nicht ES-1/ES-2.
- Maßgeblich ist die **wirksame** Einstufung (creative-foundation.md §4.7.1): Ein manuell als Spiel eingestufter Eintrag beendet ES-3. Markiert der Nutzer das letzte sichtbare Spiel als technisch, greift ES-3 sofort.
- O-TC1 (im Fullscreen nie sichtbar) und O-TC2 (kein Start, keine Sessions, keine Spielzeit) sind vom Projektverantwortlichen entschieden (2026-12-08). Die Texte dieses Abschnitts bleiben unverändert, auch der Hinweistext für nicht startbare Einträge (creative-foundation.md §4.7).

- Texte nennen nur hinzugefügte Plattformen (`{Plattformen}` = aufgezählte aktive Plattformen, „und“ vor der letzten).
- Nicht installierte Spiele (E2 neu) machen die Bibliothek „nicht leer“. Ist der Filter „Installiert“ an und bleibt nichts übrig, gilt ES-5 (Filter).
- **Fullscreen** (alle Varianten): Überschrift „Keine Spiele“, Text „Richte deine Spiele am Desktop ein.“, Primärbutton [Zum Desktop] mit Fokus. Es gibt keine Verwaltung im Fullscreen.

### 3.4 ES-4 Hinzugefügte Quelle nicht gefunden oder Fehler (Bibliothek nicht leer)

- Gilt **nur für hinzugefügte Plattformen** (ADR-0016). Eine nicht hinzugefügte Plattform hat keinen Status und erzeugt nichts davon.
- Ein fehlgeschlagener Scan **ändert keine Installationen** (ADR-0006). Die zuletzt bekannten Spiele bleiben sichtbar. Spiele dieser Quelle bekommen den Status `unavailable`, sofern der Core das so ableitet (ADR-0007, Priorität 4).
- **Desktop:**
  - **Badge `⚠`** am Navigationseintrag „Quellen“ bzw. in Einstellungen › Quellen.
  - **Banner** oben in der Bibliothek, einmal pro Fehlerereignis und schließbar:
    - Icon `danger` bzw. `warning`, Text: „{Quelle} konnte nicht gelesen werden. Die zuletzt bekannten Spiele bleiben sichtbar.“, Aktionen [Erneut versuchen] [Details].
    - Bei `NotInstalled` (hinzugefügt, Launcher nicht gefunden): „{Quelle} wurde im gewählten Ordner nicht mehr gefunden. Spiele aus {Quelle} lassen sich nicht starten.“, Aktion [Quellen öffnen].
  - **Zeile in Einstellungen › Quellen:** Status-Badge, Fehlertext, letzte erfolgreiche Einlesung („zuletzt eingelesen vor 2 Tagen“), [Erneut einlesen].
- **Fullscreen:** ein `warning`-Icon in der Topbar neben der Uhr, ohne Text und nicht fokussierbar. Das Game Center eines betroffenen Spiels erklärt es („Steam wurde nicht gefunden“, Konzept §7.1).
- **Fehlertexte** pro Adapter-Code:

  | Code | Text |
  |---|---|
  | `ADAPTER_UNAVAILABLE` | „ist nicht verfügbar.“ |
  | `SCAN_TIMEOUT` | „hat nicht rechtzeitig geantwortet.“ |
  | `INTERNAL` | „Interner Fehler beim Einlesen.“ |
  | `LIBRARYFOLDERS_MISSING` (Steam) | „Die Steam-Bibliotheksliste fehlt. Starte Steam einmal, damit sie neu angelegt wird, und danach ICHI.“ |
  | `LIBRARYFOLDERS_INVALID` (Steam) | „Die Steam-Bibliotheksliste ist beschädigt oder nicht lesbar. Starte Steam einmal, damit sie neu geschrieben wird, und danach ICHI.“ |
  | `MANIFESTS_UNREADABLE` (Epic, nicht T1) | „Die Installationsdaten von Epic Games sind nicht lesbar. Prüfe, ob der Epic Games Launcher installiert ist und ICHI auf seinen Datenordner zugreifen darf.“ |
  | sonstige | „Unbekannter Fehler ({code}).“ |

  - Die drei neuen Codes sind **vollständige Sätze** und nennen die Quelle selbst; sie werden nicht hinter „{Quelle}“ gesetzt. Sie stammen aus ADR-0006 (Steam: kein Rückfall auf „nur Steam-Root“; Epic: Ordner vorhanden, aber nicht lesbar).
  - **T1 (Banner ohne Aktionen):** Das Banner zeigt den Codetext und darunter „Die zuletzt bekannten Spiele bleiben sichtbar.“ Es hat keine Buttons; es ist nur schließbar. [Erneut versuchen] und [Details] kommen erst mit der Einlese-Aktion nach T1. Die Texte verweisen deshalb auf einen Neustart statt auf einen Button.
  - Die Hinweise „Starte Steam einmal …“ sind ein Rat ohne Zusage. Dass Steam die Datei beim Start neu schreibt, ist nicht von ICHI geprüft **[A]**. Sollte S4 bzw. T1 etwas anderes zeigen, entfällt der zweite Satz.

  **[A-ES3]** Die Code-Liste in ADR-0003 ist nicht abschließend. Der Katalog wächst mit T1, und jeder neue Code braucht einen Text hier.
- **„Zuletzt eingelesen vor …“** stammt aus `lastSuccessAt` des Adapter-Status (ADR-0006).

### 3.5 ES-5 Leer nach Suche oder Filter

| Fall | Text | Aktionen |
|---|---|---|
| nur Suche | Keine Spiele für „{Begriff}“. | [Suche leeren] |
| nur Filter | Keine Spiele mit diesen Filtern. | [Filter zurücksetzen] |
| Suche + Filter | Keine Spiele für „{Begriff}“ mit diesen Filtern. | [Filter zurücksetzen] (primär), [Suche leeren] |

- **Zusatzzeile bei ausgeblendeten Treffern** (nur bei Suche, Treffermenge 0):
  - Passen technische Komponenten zum Suchbegriff und die Einstellung ist aus: „{n} technische Komponente(n) passen zur Suche.“ [Technische Komponenten anzeigen].
  - Passen vom Nutzer ausgeblendete Spiele (Soll): „{m} ausgeblendete(s) Spiel(e) passen zur Suche.“ [Ausgeblendete anzeigen].
  - Gibt es Treffer, entfällt die Zeile; ausgeblendete Einträge werden dann nicht erwähnt.
  - **Fullscreen:** keine Zusatzzeile (keine Suche, technische Komponenten nie sichtbar).
- Der Zähler zeigt „0 von 412“. Er zählt nur sichtbare Einträge und nie technische Komponenten bei ausgeschalteter Einstellung. Die Weiterspielen-Leiste ist ausgeblendet, solange gesucht oder gefiltert wird (Konzept §4.2).
- Keine Vorschläge wie „Meintest du …“ im MVP.
- **Fullscreen:** Es gibt keine Suche (Konzept A-10). Leer kann das Raster nur nach Filter sein: „Keine Spiele mit diesen Filtern.“, [Filter zurücksetzen] mit Fokus. Nach dem Zurücksetzen liegt der Fokus auf dem ersten Element des Rasters.

### 3.6 ES-6 Favoriten leer

- **Desktop** (Filter „Favoriten“ aktiv): Überschrift „Noch keine Favoriten“, Text „Markiere Spiele mit ☆ in den Spieldetails oder per Rechtsklick.“, Aktion [Filter zurücksetzen].
- **Fullscreen:** Die Shelf „Favoriten“ wird nicht gerendert (§6).

---

### 3.7 ES-10 Datenbank nur lesbar (ADR-0005)

Die App läuft, zeigt den gespeicherten Stand, speichert aber nichts. Quelle ist `app_status().dbReadOnlyReason`.

- **Desktop-Banner:**
  - Er steht oben im Inhaltsbereich, auf **jeder** Seite (nicht nur in der Bibliothek), mit Icon `warning`.
  - Er ist **nicht schließbar**. Begründung: Der Zustand gilt für die ganze Sitzung, und jede weitere Aktion bleibt ungespeichert. Ein geschlossener Banner würde Datenverlust verschleiern.
  - Er hat **keine Aktionen** (T1).
  - Er steht über allen anderen Bannern. ES-4-Banner erscheinen darunter.
  - Er ist eine `status`-Region (höflich, einmal beim Start angesagt), nicht `alert`.
- **Texte:**

  | `dbReadOnlyReason` | Überschrift | Text |
  |---|---|---|
  | `BACKUP_FAILED` | Nur-Lese-Modus | „ICHI konnte vor einem Update der Datenbank keine Sicherung anlegen und hat deshalb nichts verändert. Bis zum nächsten erfolgreichen Start werden keine Änderungen gespeichert, auch keine Spielzeit. Prüfe, ob auf dem Laufwerk genug Speicherplatz frei ist, und starte ICHI neu.“ |
  | `DB_NEWER_VERSION` | Nur-Lese-Modus | „Deine Daten stammen von einer neueren ICHI-Version. Damit sie nicht beschädigt werden, öffnet diese Version sie nur zum Lesen und speichert keine Änderungen, auch keine Spielzeit. Installiere die neuere Version, um normal weiterzuarbeiten.“ |
  | unbekannter Wert | Nur-Lese-Modus | „ICHI kann die Datenbank nur lesen. Änderungen werden nicht gespeichert ({code}).“ |

- Der Hinweis auf den Speicherplatz bei `BACKUP_FAILED` ist ein Rat, keine Diagnose **[A]**. Liefert der Core später einen genaueren Grund, ersetzt er den Satz.
- **Fullscreen** (nach T1): das `warning`-Icon in der Topbar wie bei ES-4. Der Text aus der Tabelle steht im Quick-Menü ganz oben, nicht fokussierbar.
- Die übrigen Leerzustände gelten unverändert auf Basis des gelesenen Stands. ES-1 erscheint im Nur-Lese-Modus nicht, weil ein Einlesen nicht gespeichert werden kann.

## 4. Spielzeit und „zuletzt gespielt“

### 4.1 Datenlage (ADR-0004/0015, P4)

- Es gibt zwei Spielzeiten, die **nie addiert** werden:
  - **Plattformwert** (`playtimePlatform`): von Steam (lokal `localconfig.vdf` und Konto), GOG, Ubisoft und EA.
  - **ICHI-Spielzeit** (`ichiPlaytimeMinutes`): Summe der ICHI-Sessions. Erfasst werden auch extern gestartete Spiele, aber **nur, solange ICHI läuft** (ADR-0007, E5).
- **Angezeigt** wird `playtimeMinutes`: der Plattformwert, wenn vorhanden, sonst die ICHI-Spielzeit. `playtimeSource` sagt, woher er kommt (`platform` / `ichi` / `null`).
- Epic, Battle.net und manuelle Spiele haben nur die ICHI-Spielzeit.
- `lastPlayedAt` = jüngster Wert aus Plattform und ICHI-Sessions (ADR-0004).
- Folge: Beim Erststart haben Spiele von Steam, GOG, Ubisoft und EA meist schon eine Spielzeit; Epic, Battle.net und manuelle Spiele nicht.

### 4.2 Texte

**Jeder angezeigte Wert nennt seine Quelle.** Suffix: „· laut {Plattform}“ bzw. „· in ICHI erfasst“.

| Datenlage | Game Center Metazeile | Game Center Fakten | Liste (Spalte) | Karte |
|---|---|---|---|---|
| Plattformwert vorhanden | „47 h gespielt laut Steam“ (≥ 1 h: ganze Stunden; < 1 h: „43 min …“) | Spielzeit: 47 h 12 min · laut Steam | 47 h (Tooltip und Screenreader: „laut Steam“) | – |
| zusätzlich ICHI-Spielzeit > 0 | unverändert | **eigene** Zeile „In ICHI erfasst: 3 h 10 min“ unter „Spielzeit“, nie eine Summe | – | – |
| nur ICHI-Spielzeit | „43 min in ICHI erfasst“ | Spielzeit: 43 min · in ICHI erfasst | 43 min (Tooltip „in ICHI erfasst“) | – |
| beide fehlen (ES-7) | – (entfällt) | Spielzeit: **Noch keine erfasst** ⓘ | leer | – |
| `lastPlayedAt` vorhanden | „zuletzt vor 2 Tagen“ (relativ bis 6 Tage, danach Datum „12.03.2025“) | Zuletzt gespielt: 12.03.2025, 21:40 | relativ / Datum | in der Weiterspielen-Leiste statt der Quelle |
| `lastPlayedAt` = `null` | – (entfällt) | Zeile entfällt | leer | – |

- **ⓘ-Hinweis bei ES-7** (Tooltip bzw. im Fullscreen Text im Detail-Sheet):
  - Steam, GOG, Ubisoft, EA: „{Plattform} hat für dieses Spiel noch keine Spielzeit gemeldet. ICHI erfasst die Spielzeit zusätzlich, während ICHI läuft.“
  - Epic Games, Battle.net: „{Plattform} gibt keine Spielzeit an ICHI weiter. ICHI erfasst sie, während ICHI läuft.“
  - Manuell: „ICHI erfasst die Spielzeit, während ICHI läuft.“
- **Spielzeit in Texten zu Reaktivierung (Q5) und Umstufung (§4.7.1)** meint immer die ICHI-Spielzeit und heißt dort „in ICHI erfasste Spielzeit“.
- **Technische Komponenten** (O-TC2, entschieden): Spielzeit und „Zuletzt gespielt“ entfallen auf allen Flächen, auch die Zeile „Spielzeit: Noch keine erfasst“. Wird ein Spiel als technisch markiert, bleibt seine erfasste Spielzeit gespeichert und erscheint nach der Rückkehr zu „Spiel“ wieder (creative-foundation.md §4.7.1).
- **Warum nicht „Noch nicht gespielt“:** Ohne Plattformwert kann ICHI nicht wissen, ob ein Spiel vor ICHI gespielt wurde. Der Text wäre für viele Bibliotheken falsch und verstößt gegen den Grundsatz „nichts Falsches anzeigen“. **[Vorschlag]** Der im Auftrag genannte Text „Noch nicht gespielt“ wird durch „Noch keine Spielzeit erfasst“ ersetzt (O-ES2).
- **Weniger als 1 min Spielzeit** (Session < 60 s): Die Session zählt, angezeigt wird „< 1 min“.
- **Fakten-Ausnahme:** „Spielzeit“ ist neben „Status“ die einzige Faktenzeile, die *mit* fehlendem Wert erscheint. Sie erklärt mit ⓘ, warum kein Wert da ist.

### 4.3 ES-8 Sortierung bei wenig Daten

- Die Sortieroptionen **Zuletzt gespielt** und **Spielzeit** sind **immer** wählbar. Ein Menü, dessen Einträge je nach Datenlage erscheinen oder verschwinden, verwirrt. Das ersetzt die Kickoff-Regel „ausblenden bei < 10 %“.
- Spiele mit `null` stehen **immer am Ende**, untereinander nach `sort_title` (A–Z), auch bei absteigender Sortierung.
- **Trenner:** Zwischen den Spielen mit Daten und denen ohne steht eine Zeile über die volle Breite, z. B. „Ohne Spielzeit · 380“ bzw. „Ohne Datum · 380“. Gezählt wird der **angezeigte** Wert, egal aus welcher Quelle (`type.label`, `text.tertiary`, 1 px `line.subtle`). Sie wird nicht gerendert, wenn eine der beiden Gruppen leer ist.
- **Hinweis über dem Raster**, nur wenn weniger als 20 % der sichtbaren Spiele Daten haben:
  - Spielzeit: „Spielzeit gibt es bisher für 3 von 412 Spielen.“
  - Zuletzt gespielt: analog.
  - Der Hinweis lässt sich schließen; das bleibt für diese Sortierung gespeichert.
- **Standardsortierung** **[Vorschlag]**: Name A–Z, da beim Erststart die Daten fehlen. Die Wahl des Nutzers wird gespeichert.
- **Fullscreen-Bibliothek:** dieselben Regeln. Der Trenner ist eine eigene Rasterzeile (nicht fokussierbar). Der Buchstaben-Index (`page.prev/next`) gibt es nur bei Sortierung nach Name.

---

## 5. ES-9 Weiterspielen leer (Desktop)

- **Inhalt der Leiste:** Spiele mit `lastPlayedAt`, absteigend, höchstens eine Zeile (so viele, wie in die Breite passen, max. 12).
- **Leer:** Die Leiste samt Überschrift wird **nicht gerendert**, ohne Platzhalter. Die Bibliothek beginnt dann direkt mit „Alle Spiele · 412“.
- **1–3 Einträge:** linksbündig in Kartengröße S. Es gibt kein Strecken und kein Auffüllen.
- **Erscheinen zur Laufzeit** (nach dem ersten `session_ended`): Die Leiste blendet ein (`motion.base`, Opacity). Der Inhalt darunter verschiebt sich; die Scrollposition wird so korrigiert, dass das Element unter dem Fokus bzw. der Maus an seiner Stelle bleibt (Scroll-Anker).

## 6. ES-9 Weiterspielen leer (Fullscreen-Home)

**Shelf-Reihenfolge:** Weiterspielen → Favoriten → Alle Spiele. Leere Shelves werden nicht gerendert; „Alle Spiele“ ist leer nur bei ES-3.

| Datenlage | Sichtbare Shelves | Fokus-Einstieg | Infozone / Backdrop |
|---|---|---|---|
| Weiterspielen ≥ 1 | Weiterspielen, (Favoriten), Alle Spiele | Weiterspielen[0] | fokussiertes Spiel |
| Weiterspielen leer, Favoriten ≥ 1 | Favoriten, Alle Spiele | Favoriten[0] | fokussiertes Spiel |
| beide leer | Alle Spiele | Alle Spiele[0] | fokussiertes Spiel |
| Bibliothek leer | keine | [Zum Desktop] (ES-3) | Backdrop `bg.canvas`, Horizontlinie bleibt sichtbar |

- **Die oberste sichtbare Shelf steht auf der Horizontlinie.** Fehlt Weiterspielen, rückt die nächste Shelf nach oben; es gibt keine leere Zeile.
- **Shelf erscheint zur Laufzeit** (z. B. nach der Rückkehr aus dem ersten Spiel):
  - Der Fokus bleibt auf dem Spiel und in der Shelf, von der aus gestartet wurde (Fokuswiederherstellung über `shelfId` + `gameId`, Konzept §6.5). Er springt **nicht** in die neue Weiterspielen-Shelf.
  - Die neue Shelf wird oberhalb eingefügt; die fokussierte Shelf bleibt auf der Horizontlinie.
  - Erst beim nächsten Einstieg in Home ist Weiterspielen[0] der Default.
- **Weiterspielen wird leer zur Laufzeit** (theoretisch, z. B. durch Ausblenden): Wie beim Entfernen eines Elements greift die Fokusregel nach Index, danach die nächste Shelf.
- **Hinweisleiste:** unverändert. Im Leerzustand ES-3 nur `Ⓐ Zum Desktop · ☰ Menü`.

---

## 7. Anforderungen an Architect und Core

| # | Anforderung | Grund |
|---|---|---|
| RQ-ES1 | Ein Status „Scan läuft“ pro Adapter in `adapter_status_changed` (z. B. `scanning: bool` neben `Available/NotInstalled/Error`) | ES-2 und „Erneut einlesen“ brauchen einen Ladezustand pro Quelle |
| RQ-ES2 | Optional: `Available{root}` als Anzeigepfad an die UI | ES-1 („gefunden · D:\Steam“); entfällt sonst |
| RQ-ES3 | Vollständiger Katalog der Adapter-Fehlercodes | Texte für ES-3 und ES-4 |
| RQ-ES4 | `last_successful_scan_at` pro Adapter | „zuletzt eingelesen vor …“ in ES-4 |
| RQ-ES5 | ~~`sources_available`~~ → ersetzt durch `source_list()` und `source_suggestions()` (ADR-0016) | Onboarding, nur hinzugefügte Plattformen in Texten |
| RQ-ES6 | Ein Kennzeichen „Erststart abgeschlossen“ (persistiert) | ES-1 erscheint nur einmal; danach ES-3 |

**Stand laut Abgleich des Architekten** (README der ADRs, 2026-12-08):

| RQ | Stand |
|---|---|
| RQ-ES1 | ADR-0006: `scanning: bool` im Status-DTO |
| RQ-ES2 | Umsetzung: `root` aus `detect()`, Anzeige nur lokal (ADR-0012) |
| RQ-ES3 | Umsetzung: Enum `ErrorCode` (ADR-0003), Katalog entsteht mit T1 |
| RQ-ES4 | ADR-0006: `lastSuccessAt` |
| RQ-ES5 | ADR-0016: `source_list()`, `source_suggestions()` |
| RQ-ES6 | Umsetzung: Tabelle `setting` (ADR-0005) |

---

## 8. Offene Punkte

| # | Frage | Empfehlung |
|---|---|---|
| O-ES1 | ~~Erststart: Einlesen nach Bestätigung?~~ | entschieden durch ADR-0016: Einlesen nur nach [Hinzufügen] je Plattform |
| O-ES2 | Text bei Spielzeit `null`: „Noch keine Spielzeit erfasst“ statt „Noch nicht gespielt“ | „Noch keine Spielzeit erfasst“ |
| O-ES3 | Hängt am Ergebnis von S4 (`LastPlayed`): Ist die Weiterspielen-Shelf beim Erststart für Steam gefüllt? | Design deckt beide Fälle ab; keine Entscheidung nötig |

---

## 9. Akzeptanzkriterien

| # | Kriterium |
|---|---|
| **AK-ES1** | Erststart mit erkanntem Steam: Die Willkommensfläche zeigt Steam als Vorschlag mit [Hinzufügen]; ohne Klick wird nichts eingelesen. Nicht erkannte Plattformen erscheinen weder als Zeile noch im Text |
| **AK-ES2** | Kein Launcher erkannt: kein Abschnitt „Gefunden“, kein Text „nicht gefunden“, keine Warnung; [Andere Plattform hinzufügen …], [Spiel hinzufügen …] und [Weiter zur Bibliothek] sind da |
| **AK-ES3** | Ein Scan, der < 150 ms dauert, zeigt kein Skeleton |
| **AK-ES4** | Ein fehlgeschlagener Scan mit bestehender Bibliothek: Die Spiele bleiben sichtbar, an „Quellen“ steht `⚠`, das Banner nennt die Quelle, und es erscheint kein modaler Dialog |
| **AK-ES5** | Fullscreen mit leerer Bibliothek: Der Fokus liegt auf [Zum Desktop], `back` folgt den Wurzelregeln, und AK-F1 (genau ein Fokus) ist erfüllt |
| **AK-ES6** | Leere Suche bzw. leerer Filter: Der Text unterscheidet Suche, Filter und beides. Der Zähler zeigt „0 von N“, und der Primärbutton stellt eine nicht leere Ansicht her |
| **AK-ES7** | Für kein Spiel erscheinen „0 h“, „0 min“, „—“, „Unbekannt“ oder „Noch nicht gespielt“. Nur wenn Plattformwert und ICHI-Spielzeit fehlen, steht „Noch keine erfasst“ mit dem ⓘ-Text der Plattform |
| **AK-ES8** | Sortierung nach Spielzeit absteigend mit 3 Spielen mit Daten und 409 ohne: Die 3 stehen oben, dann folgt der Trenner, dann 409 Spiele A–Z. Der Hinweis „Spielzeit gibt es bisher für 3 von 412 Spielen.“ ist sichtbar |
| **AK-ES9** | Ohne `lastPlayedAt`-Daten gibt es im Desktop weder die Weiterspielen-Leiste noch ihre Überschrift oder Leerfläche |
| **AK-ES10** | Fullscreen-Home ohne Weiterspielen und ohne Favoriten: „Alle Spiele“ steht auf der Horizontlinie, und der Fokus liegt auf „Alle Spiele“[0] |
| **AK-ES11** | Nach Rückkehr aus dem ersten Spiel (Weiterspielen erscheint neu) liegt der Fokus auf dem Spiel in der Shelf, aus der gestartet wurde, und diese Shelf bleibt auf der Horizontlinie |
| **AK-ES12** | Alle Leerzustands-Texte, Banner und Badges nennen nur hinzugefügte Plattformen. Ohne hinzugefügte Plattform gibt es kein `⚠` an „Quellen“ |
| **AK-ES13** | Steam mit nur Steamworks Common Redistributables installiert, Einstellung aus: ES-3 „Keine Spiele gefunden“ mit Nennung der technischen Komponenten und [Technische Komponenten anzeigen]. Ein Klick darauf zeigt den Eintrag mit dem Badge „Technisch“ |
| **AK-ES14** | Suche ohne Treffer, aber mit passender technischer Komponente: Die Zusatzzeile nennt die Anzahl. Mit mindestens einem Treffer gibt es keine Zusatzzeile |
| **AK-ES15** | Fullscreen mit nur technischen Komponenten: Leerzustand „Keine Spiele“ mit Fokus auf [Zum Desktop] |
| **AK-ES16** | (nicht T1) Nur Steamworks Common Redistributables installiert, Eintrag manuell als Spiel eingestuft: kein ES-3, weder im Desktop noch im Fullscreen; der Eintrag hat die Faktenzeile „Spielzeit: Noch keine erfasst“ |
| **AK-ES17** | `dbReadOnlyReason = BACKUP_FAILED`: Der Banner „Nur-Lese-Modus“ zeigt den BACKUP_FAILED-Text auf jeder Desktop-Seite. Er hat weder Schließen-Button noch Aktionen |
| **AK-ES18** | `dbReadOnlyReason = DB_NEWER_VERSION`: Der Banner zeigt den DB_NEWER_VERSION-Text. Er ist ebenfalls nicht schließbar und ohne Aktionen |
| **AK-ES19** | Liegt gleichzeitig ein ES-4-Fehler vor, steht der Nur-Lese-Banner oben und der ES-4-Banner darunter. Ohne `dbReadOnlyReason` erscheint kein Nur-Lese-Banner |
| **AK-ES20** | Der Banner ist eine `status`-Region und wird beim Start einmal angesagt. Er nimmt keinen Fokus und ist per Tab nicht erreichbar, weil er nichts Bedienbares enthält |
| **AK-ES21** | Steam-Spiel mit 47 h laut Steam und 3 h in ICHI: Fakten zeigen „47 h 12 min · laut Steam“ und eine eigene Zeile „In ICHI erfasst: 3 h 10 min“; nirgends erscheint 50 h. Epic-Spiel mit ICHI-Spielzeit: „· in ICHI erfasst“ |
