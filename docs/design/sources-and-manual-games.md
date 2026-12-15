# Quellen und manuelle Spiele (Desktop)

**Rolle:** Creative Director · **Stand:** 2026-12-10 · **Status:** Spezifikation, nicht implementiert
**Bezug:** ADR-0016 (Accepted, Q0–Q6, O-16-1) · ADR-0015 (Konto, nur verwiesen) · ADR-0014 (SteamGridDB) · ADR-0010 (Artwork-Rang) · ADR-0011 (Dialoge im Core) · E1, E2 neu, E3, E5, E7 neu · [creative-foundation.md](creative-foundation.md) · [empty-states.md](empty-states.md) · [artwork-change.md](artwork-change.md)

**Umfang:** Plattformen entdecken, hinzufügen (auch mit eigenem Pfad), ein- und ausschalten, entfernen; manuelle Spiele hinzufügen, bearbeiten, entfernen, inklusive SteamGridDB-Identifikation; Hinweis O-16-1. Nur Desktop. Der Fullscreen hat keine Verwaltung.
**Nicht hier:** Kontoanbindung (Anmelden, Sync, Trennen, ADR-0015): [account-connection.md](account-connection.md).

---

## 1. Grundsätze

1. **Keine Plattform ist Pflicht.** Nicht hinzugefügte Plattformen erzeugen keine Warnung, keinen Badge, keinen Leerzustandstext und keinen Fehler (A1). „Nicht installiert“ oder „nicht gefunden“ steht nur bei Plattformen, die der Nutzer hinzugefügt hat.
2. **Vorschlagen, nicht aktivieren.** Erkannte Launcher erscheinen als Vorschlag mit eigenem Button [Hinzufügen]. Nichts wird ohne diesen Klick eingelesen (A2). Vorschläge erzeugen keinen Badge und keinen Toast.
3. **Nichts geht verloren.** Ausschalten und Entfernen blenden aus, löschen aber weder Dateien noch Daten (A8). Jeder Text sagt das ausdrücklich.
4. **Begriffe in der UI:**

| Begriff | Bedeutung | Technisch |
|---|---|---|
| **Plattform** | Steam, Epic Games, GOG, Ubisoft Connect, Battle.net, EA app | `platform_source.platform` |
| **Quelle** | eine Plattform oder „Manuell“; erscheint als Badge an der Karte | `platform` inkl. `local` |
| **Manuell** | vom Nutzer hinzugefügte Spiele (Exe). Bisher in der UI „Lokal“; umbenannt, weil „lokal“ jetzt die lokale Erkennung einer Plattform meint | `platform = 'local'` |
| **Installierte Spiele erkennen** | lokale Erkennung einer Plattform | `local_enabled` |
| **Konto** | Kontoanbindung einer Plattform (ADR-0015) | `account_enabled` |

- Es erscheinen nur Plattformen, deren Adapter der Build enthält. Andere werden ersatzlos weggelassen, ohne „bald verfügbar“.

## 2. Einstieg und Navigation

- Die Navigation bleibt unverändert: Bibliothek · Quellen (Abkürzung zu Einstellungen › Quellen) · Einstellungen.
- Der Badge `⚠` an „Quellen“ erscheint nur bei Fehlern **hinzugefügter** Plattformen (empty-states.md ES-4). Vorschläge erzeugen keinen Badge.
- **Spiel hinzufügen …** ist erreichbar über:
  - die Bibliothek-Toolbar (Icon-Button `plus`, Tooltip „Spiel hinzufügen …“, Tastenkürzel Ctrl+N)
  - Einstellungen › Quellen › Manuell
  - die Leerzustände ES-1 und ES-3

## 3. Einstellungen › Quellen

