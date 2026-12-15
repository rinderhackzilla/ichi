# ADR-0012: Logging und Diagnose

- Status: **Accepted** (2026-12-08)
- Bezug: E5 (Daten bleiben lokal), E7; ADR-0003, ADR-0007, ADR-0014, ADR-0015
- Erweitert 2026-12-10 (ADR-0015, Konto-Connectors): Zugangsdaten und Kontodaten aller Plattformen.

## Kontext
- Die Fehlersuche bei Adaptern, Session-Zuordnung und optionalen Providern braucht Logs.
- E5 und E7 verlangen Datensparsamkeit und Lokalität.

## Entscheidung
**Technik:** `tracing` mit Datei-Appender und täglicher Rotation (höchstens 7 Dateien) in `app_log_dir`. Level `info`, umschaltbar auf `debug` über die Settings.

**Nur lokal.** Keine Telemetrie, kein Crash-Upload.

**Nie geloggt, auch nicht auf `debug`:**
- Prozesslisten bzw. nicht zugeordnete Prozesse (ADR-0007)
- Dateiinhalte von Launchern, Kontonamen, SteamIDs
- **API-Keys, `Authorization`- und andere Request-Header, Request- bzw. Response-Bodies von Providern** (ADR-0014; der SteamGridDB-Key ist eine E7-Ausnahme und bleibt trotzdem geheim). Ebenso nicht: Suchbegriffe, die an Provider gehen. HTTP-Fehler werden nur mit Host, Pfad ohne Query, Statuscode und Dauer protokolliert.
- **Konto-Connectors (ADR-0015):** Tokens, Cookies, `Set-Cookie`, Login-URLs mit Parametern, Redirect-URLs, Response-Bodies, Konto-IDs, Kontonamen, E-Mail-Adressen, Bestelldaten. Geloggt werden nur Plattform, Aktion, Host, Pfad ohne Query, Statuscode, Dauer, Anzahl synchronisierter Einträge und Fehlercode.

**Pfade** werden gekürzt: Das Nutzerprofil wird zu `%USERPROFILE%`.

**Fehlercodes:** dieselben stabilen Codes wie im IPC (ADR-0003). Die Details in der UI zeigen Code und Zeitpunkt, keine Rohlogs.

**Diagnose für den Nutzer (später):** „Logs-Ordner öffnen“. Kein automatischer Versand.

**Umsetzung:** HTTP-Client-Middleware bzw. -Logging (falls ADR-0014 umgesetzt wird) ist so konfiguriert, dass Header nicht ausgegeben werden. Ein Test prüft, dass ein Test-Key nach einem fehlschlagenden Request nicht in der Logdatei steht. Derselbe Test gilt je Connector für Token und Cookie.

## Konsequenzen
Fehlerberichte brauchen die aktive Weitergabe der Logdatei durch den Nutzer.
