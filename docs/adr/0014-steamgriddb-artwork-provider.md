# ADR-0014: SteamGridDB als optionaler Artwork-Provider

- Status: **Accepted** (2026-12-08). Bedingungen:
  - ~~(1) Die Auslieferung (R2) setzt die Klärung der Nutzungsbedingungen voraus (Anhang OA-1 bis OA-3, OA-7).~~ Gegenstandslos seit 2026-12-10: ICHI wird dauerhaft nicht veröffentlicht (ADR-0013). Private, nicht kommerzielle Nutzung entspricht den allgemeinen Bedingungen; „automated use“ bleibt ein Grund, keine Automatik zu bauen.
  - (2) Das Windows-Backend von `keyring` wird in der Umsetzung nachgewiesen [A].
  - (3) Die Epic-ID für `platform=egs` und die tatsächlichen Antwortfelder werden ~~in R1~~ in der Entwicklung mit einem eigenen Key geprüft (OA-5, OA-6).
  - Die Prüfung im Anhang hat **keinen Blocker für Entwicklung bzw. R1** ergeben, aber ein **mögliches Hindernis für R2** (OA-1).
- Geändert 2026-12-10 (A6, Q1/Q2, ADR-0016 **Accepted**): Für manuelle Spiele ist SteamGridDB Teil des Hinzufügen-Ablaufs. Ein eindeutiger Treffer ist vorausgewählt, die Zuordnung braucht immer die Bestätigung des Nutzers; danach wird Artwork je Typ automatisch geladen (Rang 3), eine manuelle Auswahl hat Vorrang. Für Plattformspiele gilt der bisherige Ablauf.
- Bezug: E1, E6 (präzisiert), ~~E7 mit Ausnahme für den vom Nutzer eingegebenen SteamGridDB-API-Key~~ E7 neu (2026-12-10; eigener Key regulär), D1; unabhängig von Plattformkonten (PO M4); ADR-0001, 0003, 0005, 0010, 0011, 0012, 0013
- Anhang: [0014-anhang-steamgriddb-pruefung.md](0014-anhang-steamgriddb-pruefung.md) mit Quellen und Abrufdatum

## Kontext
**Entscheidung des Projektverantwortlichen (2026-12-08):** SteamGridDB kommt als optionaler Provider in den MVP.

Freigegeben:
- API v2
- manuelle Suche und Auswahl
- Vorschau im Desktop-Modus
- lokaler Cache
- Windows Credential Manager für den Key
- Unabhängigkeit von der Plattform des Spiels

**Nicht im MVP:**
- automatische Ergänzung fehlender Bilder
- automatische Aktualisierung vorhandener Bilder
- Artwork-Verwaltung im Fullscreen

**E7-Ausnahme:** Der Nutzer darf einen eigenen SteamGridDB-API-Key eingeben. ~~Plattform-Zugangsdaten, Passwörter, Session-Cookies und Tokens von Steam und Epic bleiben ausgeschlossen.~~ Seit 2026-12-10 (E7 neu) ist der eigene Key ein regulärer Fall; Plattform-Zugangsdaten regelt ADR-0015. Der SteamGridDB-Connector erhält nie Plattform-Zugangsdaten.

## Optionen
1. **Eigenes Provider-Modul im Core**, getrennt von den Plattformadaptern.
2. Als Teil der Plattformadapter. Verletzt ADR-0006 (offline, nur lesend), **abgelehnt**.
3. HTTP direkt aus dem Frontend. Der Key gelangt dabei in die WebView, und die CSP müsste Remote-Hosts zulassen. Verletzt ADR-0011, **abgelehnt**.

## Entscheidung
Option 1.

