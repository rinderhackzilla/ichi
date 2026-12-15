# ADR-0017: Design – Desktop-Modus, Vollbild im Big-Picture-Stil, Themes

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`. Freigabe des PO am 2026-12-14 um 23:39: „Ignoriere die Blocker und baue alles so wie du es brauchst.“
- Grundlage: Vorgaben des PO vom 2026-12-14 (22:46 und 22:57): das Design deutlich überarbeiten, vom tvOS-Steam-Theme Elemente übernehmen („nur Elemente klauen“, keine Kopie), einen Desktop- und einen Vollbildmodus wie den Big-Picture-Modus von Steam bauen.
- Bezug: ADR-0008 (Controller), ADR-0009 (Fenster und Moduswechsel), `docs/design/creative-foundation.md`
- Ersetzt: `creative-foundation.md` §2.4 Punkt 1 („kein Store, kein Feed, keine Freunde“) und Punkt 4 („kein Glas-Interface“), soweit unten beschrieben.

## Kontext
Die bisherige Gestaltungsgrundlage schloss Glas, Freunde, Store-Inhalte und alles Steam-Ähnliche aus. Der PO will jetzt ein vollständiges, ganzheitliches System mit zwei gleichwertigen Oberflächen.

## Entscheidung
1. **Zwei Oberflächen, ein Datenbestand.** Desktop-Modus mit Seitenleiste und Vollbildmodus mit oberer Tab-Leiste, großen Kacheln, Fokusrahmen und Hinweisleiste für Controller und Tastatur. Beide nutzen dieselben Selektoren und IPC-Befehle; der Wechsel bleibt in einem Fenster (ADR-0009).
2. **Übernommene Elemente aus tvOS-Steam** (nur als Idee, kein Code, keine Grafiken): großes Startbild des fokussierten Spiels, das weich in einen verschwommenen Hintergrund ausläuft; horizontale Regale; vergrößerte Fokus-Karte; Glas-Flächen für Leisten und Paneele.
3. **Glas ist erlaubt**, mit `backdrop-filter`, aber abschaltbar: Einstellung „Transparenz reduzieren“ (`data-transparency=reduced`) ersetzt Glas durch deckende Flächen. `prefers-reduced-motion` schaltet Animationen ab.
4. **Themes und Akzentfarben** als Daten-Attribute auf `<html>`: `data-theme` = `graphite` (Standard), `midnight`, `black`, `aurora`, `catppuccin`, `rosePine` (ADR-0021); `data-accent` = `blue` (Standard), `amber`, `green`, `pink`. Farbwerte stehen weiterhin nur in `tokens.css` (AK-V1).
5. **Neue Ansichten:** Start mit Regalen und Angeboten, Freunde (ADR-0020), Statistik, Schnellsuche (Strg+K), Zufallsspiel, Marktdaten in der Detailansicht (ADR-0019).
6. **Einstellungen in sieben Bereichen**, je Bereich benannte Gruppen als Karten (Bezeichnung links, Bedienelement rechts): Allgemein (Sprache; Start und Fenster), Darstellung (Farben; Größe; Effekte; Stil-Patches), Bibliothek (Ansicht; Filter beim Öffnen; Start; Ausgeblendetes), Module (Marktdaten; Gratis-Spiele; Sammlungen; Spielvorschläge; Klänge im Vollbild; Freunde; Store; Sammlungen verwalten, ADR-0021), Quellen, Artwork, Steuerung (Tastatur- und Controller-Übersicht, auch mit `?`).
7. **Weitere Einstellungen** (2026-12-15): Schriftgröße `textScale` = `normal` (Standard), `large` (112,5 %), `larger` (130 %) über `zoom` auf `body`; „Bewegung reduzieren“ `reduceMotion` (Standard aus, zusätzlich zu `prefers-reduced-motion`); erste Seite im Desktop-Modus `startView` = `home` (Standard) oder `library`; Freunde-Hinweise `friendAlerts` (Standard an); Store anzeigen `showStore` (Standard an).
8. **Spielseite und Statistik** (2026-12-15): Spiele lassen sich auf ihrer Seite aus- und wieder einblenden (mit Rückgängig); Abschnitt „Spielverlauf“ aus ICHIs eigenen Sitzungen (letztes Jahr, letzte sechs Sitzungen); Statistik mit Tagesdiagramm der letzten 28 Tage.

## Folgen
- Die Schriftgröße nutzt `zoom`; die Fensterhöhe kommt dabei aus JavaScript (`--window-height`), weil WebKit `vh` nicht mitskaliert. In WebView2 ist das ungeprüft.
- §2.4 der Gestaltungsgrundlage gilt nur noch für Punkt 2, 3 und 5. Der CD sollte das Dokument nachziehen.
- WebView2 rendert `backdrop-filter`; Leistung auf schwächerer Hardware ist ungeprüft (nur unter Linux/WebKitGTK gesehen).
- Controller-Bedienung im Vollbild ist mit Tastatur und Unit-Tests geprüft, nicht mit echter Hardware (S1 offen).
