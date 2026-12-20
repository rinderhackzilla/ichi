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