### MVP-Umfang
| Teil | MVP | Hinweis |
|---|---|---|
| Stufe 0 Fundament: Opt-in, Key-Ablage, Status, Drosselung, Logging-Schutz | **ja** | |
| Stufe 1 manuelle Suche, Vorschau und Auswahl **im Desktop-Modus** | **ja** | |
| Stufe 1b Identifikation manueller Spiele beim Hinzufügen und Laden von `cover`/`hero`/`logo`/`icon` nach der Zuordnung (ADR-0016) | **ja** (Q1/Q2, 2026-12-10) | ausgelöst durch die Nutzeraktion „Spiel hinzufügen“ bzw. „Zuordnen“; geladene Bilder sind Rang 3 (`steamgriddb_auto`, `is_override = 0`) |
| Stufe 2 automatische Ergänzung bzw. Aktualisierung | **nein** | Die Architektur sieht sie vor (Quelle `steamgriddb_auto`, Tabelle `provider_game_link` mit `link_source`), aktiviert sie aber nicht. |
| Artwork-Verwaltung im Fullscreen | **nein** | Fullscreen zeigt nur das Ergebnis. Die Commands sind UI-neutral und könnten später auch aus dem Fullscreen genutzt werden. |

Im MVP gibt es **keine** Hintergrund-Requests: Jeder Request entsteht durch eine Aktion des Nutzers (Key prüfen, Suchen, Vorschau blättern, Auswählen).

### Architektur
- Modul `ichi-core::providers::steamgriddb`. Es gibt noch keinen allgemeinen Provider-Trait; er kommt erst mit einem zweiten Provider.
- Operationen (async, Netzwerk):
  - `validate_key()`
  - `lookup_by_platform(platform, id)`
  - `search(term)`
  - `list_assets(sgdb_game_id, kind, page)`
  - `download(url)`
- Aufrufer ist das Modul `artwork` (Auswahl-Flow), angestoßen von Commands in `ichi-app`. Plattformadapter rufen Provider nie auf und bleiben offline.
- Netzwerk gibt es nur in diesem Modul, auf der Tokio-Runtime. Bildverarbeitung und DB laufen über `spawn_blocking` (ADR-0005, ADR-0010).
- **HTTP-Client:** neue Abhängigkeit `reqwest` (Features `rustls-tls`, `json`). `tauri-plugin-http` scheidet aus, weil `ichi-core` frei von Tauri bleibt.
- **Timeouts:** Verbindungsaufbau 5 s, Request 15 s, Bild-Download 30 s [A, kalibrieren]. Alles ist abbrechbar über das `CancellationToken`.
- **Drosselung:** Die Rate-Limits sind nicht dokumentiert (Anhang P9). Deshalb: höchstens 2 parallele Requests, etwa 1 Request/s; bei `429` gilt `Retry-After`, sonst Backoff, Status `rate_limited`.
- **Status** (`provider_status`, Event `provider_status_changed`): `disabled` (Standard), `no_key`, `unchecked`, `ok`, `invalid_key` (bei 401), `offline`, `rate_limited`, `error{code}`. Jeder Status außer `ok` sperrt nur die Provider-Funktionen.
- **API (verifiziert, Anhang P1–P8):**
  - Basis `https://www.steamgriddb.com/api/v2`, `Authorization: Bearer <key>`
  - `GET /games/steam/{appid}` und `GET /search/autocomplete/{term}`
  - `GET /{grids|heroes|logos|icons}/game/{id}?page=&limit=50&nsfw=false&humor=false&epilepsy=false&types=static&mimes=…`
  - Keine Upload- oder Lösch-Endpunkte, keine Mehrfach-ID-Abfragen.
- **Host-Bindung:** API-Host fest. Bild-Downloads nur von Hosts aus einer Allowlist, die aus den `url`/`thumb`-Feldern ermittelt wird [A, OA-6]. HTTPS, keine Weiterleitung auf fremde Hosts.

