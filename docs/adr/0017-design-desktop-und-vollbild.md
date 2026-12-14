# ADR-0017: Design – Desktop-Modus, Vollbild im Big-Picture-Stil, Themes

- Status: **Proposed** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`. Wartet auf die Abnahme durch den PO.
- Grundlage: Vorgaben des PO vom 2026-12-14 (22:46 und 22:57): das Design deutlich überarbeiten, vom tvOS-Steam-Theme Elemente übernehmen („nur Elemente klauen“, keine Kopie), einen Desktop- und einen Vollbildmodus wie den Big-Picture-Modus von Steam bauen.
- Bezug: ADR-0008 (Controller), ADR-0009 (Fenster und Moduswechsel), `docs/design/creative-foundation.md`
- Ersetzt: `creative-foundation.md` §2.4 Punkt 1 („kein Store, kein Feed, keine Freunde“) und Punkt 4 („kein Glas-Interface“), soweit unten beschrieben.

## Kontext
Die bisherige Gestaltungsgrundlage schloss Glas, Freunde, Store-Inhalte und alles Steam-Ähnliche aus. Der PO will jetzt ein vollständiges, ganzheitliches System mit zwei gleichwertigen Oberflächen.

## Entscheidung
1. **Zwei Oberflächen, ein Datenbestand.** Desktop-Modus mit Seitenleiste und Vollbildmodus mit oberer Tab-Leiste, großen Kacheln, Fokusrahmen und Hinweisleiste für Controller und Tastatur. Beide nutzen dieselben Selektoren und IPC-Befehle; der Wechsel bleibt in einem Fenster (ADR-0009).
2. **Übernommene Elemente aus tvOS-Steam** (nur als Idee, kein Code, keine Grafiken): großes Startbild des fokussierten Spiels, das weich in einen verschwommenen Hintergrund ausläuft; horizontale Regale; vergrößerte Fokus-Karte; Glas-Flächen für Leisten und Paneele.
3. **Glas ist erlaubt**, mit `backdrop-filter`, aber abschaltbar: Einstellung „Transparenz reduzieren“ (`data-transparency=reduced`) ersetzt Glas durch deckende Flächen. `prefers-reduced-motion` schaltet Animationen ab.
4. **Themes und Akzentfarben** als Daten-Attribute auf `<html>`: `data-theme` = `graphite` (Standard), `midnight`, `black`, `aurora`; `data-accent` = `blue` (Standard), `amber`, `green`, `pink`. Farbwerte stehen weiterhin nur in `tokens.css` (AK-V1).
5. **Neue Ansichten:** Start mit Regalen und Angeboten, Freunde (ADR-0020), Statistik, Schnellsuche (Strg+K), Zufallsspiel, Marktdaten in der Detailansicht (ADR-0019).
6. Einstellungen als eine gruppierte Liste (Bezeichnung links, Bedienelement rechts).

## Folgen
- §2.4 der Gestaltungsgrundlage gilt nur noch für Punkt 2, 3 und 5. Der CD sollte das Dokument nachziehen.
- WebView2 rendert `backdrop-filter`; Leistung auf schwächerer Hardware ist ungeprüft (nur unter Linux/WebKitGTK gesehen).
- Controller-Bedienung im Vollbild ist mit Tastatur und Unit-Tests geprüft, nicht mit echter Hardware (S1 offen).