```
┌ Quellen ─────────────────────────────────────────────────────────────┐
│ HINZUGEFÜGT                                                           │
│ Steam                                             214 Spiele      [⋯] │
│   Installierte Spiele erkennen                                 [ ●]  │
│   Ordner: D:\Steam · automatisch erkannt                              │
│   zuletzt eingelesen vor 2 Tagen                  [Erneut einlesen]   │
│   Konto: nicht verbunden                          [Verbinden …]       │
│ ───────────────────────────────────────────────────────────────────── │
│ AUF DIESEM PC GEFUNDEN                                                │
│ GOG GALAXY    C:\Program Files (x86)\GOG Galaxy  [Nicht jetzt] [Hinzufügen] │
│ ───────────────────────────────────────────────────────────────────── │
│ WEITERE PLATTFORMEN                                                   │
│ Epic Games                                              [Hinzufügen …] │
│ Ubisoft Connect                                         [Hinzufügen …] │
│ ───────────────────────────────────────────────────────────────────── │
│ MANUELL                                                               │
│ 12 Spiele  [In der Bibliothek zeigen]               [Spiel hinzufügen …] │
└───────────────────────────────────────────────────────────────────────┘
```

- **Gruppen** (leere Gruppen entfallen samt Überschrift): Hinzugefügt · Auf diesem PC gefunden · Weitere Plattformen · Manuell (immer sichtbar).
- **Reihenfolge** innerhalb der Gruppen: E3 (Steam, Epic Games, GOG, Ubisoft Connect, Battle.net, EA app).
- **„Weitere Plattformen“** ist neutral: nur Name und [Hinzufügen …], kein „nicht gefunden“, kein Warnsymbol.

### 3.1 Hinzufügen

| Weg | Ablauf |
|---|---|
| Vorschlag [Hinzufügen] | sofort `source_add(platform)`, ohne Dialog. Die Zeile wandert nach „Hinzugefügt“, zeigt „wird eingelesen …“ und danach die Spielanzahl. Toast „{Plattform} hinzugefügt · {n} Spiele“ |
| Weitere [Hinzufügen …] | Menü: „Installierte Spiele auf diesem PC …“ (weiter wie hier) · „Nur mit Konto …“ (account-connection.md §3; A4; `source_add(platform, mode: 'accountOnly')`, `local_enabled = false`). Ordnerdialog des Core, Titel „Ordner von {Plattform} wählen“. Gültig → wie oben. Ungültig (`SOURCE_PATH_INVALID`) → Inline-Text unter der Zeile, nichts gespeichert |
| Vorschlag [Nicht jetzt] | blendet den Vorschlag bis zum nächsten Start von ICHI aus (Q4). Die Plattform steht bis dahin unter „Weitere Plattformen“ |

- Neu lokal hinzugefügte Plattformen haben „Installierte Spiele erkennen“ an. Eine nur per Konto hinzugefügte Plattform zeigt den Schalter aus; ihn einzuschalten fragt nach dem Ordner, wenn keiner erkannt ist.
- Text bei `SOURCE_PATH_INVALID`: „In diesem Ordner wurde {Plattform} nicht gefunden. Wähle den Ordner, in dem {Plattform} installiert ist.“

### 3.2 Zeile einer hinzugefügten Plattform

- **Konto:** Zeile nach account-connection.md §2.
- **Kopf:** Name, Spielanzahl (aus `library_list` abgeleitet, RQ-SM4; „214 Spiele“, darunter ggf. „+ 3 technische Komponenten (ausgeblendet)“, §4.7 Grundkonzept), `⋯`.
- **Status** (SourceStatusRow): ok · wird eingelesen … · Fehler (Katalog empty-states.md §3.4) · „{Plattform} wurde im gewählten Ordner nicht mehr gefunden.“ (`not_installed` = hinzugefügt, nicht gefunden) mit [Ordner ändern …].
- **Ordner:** „{Pfad} · automatisch erkannt“ bzw. „{Pfad} · von dir gewählt“.
- **Schalter „Installierte Spiele erkennen“** (`local_enabled`): wirkt sofort, ohne Dialog.
  - Aus → Toast „Spiele von {Plattform} werden ausgeblendet. Es wurde nichts gelöscht.“ [Rückgängig]. Ausgeblendet wird nur, was keine aktive Seite (lokal oder Konto) mehr trägt.
  - Ist auch das Konto aus bzw. nicht verbunden, steht in der Zeile „Ausgeschaltet“ statt des Status.
- **`⋯`-Menü:** Erneut einlesen · Ordner ändern … · Erkannten Ordner verwenden (nur bei „von dir gewählt“ und erkanntem Launcher) · Entfernen …