### Zuordnung Spiel → SteamGridDB-Spiel
1. Steam-Spiele: `GET /games/steam/{appid}` [V]. Epic-Spiele: `platform=egs` nur, wenn OA-5 das ID-Format klärt, sonst Titelsuche.
2. Sonst Titelsuche mit `game.display_title`. Der Nutzer wählt den Treffer **immer selbst**, auch bei nur einem Treffer, denn es gibt keine Automatik im MVP. Manuelle Spiele: Suchbegriff aus `ProductName` der Exe bzw. Dateiname; ein eindeutiger Treffer ist vorausgewählt und wird erst mit Bestätigung gespeichert (Q1, ADR-0016); mehrdeutige Treffer wählt immer der Nutzer (A6).
3. Gespeichert in `provider_game_link(game_id PK, provider, remote_game_id, link_source 'user'|'auto', matched_by 'platform_id'|'title', updated_at)`.
   - Im MVP kommt nur `user` vor. Ein Treffer über die Plattform-ID wird vorgeschlagen, aber erst mit der Auswahl gespeichert.
   - Der Nutzer kann die Zuordnung korrigieren.
   - **E1:** Die Zuordnung hängt am kanonischen `game`. Sie ist keine Identitätsauflösung und führt nichts zusammen.

### Datenmodell und Vorrangregel (verbindlich, je Game und Artwork-Typ)
Die Tabelle `artwork` aus ADR-0010 wird additiv erweitert:
- `source`: `user_file` | `steamgriddb` | `steam_librarycache` | (später `steamgriddb_auto`)
- `remote_asset_id?`, `remote_game_id?`, `author_name?`
- Die Remote-URL wird nur intern gespeichert und nie über IPC ausgeliefert.

**Prioritäten**

| Rang | Quelle | Art |
|---|---|---|
| 1 | eigenes Bild (`user_file`) | manuell |
| 2 | manuell gewählte SteamGridDB-Grafik (`steamgriddb`) | manuell |
| 3 | automatisch bezogen (MVP: `steam_librarycache`; später `steamgriddb_auto`) | automatisch |
| – | generiertes Fallback | kein Datensatz |

**Genau eine aktive manuelle Auswahl je `(game_id, kind)`**
- Durchgesetzt per Datenbank:
  - `CHECK (is_override = (source IN ('user_file','steamgriddb')))`: Die Quelle bestimmt, ob eine Auswahl manuell ist.
  - `CREATE UNIQUE INDEX ux_artwork_manual ON artwork(game_id, kind) WHERE is_override = 1`
