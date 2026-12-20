# ICHI „Stille Bühne“ – Designrichtung und Home-Konzept (2026-12-20)

**Status:** Konzept, nichts davon ist implementiert. Der Owner hat den Desktop-Entwurf (dunkel) ausdrücklich gelobt; Big Picture und Light Mode sind noch nicht freigegeben. Vor einer Umsetzung bitte den Owner Screens abnehmen lassen und die „Offenen Entscheidungen“ unten klären.

Die HTML-Mockups (`desktop.html`, `bigpicture.html`, `ichi.css`) sind Referenz, keine Vorlage zum Kopieren. Sie laden Artwork aus `../assets/` (lokaler Ordner, nicht im Repo). Maßgeblich sind die Screenshots.

## Screenshots
| Bild | Inhalt |
|---|---|
| ![](desktop-dunkel.png) | Desktop Home, dunkel (1600 px breit, ganze Seite) |
| ![](desktop-hell.png) | Desktop Home, hell (bewusst mit hellem Artwork) |
| ![](bigpicture-home.png) | Big Picture Home, Einstieg (1920×1080) |
| ![](bigpicture-fuer-dich.png) | Big Picture Home nach D-Pad ↓ auf „Für dich“ |

## Produktvorgaben (vom Owner, verbindlich)
- Weich, cinematic, elegant; großzügiger Weißraum, filigrane Details; dezente Blurs, transparente Flächen, sanfte Gradients; Artwork im Mittelpunkt; Premium-Designprodukt statt Dashboard; Hell und Dunkel gleichwertig.
- Struktur: Home, Meine Spiele, Entdecken, Mein Gaming, Einstellungen.
- Home: zuletzt gespielt + direkter Wiedereinstieg im Mittelpunkt; darunter installierte Spiele, persönliche Infos, ausgewählte Empfehlungen.
- Besitz, Installation, Abo-Verfügbarkeit, Wunschliste klar unterscheiden. Empfehlungen nachvollziehbar. Store darf die Bibliothek nicht dominieren.
- Desktop und Big Picture sind eigenständige Oberflächen mit gemeinsamer Datenbasis; Big Picture ist Controller-first.

## Gestaltungsentscheidungen
1. **Keine Markenfarbe.** Atmosphäre = stark weichgezeichnetes Artwork des aktuellen Spiels als Hintergrund (`.ambient`: blur 110px, saturate 1.35, Opazität 0.34 dunkel / 0.42 hell, über `.wash` zur Canvas-Farbe auslaufend).
2. **一 als Haarlinie:** Wortmarke „— ICHI“ (Serif, Letterspacing .32em) und Unterstrich des aktiven Navigationspunkts (1.5 px).
3. **Navigation ohne Container:** reiner Text über dem Bild, zentriert; rechts Suche (Veil-Pill), Big-Picture-Umschalter, Einstellungen (Zahnrad). Weicher Verlauf hinter dem Header für Lesbarkeit.
4. **Bühne:** Artwork rechts, per Maske nach links/unten ins Canvas ausgeblendet; Text steht auf ruhiger Fläche (lesbar in beiden Themes). Genau **eine** gefüllte Primäraktion pro Ansicht.
5. **Typografie:** Überschriften/Zahlen Serif (Mock: Sitka Display; für die App muss eine frei lizenzierte Serif gebündelt werden, offen), Bedienung Segoe UI Variable. Überschriften 26 px, Fließtext 13–15 px.
6. **Geometrie:** Panels 22 px, Kacheln 14 px, Cover 10 px, Buttons/Pills voll rund. Panels = „Veil“ (`rgba(255,255,255,.055)` + blur 40px + 1 px Linie + Innenhighlight). Glas/Veil nur für Navigation-Suche, Mini-Karten und Panels, nicht für Cover.
7. **Besitz-Glyphen (Form statt nur Farbe):** ● installiert · ○ im Besitz (nicht installiert) · ◐ im Abo · ◇ Wunschliste/Store. Immer mit Textlabel und Quelle (Steam, Epic, PC Game Pass …).
8. **Token (siehe `ichi.css`):** dunkel Canvas `#0f0f11`, Text `#f4f2ee`; hell Canvas `#f3f0ea`, Text `#19181c`; Sekundärtext 66 %, Tertiär 42 % Deckkraft; Rand 28 px (BP 96 px); Raster-Gap 22 px.

## Desktop Home (von oben nach unten)
1. **Weiterspielen:** Logo (max 400×150), Spielzeit, Plattform, Status, Primärbutton „Weiterspielen“, Textlink „Zur Spielseite“; rechts unten drei zuletzt gespielte Spiele als Mini-Karten.
2. **Bereit zum Spielen:** 8 Cover in einer Zeile, nur installierte (plus Abo-Spiele mit ◐); Link „N installiert →“.
3. **Für dich:** links große Empfehlung (bevorzugt **Spiel aus der eigenen Bibliothek**, nie gestartet) mit Begründung in einem Satz und Aktion; rechts „Diese Woche“ (Spielzeit + Wochenbalken) und „Gut zu wissen“ (max. 3 Einträge: Abo läuft aus, Wunschlisten-Angebot, neue Spiele).
4. **Aus deiner Wunschliste:** ganz unten, klein, immer mit Preis, Rabatt und Quelle. Kein Spiel darf gleichzeitig installiert und in der Wunschliste erscheinen.