### 3.3 Entfernen

```
Steam entfernen?
ICHI liest Steam nicht mehr ein und blendet die 214 Spiele aus.
Installierte Spiele, Spielzeit und Artwork bleiben erhalten. Fügst du
Steam später wieder hinzu, ist alles wieder da.

[✓] Zugangsdaten des Steam-Kontos löschen          (nur bei verbundenem Konto)
                                        [Abbrechen]  [Entfernen]
```

- Fokus startet auf [Abbrechen]; Esc bricht ab.
- Die Checkbox erscheint nur bei verbundenem Konto und ist **standardmäßig an** (Q4). Sie kommt erst mit ADR-0015 Stufe 0. Darunter in `caption`: „Synchronisierte Bibliotheksdaten bleiben in beiden Fällen erhalten.“
- Danach steht die Plattform wieder unter „Gefunden“ bzw. „Weitere Plattformen“. Toast „Steam entfernt. Es wurde nichts gelöscht.“ (ohne Rückgängig; erneutes Hinzufügen stellt alles wieder her).
- Kein Text erwähnt Deinstallation; ICHI löscht nie Dateien.

## 4. Manuelle Spiele

### 4.1 Hinzufügen

1. **Datei wählen:** „Spiel hinzufügen …“ öffnet sofort den Dateidialog des Core (Filter `*.exe`, Q3). Abbrechen → nichts passiert, kein Dialog.
2. **Dialog „Spiel hinzufügen“** (modal, 640 px):

```
Spiel hinzufügen
Datei     D:\Games\Celeste\Celeste.exe                 [Andere Datei …]

Welches Spiel ist das?                             (nur mit SteamGridDB)
[ Celeste                                  ] [Suchen]
  ● [▯] Celeste              ✓ verifiziert
  ○ [▯] Celeste Classic
  ○ [▯] Celeste 64
  ○ Keines davon

Titel     [ Celeste                                  ]
▸ Erweitert  (Startparameter, Arbeitsordner, Installationsordner)

                         [Abbrechen]  [Als „Celeste“ hinzufügen]
```

- **Suchbegriff:** vom Core vorgeschlagen (`ProductName` der Exe, sonst Ordner- bzw. Dateiname). Beim Öffnen läuft **eine** Suche automatisch; danach nur per Enter bzw. [Suchen] (wie artwork-change.md §4.2).
- **Treffer** mit Name, Cover-Vorschau und Badge „✓ verifiziert“. Reihenfolge der API. Die Vorschau lädt je Treffer nach (`sgdb_candidate_preview`), nur für die ersten 6; sonst und bis sie da ist, steht ein neutraler Platzhalter in Coverform, nie ein Fehler.
  - Genau ein Treffer: vorausgewählt (Q1).
  - Mehrere Treffer: keiner vorausgewählt; der Nutzer wählt (A6).
  - „Keines davon“ ist immer die letzte Option.
- **Bestätigung im Button (Q1):** Der Primärbutton nennt die Wahl: „Als „{Name}“ hinzufügen“ bzw. „Ohne Zuordnung hinzufügen“. Gespeichert wird erst mit diesem Klick.
- **Titel:** übernimmt den Namen des gewählten Treffers, sonst den Suchbegriff; jederzeit editierbar. Leer → Button deaktiviert.
- **Erweitert** (eingeklappt):
  - Startparameter (eine Zeile, max. 1.024 Zeichen; Zähler ab 900)
  - Arbeitsordner (Standard „Ordner der Datei“) [Ändern …]
  - Installationsordner (Standard „Ordner der Datei“) [Ändern …], Hinweis in `caption`: „ICHI erkennt das laufende Spiel an Programmen in diesem Ordner.“
- **SteamGridDB nicht aktiv oder ohne Key:** Statt der Trefferliste steht in `caption`: „Mit SteamGridDB erkennt ICHI das Spiel und lädt passende Bilder.“ [Einrichten …] (→ Einstellungen › Artwork). Das Hinzufügen funktioniert vollständig.
- **SteamGridDB nicht erreichbar:** „SteamGridDB ist gerade nicht erreichbar. Du kannst die Zuordnung später unter „Artwork ändern“ nachholen.“ Kein Fehlerton, kein Blockieren.

