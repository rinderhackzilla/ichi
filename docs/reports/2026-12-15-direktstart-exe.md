# Direktstart per EXE statt über den Plattform-Launcher

Stand: 2026-12-15. Frage des PO (2026-12-14): Kann ICHI Plattformspiele direkt über ihre EXE starten, oder muss der Start über die Plattform laufen?

**Kurzantwort:** Technisch ist das je Plattform und je Spiel verschieden. Bei GOG geht es meistens, bei Steam nur bei einem Teil der Spiele, bei Epic, EA, Ubisoft und Battle.net in der Regel nicht ohne den Launcher. Wo das Spiel selbst den Launcher verlangt, wäre ein Direktstart nur mit Eingriffen möglich, die ICHI nicht macht (E7: keine DRM-Umgehung, keine fremden Zugangsdaten). **Empfehlung: Option 1, „Launcher behalten“ (nicht vom Nutzer bestätigt; Integration 2026-12-15).** Die bestehende Launcher-Vorgabe (ADR-0007, ADR-0011, ADR-0013) bleibt unverändert; Plattformspiele starten weiterhin nur über ihren Launcher.

## Je Plattform

| Plattform | Direktstart der EXE | Was passiert | Quelle |
|---|---|---|---|
| Steam | teilweise | Spiele mit Steamworks rufen beim Start `SteamAPI_RestartAppIfNecessary` auf. Wird die EXE ohne Steam gestartet, startet die Funktion den Steam-Client und das Spiel über Steam neu und beendet den eigenen Prozess. DRM-freie Spiele ohne diese Prüfung laufen direkt, dann aber ohne Overlay, Cloud-Saves, Erfolge und Steam-Spielzeit. | Steamworks-Dokumentation `steam_api` (gelesen) |
| Epic Games | meist nein | Spiele mit Epic Online Services bekommen vom Launcher beim Start ein Anmelde-Token als Startparameter. Ohne den Launcher fehlt es; viele Spiele starten dann nicht oder nur offline. Das Projekt rktlnch hat das Token früher selbst geholt und funktioniert seit Oktober 2021 nicht mehr, weil Epic die Launcher-Konfiguration verschlüsselt. Epic selbst nennt nur `-skip_launcher` für Spiele mit eigenem Publisher-Launcher, und auch das startet über den Epic-Launcher. | Epic-Hilfe „My Game won't launch…“ (gelesen), github.com/derrod/rktlnch (gelesen) |
| GOG | meistens ja | GOG-Spiele sind DRM-frei; die EXE läuft direkt. Ohne GOG Galaxy fehlen Cloud-Saves, Erfolge, Overlay und Galaxy-Spielzeit. Einzelne Spiele mit Mehrspieler über Galaxy brauchen den Client für Online-Funktionen. | allgemein bekannt, nicht je Spiel geprüft |
| Ubisoft Connect | nein (Stand heute) | Die EXE startet Ubisoft Connect und meldet das Spiel dort an. Ubisoft testet seit September 2026, auf Steam den Launcher durch einen Hintergrunddienst „Ubisoft Connect Services“ zu ersetzen, zuerst bei Prince of Persia: The Lost Crown. Das betrifft Steam-Käufe und braucht weiter ein Ubisoft-Konto. | PC Gamer, 2026-09-10 (gelesen) |
| EA app | nein | Spiele prüfen die Lizenz über die EA app; ohne laufende EA app startet sie bzw. das Spiel verweigert den Start. | allgemein bekannt, nicht geprüft |
| Battle.net | nein | Blizzard- und Activision-Spiele verlangen den Start über Battle.net (Anmeldung, Updates). | allgemein bekannt, nicht geprüft |
| Manuell | ja | Bereits heute: Start über die eingetragene EXE (ADR-0016). | – |

„Nicht geprüft“ heißt: Aussage aus allgemeinem Wissen, auf keinem Windows-Rechner nachgestellt.

## Was ein Direktstart kosten würde

- Spielzeit, Erfolge und Cloud-Saves der Plattform fehlen oder werden erst später abgeglichen. Die ICHI-eigene Sitzungsmessung (ADR-0007) würde dagegen genauer, weil ICHI den Prozess selbst startet.
- Updates laufen nur über den Launcher. Ein direkt gestartetes, veraltetes Spiel kann online abgelehnt werden.
- Bei Steam startet das Spiel trotzdem neu über Steam; der Direktstart bringt dort nichts außer bei DRM-freien Titeln.

## Optionen für den PO

**Offen:** Option 1 ist empfohlen, aber nicht vom Nutzer bestätigt. Bis zu einer Entscheidung gilt die bestehende Launcher-Regel; Option 2 und 3 werden nicht umgesetzt.


1. **Wie bisher (Standard):** alle Plattformspiele über den Launcher. Keine Änderung.
2. **Direktstart nur für GOG, pro Spiel einschaltbar:** ICHI kennt den Installationspfad aus der GOG-Registry; ein Schalter „Direkt starten (ohne Galaxy)“ im Spieldetail. Erfordert eine Änderung der Launcher-Vorgabe in ADR-0007/0011/0013.
3. **Direktstart als allgemeine Option „EXE starten“** für jedes Spiel mit bekanntem Pfad, mit Hinweis, dass der Launcher eventuell trotzdem startet. Keine Startparameter, keine Tokens, keine Eingriffe ins Spiel.

Ausgeschlossen bleibt alles, was Lizenzprüfungen umgeht: `steam_appid.txt` in fremde Spielordner legen, Epic-Tokens selbst erzeugen, Launcher-Prüfungen patchen oder emulieren.