## Big Picture Home
- Vollbild-Artwork, Verlauf links/unten für Lesbarkeit. Kopf: LB/RB-Hinweise, Text-Navigation, Uhr.
- Links Textblock (Eyebrow, Logo, Fakten, Aktionen **A** Primär / **X** Spielseite). Darunter genau **eine** Kachelreihe (16:9, 300 px, Fokus 400 px mit 3 px hellem Rahmen + 6 px Abstand; kein Glow, kein Pulsieren).
- **D-Pad ←/→** wechselt Spiel (Bühne wechselt weich mit), **↓/↑** wechselt die Reihe und damit den Bühneninhalt (z. B. „Für dich“ mit Begründung und „Installieren · Größe“). **LB/RB** Hauptbereiche, **A** Spielen/Installieren, **X** Spielseite, **Y** Suche, **B** zurück/Menü. Legende unten rechts passt sich dem Zustand an.
- Fokus beim Betreten einer Seite: erstes Element der obersten Reihe; beim Zurückkehren (B) Fokus auf dem zuvor gewählten Element wiederherstellen.
- Reduced Motion: Bühnenwechsel ohne Überblendung/Parallaxe.

## Zustände, die noch fehlen (bitte spezifizieren, bevor implementiert wird)
Hover/Focus/Active/Disabled, Loading, Empty (neue Bibliothek, keine Empfehlungen), Error, Offline, lange Titel, fehlendes Artwork/Logo (Fallback ohne Verlauf als Ersatzbild), Fenster < 1600 px, Kontrast bei hellem Artwork im Dunkelmodus.

## Daten, die die Mockups zeigen, die ICHI heute evtl. nicht liefert (nicht als vorhanden darstellen)
Abo-Status samt Ablaufdatum (PC Game Pass), Wochenspielzeit mit Tagesbalken, Downloadgröße beim Installieren, Wunschlistenpreise. Ohne diese Daten den jeweiligen Block weglassen statt zu erfinden. Beispieldaten in den Bildern sind illustrativ.

## Offene Entscheidungen (Owner)
1. Keine Markenfarbe, nur Ambient aus dem Artwork: bestätigen.
2. Einstellungen als Zahnrad statt fünftem Textpunkt: bestätigen (weicht leicht von der Struktur ab).
3. Serifenschrift mit freier Lizenz auswählen und bündeln.
4. Big Picture und Light Mode freigeben.

## Vorgehen für die Umsetzung
Zuerst nur Design-Tokens und die Home-Seite Desktop umsetzen und per Screenshot mit `desktop-dunkel.png`/`desktop-hell.png` abgleichen. Big Picture als eigene Komposition, nicht als skalierte Desktop-Seite. Bestehende Datenverträge und Navigation nicht ändern, ohne Rücksprache.


---

# Runde 2 (2026-12-20, nach Owner-Feedback zur EXE)

## Owner-Feedback
- Spielseiten müssen sich nach Zustand unterscheiden: installiert auf dem Desktop viel mehr Infos und Insights, im Fullscreen so gut wie nichts. Nicht gekaufte und nicht installierte Spiele müssen erklären, was man vor sich hat.
- Trailer und Galerien intuitiver und schöner, **nicht über die ganze Seitenbreite**.
- Schrift wirkte uneinheitlich („da mogelt sich eine Serifenschrift rein“). Menü sah auf jeder Seite anders aus.
- Wunschliste größer, Angebote weiter nach oben, Preis und Ersparnis deutlicher. Settings glattziehen.

## Neue Screenshots
| Bild | Inhalt |
|---|---|
| ![](spiel-installiert.png) | Spielseite Desktop, installiert: Insights |
| ![](spiel-besitz.png) | Spielseite Desktop, im Besitz, nicht installiert |
| ![](spiel-store.png) | Spielseite Desktop, nicht gekauft (Store) |
| ![](galerie.png) | Galerie/Trailer als Lightbox |
| ![](bigpicture-spiel.png) | Big Picture Spielseite: fast nichts |
| ![](entdecken.png) | Entdecken: Angebote oben, große Wunschliste |