3. **Nach dem Hinzufügen:** Dialog schließt, die Karte erscheint in der Bibliothek, der Fokus liegt darauf, Toast „{Titel} hinzugefügt“.
   - Mit Zuordnung lädt der Core automatisch Cover, Hero, Logo und Icon (Q2, Rang 3 „Automatisch · SteamGridDB“). Bis dahin Fallback; Bilder blenden ein, sobald sie da sind. Fehlende Typen bleiben Fallback, ohne Hinweis.
   - **Reaktivierung (Q5):** Antwort `reactivated` → Toast „{Titel} ist wieder in deiner Bibliothek. Die in ICHI erfasste Spielzeit und das Artwork sind erhalten.“

### 4.2 Prüfungen und Texte

Geprüft wird direkt nach der Dateiwahl (Anzeige im Dialog) und beim Speichern.

| Fall | Anzeige | Aktion |
|---|---|---|
| keine gültige Exe (`LOCAL_TARGET_INVALID`) | „Das ist keine Programmdatei. Wähle die .exe des Spiels.“ | [Andere Datei …] |
| schon als manuelles Spiel vorhanden (`LOCAL_DUPLICATE`) | „Dieses Spiel ist bereits in ICHI: {Titel}.“ | [Zum Spiel] |
| Startdatei eines Plattformspiels (`LOCAL_TARGET_PLATFORM_OWNED`, Q6) | „Diese Datei gehört zu {Titel} von {Plattform}. ICHI startet es über {Plattform}.“ | [Zum Spiel] |
| früher entfernter Eintrag (Q5) | Info, kein Fehler: „Dieses Spiel war schon einmal in ICHI ({Titel}). Die in ICHI erfasste Spielzeit und das Artwork kommen zurück.“ | – |
| Ordner existiert nicht (Arbeits-/Installationsordner) | „Dieser Ordner existiert nicht mehr.“ am Feld | [Ändern …] |
| Parameter mit Zeilenumbruch oder > 1.024 Zeichen | „Höchstens 1.024 Zeichen in einer Zeile.“ am Feld | – |

- Fehler stehen inline im Dialog, nie als zweites Modal. Codes nur in [Details] bzw. im Log.
- Grenze Steam (ADR-0016): Eine Exe in einem Steam-Ordner wird nicht abgelehnt. Die UI zeigt dafür keinen Hinweis.

### 4.3 Bearbeiten

- Spieldetails › `⋯` › **Bearbeiten …** (nur bei manuellen Spielen). Derselbe Dialog im Modus „Spiel bearbeiten“, alle Felder vorbelegt, Primärbutton „Speichern“.
- „Andere Datei …“ ändert das Startziel; die Prüfungen aus §4.2 gelten.
- Die SteamGridDB-Zuordnung steht als Zeile „Zuordnung: {Name} [Ändern]“; [Ändern] öffnet die Trefferliste. Eine neue Zuordnung ersetzt nur automatische Bilder, nie die eigene Auswahl (Text in `caption`: „Deine eigene Bildauswahl bleibt erhalten.“).
- Spielzeit, Favorit, Artwork und `gameId` bleiben bei jeder Änderung erhalten; der Dialog sagt dazu nichts.
- Spieldetails zeigen für manuelle Spiele zusätzlich die Fakten „Startdatei“, „Startparameter“ (nur wenn gesetzt) und „Arbeitsordner“ (nur wenn abweichend).

### 4.4 Entfernen

- `⋯` › „Aus ICHI entfernen …“, Dialog:
  > „{Titel} aus ICHI entfernen? Die Dateien auf deinem PC bleiben unberührt. Fügst du dieselbe Datei später wieder hinzu, kommen die in ICHI erfasste Spielzeit und das Artwork zurück.“ [Abbrechen] [Entfernen]
- Fokus auf [Abbrechen]. Danach Toast „{Titel} entfernt.“ ohne Rückgängig (Wiederherstellen über erneutes Hinzufügen).

## 5. Hinweis O-16-1: manuelles Spiel wird von einer Plattform erkannt

