# ADR-0022: Spieldauer (HowLongToBeat), Soundpakete, modulare Seiten und Plattform-Logos

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`.
- Grundlage: Aufträge des PO vom 2026-12-15: „Howlongtobeat direkt einbauen, Sound Loader für Full screen etc auch. Aber als Setting alles. Baue die Seiten Modular auf. Das soll richtig gut werden“ und „Mir ist wichtig dass das Ding echt polished wird. Baue auch die Logos der Plattformen ein, bei Cover, Einstellungen, Filter und auf der Detailseite damit man weiß welche Version man spielt“.
- Bezug: ADR-0011 (Sicherheitsmodell), ADR-0017 (Design), ADR-0021 (Module)

## 1. Spieldauer nach HowLongToBeat
**Kontext.** HowLongToBeat hat keine offene Schnittstelle. Bekannte Bibliotheken und das Decky-Plugin „hltb-for-deck“ (MIT) lesen die interne Suche der Website aus; die Nutzungsbedingungen von HowLongToBeat untersagen nach unserem Kenntnisstand automatisierte Zugriffe. Die Website war aus der Prüfumgebung nicht erreichbar, die Bedingungen wurden daher nicht im Wortlaut gelesen.

**Entscheidung.** ICHI fragt HowLongToBeat nicht selbst ab (kein Scraping). Stattdessen:
- Die Spielseite hat einen Abschnitt **Spieldauer** mit „Auf HowLongToBeat suchen“ bzw. „Auf HowLongToBeat ansehen“; der Knopf öffnet die Seite im Standardbrowser (`hltb_open`, nur `https://howlongtobeat.com/…`).
- Die Zeiten Hauptgeschichte, Mit Extras und Komplett trägt man selbst ein (Stunden mit Komma oder Punkt), optional mit Link oder Nummer der HLTB-Seite. Gespeichert in SQLite (`game_length`, Migration 0010), höchstens 1000 h je Wert.
- Mit Zeiten zeigt die Seite einen Fortschritt aus eigener Spielzeit und Hauptgeschichte („5 h von 10 h gespielt (50 %), noch etwa 5 h“). Die Statistik zeigt „Noch zu spielen“ über alle Spiele mit Zeiten, der Spielvorschlag kennt die neue Art **Kurz** (Hauptgeschichte bis 10 h).
- Einstellung Module → `howLongToBeat`, Standard an.

**Folge.** Kein Ausfall und keine Sperre, wenn HowLongToBeat seine Website ändert; dafür ist das Eintragen Handarbeit. Gibt es später eine erlaubte Schnittstelle, ersetzt sie nur das Eintragen.

## 2. Soundpakete und Menümusik
**Entscheidung.**
- Zwei eingebaute Pakete, „ICHI“ (weiche Sinustöne) und „Retro“ (Rechtecktöne), beide per WebAudio erzeugt, ohne Dateien.
- Eigene Pakete liegen als Ordner im Soundordner (`%APPDATA%\com.ichi.gaminghub\sounds`, Pfad und „Ordner öffnen“ in den Einstellungen). ICHI liest zwei Formate: das eigene `pack.json` (`sounds` je Moment, `music`) und das Format von Audio Loader (Steam-Deck-Dateinamen wie `deck_ui_navigation.wav`, `mappings`, `menu_music.mp3`). Es wird kein Code von Audio Loader übernommen, nur das Dateiformat gelesen.
- Momente: Bewegen, Auswählen, Zurück, Öffnen, Spiel starten, Hinweis; dazu optional Menümusik im Vollbild, die pausiert, solange ein Spiel läuft oder startet.
- Einstellungen: Klänge an/aus, Paket, Lautstärke der Klänge (Standard 60 %), Menümusik an/aus (Standard aus), Lautstärke der Musik (40 %), Vorhören je Moment.
- Ausgeliefert werden Dateien über das Schema `ichi-sound` (nur Hauptfenster, nur GET). Sicherheit: nur einfache Dateinamen im Paketordner, keine Pfade, kein Paketordner als Verknüpfung, nur Audio-Typen (wav, ogg, opus, mp3, flac, m4a), höchstens 4 MB je Klang und 40 MB für Musik, `pack.json` höchstens 256 KB, höchstens 64 Pakete. ICHI lädt keine Pakete aus dem Netz.

## 3. Modulare Seiten
**Entscheidung.** Start (Desktop), Startseite im Vollbild und Spielseite bestehen aus Abschnitten, die man unter Einstellungen → **Seiten** ein- und ausblendet und mit ↑/↓ sortiert; „Standard wiederherstellen“ setzt eine Seite zurück. Gespeichert als `pageLayouts` (je Seite eine Liste aus Kennung und Sichtbarkeit, höchstens 32 Einträge). Unbekannte Kennungen werden ignoriert, neue Abschnitte erscheinen an ihrer Standardstelle. Ist ein Abschnitt über ein Modul abgeschaltet (z. B. Marktdaten), bleibt er unsichtbar und die Seite sagt, wo er wieder angeht.

| Seite | Abschnitte |
|---|---|
| Start | Bühne, Weiterspielen, Bibliothek-Knopf, Sammlungen, Gratis-Spiele, Angebote, Store |
| Startseite im Vollbild | Bühne, Weiterspielen, Favoriten, Sammlungen, Alle Spiele |
| Spielseite | Sammlungen, Spieldauer, Spielverlauf, Marktdaten, Store-Infos, Werkzeuge |

## 4. Plattform-Logos
**Entscheidung.**
- Jede Plattform wird mit ihrem Logo gezeigt: als Marke auf dem Cover (oben links, abschaltbar unter Darstellung → „Plattform-Logo auf Covern“, Standard an), in der Zeile unter dem Cover, in den Plattform-Filtern, in den Einstellungen (Standard-Plattformen, Quellen), bei Freunden, in der Schnellsuche, in der Statistik und auf der Spielseite.
- Die Spielseite nennt die Version als Plakette („Steam-Version“, bei eigenen Spielen „Manuell hinzugefügt“). Gibt es dasselbe Spiel von einer anderen Plattform in der Bibliothek (gleicher Titel ohne ™/®, Groß-/Kleinschreibung und Satzzeichen), steht darunter „Auch in deiner Bibliothek:“ mit je einer Plakette, die zu dieser Version wechselt; installierte zuerst.
- Quelle der Zeichen: die einfarbigen Markenzeichen von **Simple Icons** (Pfaddaten unter CC0-1.0, unverändert übernommen), gezeichnet in der Plattformfarbe aus `tokens.css`. Die Logos selbst sind Marken ihrer Inhaber und dienen in ICHI nur dazu, die Plattform zu benennen; ICHI ist privat und nicht mit den Plattformen verbunden. Für eigene Spiele zeichnet ICHI ein eigenes Ordner-Zeichen. Es werden keine Bilddateien der Hersteller gebündelt.

## Nicht geprüft
Echte Audio-Loader-Pakete, Wiedergabe und Schema `ichi-sound` in WebView2, Öffnen des Soundordners im Explorer, Aufruf echter HowLongToBeat-Seiten; nur unter Windows prüfbar.