- Damit können Rang 1 und 2 nie gleichzeitig aktiv sein; sie beschreiben nur die Einordnung.
- **Ersetzungslogik:** Eine neue manuelle Auswahl läuft in **einer Transaktion**: alten manuellen Datensatz löschen, neuen einfügen.
- **Alte Datei:** Empfehlung **löschen**, nach erfolgreichem Commit, mit Original und `w300`. Es gibt keine Historie, keinen Speicherzuwachs, keine Waisen.
  - Scheitert das Löschen, erledigt es ein Aufräumen beim nächsten Start: Dateien in `app_data_dir\artwork\`, auf die kein Datensatz verweist, werden entfernt.
  - Ein „Rückgängig“ ist nicht gefordert. Der Nutzer kann neu wählen.

**Invariante „Automatik überschreibt nie manuell“**
- Automatische Prozesse (Scan bzw. `librarycache`-Import, später `steamgriddb_auto`) schreiben ausschließlich Datensätze mit `is_override = 0`. Sie ändern oder löschen keinen Datensatz mit `is_override = 1` und keine Datei, auf die ein solcher verweist.
- Durchsetzung:
  - Das Repository bietet getrennte Funktionen `upsert_auto_artwork` (filtert `WHERE is_override = 0`) und `set_manual_artwork`.
  - Automatik-Code hat keinen Zugriff auf `set_manual_artwork`.
  - CHECK und Unique-Index sichern zusätzlich auf DB-Ebene.
- Aktiv ist der manuelle Datensatz, falls vorhanden, sonst der automatische, sonst das Fallback. Automatische Datensätze bleiben **unter** einer manuellen Auswahl erhalten, damit „Auswahl entfernen“ sofort auf die automatische Quelle zurückfällt.

**Testfälle (Pflicht)**

| ID | Fall | Erwartung |
|---|---|---|
| T-INV-1 | Manuelles Cover existiert; danach `librarycache`-Import mit neuem Cover | aktives Cover unverändert manuell; manueller Datensatz und Datei bytegleich; der automatische Datensatz darf aktualisiert sein |
| T-INV-2 | Aufruf von `upsert_auto_artwork` für ein Spiel und einen Typ mit manueller Auswahl | kein manueller Datensatz verändert |
| T-INV-3 | `user_file` gesetzt, danach SteamGridDB-Auswahl (und umgekehrt) | genau ein Datensatz mit `is_override=1`; alte Datei gelöscht; aktiv ist die neue Wahl |
| T-INV-4 | Direktes Einfügen eines zweiten manuellen Datensatzes | DB lehnt ab (Unique-Index) |
| T-INV-5 | Datensatz `source='steam_librarycache'` mit `is_override=1` | DB lehnt ab (CHECK) |
| T-INV-6 | Manuelle Auswahl entfernen | aktiv ist `librarycache`, falls vorhanden, sonst das Fallback |
| T-INV-7 | Cache leeren | manuelle Dateien bleiben; abgeleitete Dateien werden neu erzeugt |

### Cache und Ablage
| Art | Ort | Verhalten beim Cache-Leeren |
|---|---|---|
| Manuell gewählte SteamGridDB-Bilder (Original + `w300`) | `app_data_dir\artwork\<gameId>\` | **bleiben** (Wahl des Nutzers, offline verfügbar) |
| Vorschaubilder (`thumb`) | `app_cache_dir\sgdb-preview\` | flüchtig; Limit 100 MB, Dateien älter als 7 Tage werden beim Start gelöscht [A, Werte] |
| (später) automatische SteamGridDB-Bilder | `app_cache_dir\sgdb\` | dürfen verschwinden; LRU-Limit |

- Wird der Provider deaktiviert oder der Key entfernt, werden die Vorschauen gelöscht. Manuell gewählte Bilder bleiben, bis der Nutzer sie entfernt.

### Vorschau
- Die WebView lädt keine Remote-Bilder (CSP, ADR-0011).
- `sgdb_list_assets(gameId, kind, page)` lädt die `thumb`-Bilder im Core und liefert `{assetRef, previewUrl: "http://ichi-img.localhost/preview/<token>", author|null}` (URL-Form nach ADR-0010 „Auslieferung“, präzisiert 2026-12-08 nach S3) sowie Paging-Angaben (`page`, `total`).
- `sgdb_select(gameId, kind, assetRef)` lädt das Original, verarbeitet es (ADR-0010: Maße, Dominanzfarbe, Alpha, `w300`) und setzt die manuelle Auswahl.
- Tokens sind zufällig und kurzlebig, sie liegen nur im Speicher.
- Präzisierungen vom 2026-12-08 (CD RQ-AW4, AW7, AW8):
  - `sgdb_list_assets` liefert `page`, `total` und `hasMore`. `hasMore` wird aus `total` und den Paging-Feldern der API abgeleitet.
  - `sgdb_status` liefert bei `rate_limited` zusätzlich `retryAfterSec | null` (aus `Retry-After`, sonst aus dem Backoff).
  - Vorschau je Kandidat (RQ-SM2, 2026-12-10): nachgeladen über `sgdb_candidate_preview(remoteGameId)` (ein Grids-Request je Kandidat, höchstens die ersten 6, gedrosselt), Auslieferung über `ichi-img` `preview/<token>`.
  - Kandidaten der Titelsuche: `{remoteGameId, name, verified}`. **`releaseYear` liefert die API nicht** (Schema `Game` mit `id, name, types, verified`, Anhang P4), daher gibt es das Feld nicht.

### API-Key (E7-Ausnahme)
- Ablage im Windows Credential Manager über `keyring` [A]; Fallback DPAPI über die `windows`-Crate. Seit 2026-12-10 als erster Teil des gemeinsamen `SecretStore` (ADR-0015, Ziel `ichi/steamgriddb/key`), weil SteamGridDB vor den Konto-Connectors kommt (O-SM4). Voraussetzung ist die Artwork-Pipeline aus ADR-0010 (auf master noch nicht umgesetzt).
- Nie in DB, Logs (ADR-0012), IPC-Antworten oder Events (ADR-0003).
- IPC:
  - `sgdb_key_set(key)`: nur schreiben, prüft den Key danach
  - `sgdb_key_clear()`
  - `sgdb_status()` → `{enabled, status, keyConfigured}`
- Prüfung durch einen günstigen Request beim Setzen. `401` führt zu `invalid_key`: Provider-Funktionen sind gesperrt, Hinweis in den Einstellungen, keine Wiederholungsschleife. Der Rest der App ist unberührt.

### Datenschutz
- An SteamGridDB übertragen werden:
  - Suchbegriffe (Spieltitel)
  - Steam-appid (eventuell Epic-ID)
  - der API-Key, der den Nutzer identifiziert
  - die IP-Adresse
  - Zeitpunkte bzw. Muster der Abfragen
- Laut Anhang P17 protokolliert der Anbieter für die Website die IP-Adresse; für die API ist das nicht beschrieben.
- **Nicht** übertragen werden Spielzeit, Sessions, Pfade, Konto- oder Systemdaten.
- **UI-Hinweis ist Pflicht** beim Aktivieren (Opt-in, Standard aus), mit Zweck, Daten und Link auf die Nutzungsbedingungen bzw. die Datenschutzerklärung des Anbieters.

### Anforderungen an den Creative Director
- **Einstellungen (Desktop):** Provider an/aus, Eingabe und Entfernen des Keys (maskiert), Status, Datenschutzhinweis.
- **Desktop-Dialog „Artwork ändern“** je Typ:
  - Wahl zwischen eigener Datei und SteamGridDB
  - Zuordnung des Spiels bestätigen bzw. korrigieren (Treffer der Titelsuche)
  - Vorschauraster mit Paging
  - Lade-, Leer- und Fehlerzustände (insbesondere `invalid_key`, `offline`, `rate_limited`)
  - Kennzeichnung der aktiven Quelle
  - „Auswahl entfernen“
- **Namensnennung:** `author.name` in Vorschau bzw. Details anzeigen (empfohlen, OA-3).
- **Fullscreen:** keine Verwaltung, nur Anzeige.

### Anforderungen an den Core Developer
- Migration: `artwork`-Erweiterung mit CHECK und partiellem Unique-Index, `provider_game_link`, `provider_status`.
- Repository-Trennung `upsert_auto_artwork` und `set_manual_artwork`, Ersetzung in einer Transaktion, Aufräumen verwaister Dateien beim Start.
- Modul `providers::steamgriddb` mit `reqwest`, Drosselung, Timeouts und Host-Allowlist; `keyring`-Anbindung.
- Commands `sgdb_*` und die Vorschau-Route `preview/<token>` im `ichi-img`-Handler (ADR-0010).
- Tests T-INV-1 bis T-INV-7 und Provider-Fehlertests (`401`, `429`, Timeout, offline → Bibliothek und Start unberührt; Key nie in Logs, IPC oder DB; kein Request bei deaktiviertem Provider).

## Konsequenzen
- Erstmals Netzwerkzugriff und ein Geheimnis im Produkt, aber opt-in, nur auf Nutzeraktion und gekapselt. Der Basisbetrieb bleibt offline.
- Neue Abhängigkeiten: `reqwest` (rustls), `keyring` [A].
- Rechtliche Unsicherheit wegen „personal, non-commercial use“ und „automated use“ (Anhang P12/P13). Bis zur Klärung ist eine Auslieferung mit diesem Provider gesperrt (ADR-0013 #15, R2).

## Offene Abnahmepunkte
OA-1 bis OA-7 aus dem Anhang. Für R2 maßgeblich: OA-1, OA-2, OA-3, OA-7.