Fall: Ein Plattform-Scan meldet als Startziel genau die Exe eines bestehenden manuellen Spiels. Beide Einträge bleiben, bis der Nutzer entscheidet (O-16-1, entschieden 2026-12-10; kein automatisches Entfernen, kein Zusammenführen, E1). Daten: `GameDto.overlap`, Event `manual_overlap_detected` (einmal je Paar, auch über Neustarts).

- **Einmaliger Toast** nach dem Scan, je Paar: „{Titel} wird jetzt auch von {Plattform} geführt.“ [Ansehen] → Spieldetails des manuellen Eintrags.
- **Hinweis in den Spieldetails des manuellen Eintrags** (Inline-Banner `info` über den Fakten, kein Warnsymbol):

```
ⓘ {Plattform} führt dieses Spiel jetzt auch: {Titel des Plattformeintrags}.
  Du kannst den manuellen Eintrag entfernen. Seine in ICHI erfasste Spielzeit bleibt gespeichert.
  [Manuellen Eintrag entfernen …]   [Zum {Plattform}-Eintrag]   [Beide behalten]
```

- **[Manuellen Eintrag entfernen …]** → Dialog §4.4 mit Zusatzsatz: „Die in ICHI erfasste Spielzeit wird nicht auf den {Plattform}-Eintrag übertragen.“ Nach dem Entfernen liegt der Fokus auf der Karte des Plattformeintrags.
- **[Beide behalten]** blendet den Hinweis dauerhaft aus; für dasselbe Paar kommen weder Hinweis noch Toast wieder, auch nicht nach einem Neustart **[entschieden, PO 2026-12-10, O-SM2]**. Beide Einträge bleiben normal startbar.
- Die Karte zeigt keinen zusätzlichen Hinweis; das Quellen-Badge unterscheidet beide Einträge (E1).
- Fullscreen: kein Hinweis.

## 6. Tastatur

- Ctrl+N: Spiel hinzufügen (Bibliothek).
- Dialoge: Tab-Reihenfolge Datei → Suchfeld → Trefferliste (Pfeiltasten wählen, Leertaste/Enter setzt die Auswahl) → Titel → Erweitert → Buttons. Enter im Suchfeld sucht, sonst löst Enter den Primärbutton aus. Esc schließt ohne Speichern.
- Quellen: Schalter per Leertaste; `⋯` per Enter/Leertaste, Menüregel §6.6 Grundkonzept.
- Statuswechsel („wird eingelesen …“, „hinzugefügt“) werden in einer `status`-Region angesagt.

## 7. Akzeptanzkriterien

