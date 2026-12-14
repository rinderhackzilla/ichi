# ADR-0020: Kombinierte Freundesliste

- Status: **Proposed** (2026-12-15), umgesetzt auf Branch `claude/complete-hub` (nur Steam).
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
- Für weitere Plattformen braucht es offizielle Schnittstellen mit eigenen Zugangsdaten; der PO entscheidet, ob Alternativen geprüft werden.
