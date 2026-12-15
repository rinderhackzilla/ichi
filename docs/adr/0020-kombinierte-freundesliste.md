# ADR-0020: Kombinierte Freundesliste

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`. Freigabe des PO am 2026-12-14 um 23:39: „Ignoriere die Blocker und baue alles so wie du es brauchst.“
- Grundlage: Auftrag des PO vom 2026-12-14: Freundeslisten aller Plattformen in einer kombinierten Liste.
- Bezug: ADR-0013 (nur eigene Zugangsdaten, nur lesend), ADR-0015 (Konto-Connectors, `SecretStore`)

## Entscheidung
- Befehl `friends_list` liefert alle Freunde aller angebundenen Konten mit Plattform, Status (online, beschäftigt, abwesend, offline), aktuellem Spiel und, wenn das Spiel in der Bibliothek ist, dessen `gameId`. Dazu je Plattform einen Zustand: `ok`, `notConnected`, `unsupported`, `failed` (mit Fehlercode, z. B. private Freundesliste).
- **Steam:** `ISteamUser/GetFriendList` und `GetPlayerSummaries` mit dem eigenen Web-API-Key des Nutzers. Private Freundesliste → `ACCOUNT_PROFILE_PRIVATE`.
- **Nicht umgesetzt (`unsupported`):**
  - GOG und Epic: nur über Client-Tokens des jeweiligen Launchers erreichbar, die in Plugins eingebettete Client-Secrets voraussetzen. Das ist durch die Lizenz- und Sicherheitsregeln ausgeschlossen.
  - Ubisoft, EA, Battle.net: keine Kontoanbindung (ADR-0018).
- Oberfläche: Freunde-Seite (gruppiert nach Im Spiel, Online, Offline), Freunde-Dock in der Seitenleiste, Hinweise, wenn ein Freund online kommt oder ein Spiel startet (höchstens drei je Aktualisierung).

## Folgen
- Die Liste ist zurzeit eine Steam-Freundesliste mit Platz für weitere Plattformen.
- Für weitere Plattformen braucht es offizielle Schnittstellen mit eigenen Zugangsdaten.
- **Nachtrag 2026-12-15:** Der PO hat die Blocker aufgehoben („baue alles so wie du es brauchst“). GOG und Epic bleiben trotzdem draußen: Die Wege über Legendary/Heroic bzw. GOG-Galaxy-Plugins nutzen die in den offiziellen Launchern eingebetteten Client-IDs und -Secrets. Diese gehören Epic und GOG, nicht dem Nutzer; ihre Nutzung würde eine Zugangskontrolle eines Dritten umgehen, die der PO nicht freigeben kann. Sobald Epic oder GOG eine offizielle Schnittstelle mit eigenen Zugangsdaten anbieten, lässt sich die Plattform ohne Umbau ergänzen (Zustand `unsupported` → `ok`).
- Freunde-Hinweise lassen sich unter Einstellungen → Module abschalten (bis 2026-12-15 „Online & Hinweise“) (`friendAlerts`, Standard aus).