| # | Kriterium |
|---|---|
| **AK-SM1** | Frische Installation ohne Launcher: keine Warnung, kein Badge an „Quellen“, kein Text „nicht gefunden“. Einstellungen › Quellen listet alle unterstützten Plattformen neutral unter „Weitere Plattformen“ |
| **AK-SM2** | Erkannter Launcher erscheint unter „Auf diesem PC gefunden“ und wird erst nach [Hinzufügen] eingelesen. Ohne Klick keine Spiele dieser Plattform |
| **AK-SM3** | [Nicht jetzt] blendet den Vorschlag bis zum Neustart aus; die Plattform bleibt unter „Weitere Plattformen“ hinzufügbar |
| **AK-SM4** | Hinzufügen mit ungültigem Ordner zeigt den Inline-Text und speichert nichts; mit gültigem Ordner steht „von dir gewählt“ |
| **AK-SM5** | „Installierte Spiele erkennen“ aus blendet die Spiele der Plattform aus, zeigt den Toast mit [Rückgängig] und verändert keine Daten; wieder an → dieselben Spiele mit Spielzeit |
| **AK-SM6** | (Checkbox ab ADR-0015 Stufe 0) Entfernen zeigt den Dialog; die Checkbox „Zugangsdaten … löschen“ erscheint nur bei verbundenem Konto und ist an. Nach erneutem Hinzufügen sind dieselben Spiele mit Spielzeit und Artwork da |
| **AK-SM7** | Upgrade mit vorhandenen Steam-Daten (Q0): Steam steht unter „Hinzugefügt“, ohne Onboarding |
| **AK-SM8** | Spiel hinzufügen mit genau einem SteamGridDB-Treffer: vorausgewählt, Button „Als „{Name}“ hinzufügen“; erst der Klick speichert. Danach erscheinen Cover, Hero, Logo und Icon ohne weitere Aktion |
| **AK-SM9** | Mehrere Treffer: keiner vorausgewählt; „Ohne Zuordnung hinzufügen“ ist immer möglich und ergibt Fallback-Artwork |
| **AK-SM10** | Ohne SteamGridDB bzw. offline funktioniert das Hinzufügen vollständig; es erscheint nur der Hinweistext, kein Fehler |
| **AK-SM11** | `.lnk`, `.bat` oder umbenannte Nicht-Exe → „Das ist keine Programmdatei …“; dieselbe Exe zweimal → „bereits in ICHI“ mit [Zum Spiel]; Startdatei eines Epic-/GOG-Spiels → Text mit Plattform und [Zum Spiel] |
| **AK-SM12** | Entfernen und erneutes Hinzufügen derselben Exe: Toast „wieder in deiner Bibliothek“, Spielzeit und Artwork sind erhalten (Q5) |
| **AK-SM13** | Bearbeiten ändert Startdatei, Parameter und Ordner; Spielzeit und eigene Bildauswahl bleiben; eine neue Zuordnung ersetzt nur automatische Bilder |
| **AK-SM14** | (real testbar erst mit Epic- oder GOG-Adapter, Steam nennt keine Start-Exe) O-16-1: Nach dem Scan erscheint der Toast einmal; die Spieldetails des manuellen Eintrags zeigen den Hinweis mit den drei Aktionen; nichts wird automatisch entfernt. Nach [Beide behalten] erscheint für dieses Paar nie wieder ein Hinweis, auch nach Neustart |
| **AK-SM15** | Alles per Tastatur bedienbar (§6); Ctrl+N öffnet den Dateidialog |

## 8. Anforderungen an Architect und Core (Stand: Antwort des Architects 2026-12-10)

| # | Anforderung | Antwort |
|---|---|---|
| RQ-SM1 | Prüfergebnis schon nach der Dateiwahl | `local_game_pick_exe` → `{pickRef, displayPath, searchTerm, check: ok / invalid / duplicate{gameId} / platformOwned{gameId} / reactivatable{gameId, title}}`. Ordner über `local_game_pick_folder` bzw. `source_pick_folder`, ebenfalls mit `pickRef`. Die UI übergibt nie Pfade |
| RQ-SM2 | Cover-Vorschau je Treffer | `sgdb_candidate_preview`, nachgeladen, höchstens die ersten 6 Treffer; sonst Platzhalter |
| RQ-SM3 | O-16-1-Paare und „Beide behalten“ | Tabelle `manual_platform_overlap`, Event `manual_overlap_detected` (einmal je Paar, auch über Neustarts), `GameDto.overlap`, Command `manual_overlap_keep_both` |
| RQ-SM4 | Gruppen und Spielanzahl | `source_list` liefert `configured`, `suggested`, `detectedRoot` und Status je Plattform; Gruppen und Anzahl leitet das Frontend aus `library_list` ab (wie RQ-TC2) |
| RQ-SM5 | „Nicht jetzt“ | nur im Frontend; ein Neuladen der WebView zählt wie ein Neustart |

## 9. Offene Punkte

| # | Frage | Stand |
|---|---|---|
| O-SM1 | Kontoanbindung | Entwurf: account-connection.md; gebraucht erst ab Schritt 6/7 (O-SM4) |
| O-SM2 | „Beide behalten“ dauerhaft? | entschieden (PO 2026-12-10): ja, kein erneuter Hinweis für dasselbe Paar |
| O-SM3 | Herstellerlogos | entschieden (PO 2026-12-10): Textlabels, keine Logos |
| O-NI2 | Nicht installierte Spiele aus „Weiterspielen“ weglassen? | entschieden (PO 2026-12-10): ja |
| O-SM4 | Reihenfolge | entschieden (PO 2026-12-10): Quellen, manuelle Spiele und SteamGridDB vor dem Steam-Konto |
