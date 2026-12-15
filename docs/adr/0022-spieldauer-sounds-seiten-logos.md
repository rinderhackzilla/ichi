# ADR-0022: Soundpakete, modulare Seiten und Plattform-Logos (Spieldauer entfernt)

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`.
- Grundlage: Aufträge des PO vom 2026-12-15: „Howlongtobeat direkt einbauen, Sound Loader für Full screen etc auch. Aber als Setting alles. Baue die Seiten Modular auf. Das soll richtig gut werden“ und „Mir ist wichtig dass das Ding echt polished wird. Baue auch die Logos der Plattformen ein, bei Cover, Einstellungen, Filter und auf der Detailseite damit man weiß welche Version man spielt“.
- Bezug: ADR-0011 (Sicherheitsmodell), ADR-0017 (Design), ADR-0021 (Module)

## 1. Spieldauer nach HowLongToBeat (entfernt 2026-12-15)
**Entscheidung des Nutzers (2026-12-15):** HowLongToBeat wird komplett herausgenommen.

**Hintergrund.** HowLongToBeat hat keine offene Schnittstelle. Bibliotheken und das Decky-Plugin „hltb-for-deck“ (MIT) rufen die interne Suche der Website ab. HowLongToBeat gehört zu IGN/Ziff Davis; deren Nutzungsbedingungen (ziffdavis.com/terms-of-use, geprüft 2026-12-15) untersagen „any robot, spider, site search and/or retrieval application, or other device to crawl, scrape, database scrape, screen scrape, harvest, gather, extract, retrieve or index any portion of the Services“. Ein automatischer Abruf wurde deshalb nicht gebaut; die zuvor von Duet umgesetzte Variante mit Zeiten von Hand und Link zur Seite ist ebenfalls entfernt.

**Folge.**
- Kein Abschnitt „Spieldauer“ auf der Spielseite, kein „Noch zu spielen“ in der Statistik, keine Vorschlagsart „Kurz“, keine Einstellung `howLongToBeat`; die Commands `game_lengths_list`, `game_length_set`, `hltb_open` sind entfernt.
- Migration 0010 (`game_length`) bleibt in der Liste, weil Datenbanken schon auf Version 10 stehen können (nur vorwärts, ADR-0005). Migration 0011 entfernt die Tabelle samt eingetragener Zeiten.
- Gespeicherte Einstellungen mit `howLongToBeat` oder `suggestMode: "short"` laden weiter; „short“ fällt auf „Gemischt“ zurück, ein Abschnitt `length` in den Seiten wird übersprungen.

## 2. Soundpakete und Menümusik
**Entscheidung.**
- Zwei eingebaute Pakete, „ICHI“ (weiche Sinustöne) und „Retro“ (Rechtecktöne), beide per WebAudio erzeugt, ohne Dateien.
- Eigene Pakete liegen als Ordner im Soundordner (`%APPDATA%\com.ichi.gaminghub\sounds`, Pfad und „Ordner öffnen“ in den Einstellungen). ICHI liest zwei Formate: das eigene `pack.json` (`sounds` je Moment, `music`) und das Format von Audio Loader (Steam-Deck-Dateinamen wie `deck_ui_navigation.wav`, `mappings`, `menu_music.mp3`). Es wird kein Code von Audio Loader übernommen, nur das Dateiformat gelesen. Audio Loader selbst enthält keine Klangdateien; es ersetzt die Steam-Deck-Klänge des Steam-Clients. Diese Originaldateien liest ICHI als Paket „Steam Deck“ (`steam:deck`) direkt aus `<Steam>\steamui\sounds` der eigenen Installation (Registry-Erkennung); sie werden weder kopiert noch mitgeliefert.
- Momente: Bewegen, Auswählen, Zurück, Öffnen, Spiel starten, Hinweis; dazu optional Menümusik im Vollbild, die pausiert, solange ein Spiel läuft oder startet.
- Einstellungen: Klänge an/aus, Paket, Lautstärke der Klänge (Standard 60 %), Menümusik an/aus (Standard aus), Lautstärke der Musik (40 %), Vorhören je Moment.
- Ausgeliefert werden Dateien über das Schema `ichi-sound` (nur Hauptfenster, nur GET). Sicherheit: nur einfache Dateinamen im Paketordner, keine Pfade, kein Paketordner als Verknüpfung, nur Audio-Typen (wav, ogg, opus, mp3, flac, m4a), höchstens 4 MB je Klang und 40 MB für Musik, `pack.json` höchstens 256 KB, höchstens 64 Pakete. ICHI lädt keine Pakete aus dem Netz.

## 3. Modulare Seiten
**Entscheidung.** Start (Desktop), Startseite im Vollbild und Spielseite bestehen aus Abschnitten, die man unter Einstellungen → **Seiten** ein- und ausblendet und mit ↑/↓ sortiert; „Standard wiederherstellen“ setzt eine Seite zurück. Gespeichert als `pageLayouts` (je Seite eine Liste aus Kennung und Sichtbarkeit, höchstens 32 Einträge). Unbekannte Kennungen werden ignoriert, neue Abschnitte erscheinen an ihrer Standardstelle. Ist ein Abschnitt über ein Modul abgeschaltet (z. B. Marktdaten), bleibt er unsichtbar und die Seite sagt, wo er wieder angeht.

| Seite | Abschnitte |
|---|---|
| Start | Bühne, Weiterspielen, Bibliothek-Knopf, Sammlungen, Gratis-Spiele, Angebote, Store |
| Startseite im Vollbild | Bühne, Weiterspielen, Favoriten, Sammlungen, Alle Spiele |
| Spielseite | Sammlungen, Spielverlauf, Marktdaten, Store-Infos, Werkzeuge |

## 4. Plattform-Logos
**Entscheidung.**
- Jede Plattform wird mit ihrem Logo gezeigt: als Marke auf dem Cover (oben links, abschaltbar unter Darstellung → „Plattform-Logo auf Covern“, Standard an), in der Zeile unter dem Cover, in den Plattform-Filtern, in den Einstellungen (Standard-Plattformen, Quellen), bei Freunden, in der Schnellsuche, in der Statistik und auf der Spielseite.
- Die Spielseite nennt die Version als Plakette („Steam-Version“, bei eigenen Spielen „Manuell hinzugefügt“). Gibt es dasselbe Spiel von einer anderen Plattform in der Bibliothek (gleicher Titel ohne ™/®, Groß-/Kleinschreibung und Satzzeichen), steht darunter „Auch in deiner Bibliothek:“ mit je einer Plakette, die zu dieser Version wechselt; installierte zuerst.
- Quelle der Zeichen: die einfarbigen Markenzeichen von **Simple Icons** (Pfaddaten unter CC0-1.0, unverändert übernommen), gezeichnet in der Plattformfarbe aus `tokens.css`. Die Logos selbst sind Marken ihrer Inhaber und dienen in ICHI nur dazu, die Plattform zu benennen; ICHI ist privat und nicht mit den Plattformen verbunden. Für eigene Spiele zeichnet ICHI ein eigenes Ordner-Zeichen. Es werden keine Bilddateien der Hersteller gebündelt.

## Nicht geprüft
Echte Audio-Loader-Pakete, Wiedergabe und Schema `ichi-sound` in WebView2, Öffnen des Soundordners im Explorer; nur unter Windows prüfbar.