## Entscheidungen Runde 2
1. **Eine Schriftfamilie:** Segoe UI Variable. Display-Schnitt (600, Laufweite −0.02em) für Überschriften und große Zahlen, Text-Schnitt für alles andere. Keine Serif mehr, auch nicht in der Wortmarke (Wortmarke: 650, Laufweite .34em). Kein Inter (war nur teilweise installiert und hat Schnitte gemischt), kein Bahnschrift.
2. **Menü überall identisch wie auf Home:** Text ohne Glasleiste und ohne Trennlinie, aktive Seite = 1,5-px-Linie in Textfarbe; nur ein weicher Canvas-Verlauf dahinter für Lesbarkeit beim Scrollen.
3. **Spielseite nach Zustand** (gleicher Kopf, unterschiedlicher Inhalt):
   - *Installiert:* Bühne mit Spielen, Favorit, Mehr. Darunter „Dein Spiel“: Kennzahlen auf Haarlinien (Spielzeit + Rang, diese Woche, letzte Sitzung, Erfolge %), 12-Wochen-Verlauf mit letzten Sitzungen, Erfolge (zuletzt, seltenster, nächster), Medien. Seitenspalte: Details, Sammlungen, Preise im Handel (inkl. tiefstem Preis).
   - *Im Besitz, nicht installiert:* Eyebrow „○ Im Besitz · nicht installiert · seit …“, Kurzbeschreibung unter dem Logo, Fakten (nie gestartet, Genres, Metacritic), Primär „Installieren“. Dann Trailer und Bilder, „Worum es geht“ (Beschreibung, Tags, Metacritic, Empfehlungen, Erscheinungsjahr, spielen gerade), „Warum ICHI es dir zeigt“.
   - *Nicht gekauft (Store):* wie oben, zusätzlich großer Preisblock (Preis groß, Streichpreis, Rabatt-Plakette, „Du sparst X €“, Enddatum, „Tiefster Preis bisher“), Primär „Im Steam Store kaufen“, sekundär „Bei Preisänderung melden“; Seitenspalte „Preise“ je Shop.
4. **Medien:** Hauptbild 16:9, max. 860 px breit, darunter Filmstreifen (6 Kacheln, Trailer zuerst mit ▶ und Länge, „+ N“). Klick/Enter öffnet die **Lightbox**: dunkler Blur-Hintergrund, Medium max. 1120 px, Pfeile links/rechts, Filter Alles/Trailer/Bilder, Zähler, Filmstreifen unten, Videoleiste (Play/Pause, Zeit, Spur, Ton, Qualität). Tastatur ←/→, Leertaste, F, Esc; Controller LB/RB, A, B.
5. **Big Picture Spielseite:** nur Artwork, Logo, eine Zeile (Spielzeit, zuletzt, Status), **A Spielen** (fokussiert), Legende A/☰ Optionen/B Zurück. Alles andere in „☰ Optionen“.
6. **Entdecken:** Reihenfolge Angebote der Wunschliste → Wunschliste → Für dich → Gerade gratis. Angebote als große Bühne (1 groß, 2 klein) mit Preis 44 px, Rabatt-Plakette, „Du sparst“, Enddatum, „Tiefster Preis bisher“. Wunschliste als 4-Spalten-Raster 16:9 mit Preiszeile (Rabatt-Plakette, Preis, Streichpreis, „spart X €“), Sortierung „Angebote zuerst“. Rabatt nie doppelt (keine Plakette auf dem Bild).
7. **Settings:** Kategorien links (Liste, aktive Zeile als Veil), rechts eine Spalte max. 880 px, Gruppen untereinander, Zeilen 58 px mit Haarlinie, Bedienelemente rechts. Keine Karten in Karten (Quellen).

## Selbst weitergedacht (Vorschläge, Owner entscheidet)
- **Navigation nach Produktstruktur benennen:** Home · Meine Spiele · Entdecken · Mein Gaming (heute Start · Bibliothek · Entdecken + Icon Statistik). „Mein Gaming“ = heutige Statistik als Tagebuch.
- **Preisalarm** statt nur Wunschliste: „Bei Preisänderung melden“ auf Store-Seiten.
- **„Warum ICHI es dir zeigt“** auf jeder Empfehlung und jeder Store-Seite, immer mit einem eigenen Spiel als Begründung.
- Akzentfarben-Auswahl in Darstellung widerspricht „keine Markenfarbe“ – entfernen oder nur auf Fokus/Fortschritt anwenden.

## Datenbedarf (heute nicht vorhanden – nicht vortäuschen)
Trailer (Steam `movies`), Installationsgröße und -ort, Erfolgs-Icons, Sitzungsliste je Spiel (prüfen: Sessions existieren, Zuordnung je Spiel?), Bundle-Herkunft, Sprachen, Controller-Unterstützung (Steam `categories`). HowLongToBeat bleibt entfernt (ADR-0022). Fehlende Blöcke weglassen.

## Bereits in der App umgesetzt (lokal, als Patch an Duet)
Schrift (eine Familie), Menü identisch, Settings-Layout, Tinte-Palette, Veils, Haarlinien-Tabs, Ambient auf allen Seiten, Cover-Raster Home. Noch nicht umgesetzt: Spielseiten nach Zustand, Galerie, Big-Picture-Spielseite, Entdecken-Reihenfolge.
