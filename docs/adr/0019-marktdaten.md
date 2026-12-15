# ADR-0019: Marktdaten – aktuelle Spielerzahl und beste Preise

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`. Freigabe des PO am 2026-12-14 um 23:39: „Ignoriere die Blocker und baue alles so wie du es brauchst.“
- Grundlage: Auftrag des PO vom 2026-12-14: SteamDB-Infos wie bester Preis und gleichzeitige Spieler.
- Bezug: ADR-0001 (Basisbetrieb ohne Netz), ADR-0011 (CSP, nur Core spricht mit dem Netz), ADR-0012 (Logging)

## Kontext
SteamDB hat keine öffentliche API und untersagt Scraping. Dieselben Zahlen gibt es aus erlaubten Quellen.

## Entscheidung
- **Spieler gerade:** offizielle, schlüssellose Steam Web API `ISteamUserStats/GetNumberOfCurrentPlayers` (gleiche Zahl, die SteamDB zeigt). Nur für Spiele mit Steam-App-ID.
- **Bester Preis und historischer Tiefstpreis:** öffentliche, schlüssellose CheapShark-API (PC-Key-Stores wie Steam, GOG, Epic, Ubisoft, EA, Humble, Fanatical). Gesendet wird nur die Steam-App-ID oder der genaue Titel. Preise in US-Dollar; die Oberfläche nennt Währung und Quelle.
- Keine Zugangsdaten, keine Kontodaten. Nur der Core ruft ab (ADR-0011).
- Zwischenspeicher nur im Speicher: Spieler 5 min, Angebote 3 h, Store-Liste 24 h; höchstens fünf Angebote je Spiel.
- **Einstellung `marketData`**, Standard **an**. Aus: es wird nichts abgerufen.

## Folgen
- Ohne Netz wird der Marktdaten-Bereich ausgeblendet; die übrige Detailansicht ist nicht betroffen.
- CheapShark kennt keine Euro-Preise; eine Umrechnung ist bewusst nicht eingebaut.
- Live-Abrufe sind in dieser Umgebung nicht geprüft (Proxy blockiert), nur Parser-Tests mit Beispielantworten.
- Standard aus (Integration 2026-12-15); der Nutzer schaltet Marktdaten selbst ein.
- Standard bleibt **an** (Entscheidung 2026-12-15 im Rahmen der PO-Freigabe); abschaltbar unter Einstellungen → Module → Marktdaten.
