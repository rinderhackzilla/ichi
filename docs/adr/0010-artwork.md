# ADR-0010: Artwork-Cache, Overrides und Bildauslieferung

- Status: **Accepted** (2026-12-08)
- Bezug: E6 (präzisiert), E7, D1; ADR-0005, ADR-0011, ADR-0013; Provider-Erweiterung: ADR-0014
- Präzisiert 2026-12-08 (Spike S3, ohne Änderung der Entscheidung): URL-Form der Auslieferung unter WebView2.
- Geändert 2026-12-10 (ADR-0013 neu, ADR-0015): R2 für `librarycache` entfällt. Bilder aus Konto-Syncs (Plattform-Bild-URLs, Erfolgs-Icons) und Steam-CDN-Bilder sind seit P3 (2026-12-10) „automatische“ Quellen (Rang 3), laufen über den Core-Cache und erscheinen nie als Remote-URL in der WebView.

## Kontext
- D1: Eigene Artwork-Dateien sind eine Soll-Funktion; Overrides haben immer Vorrang.
- E6 ist präzisiert: Externe Anbieter gibt es nur als optionalen Provider (ADR-0014, SteamGridDB).
- Verbindliche Priorität des Projektverantwortlichen (2026-12-08), **je Artwork-Typ**:
  1. eigenes Bild
  2. manuell gewähltes SteamGridDB-Bild
  3. automatisch bezogenes Artwork (MVP: Steam `librarycache`; seit 2026-12-10 auch Plattform-Artwork aus Konto-Syncs und Steam-CDN, P3; Steam-CDN nur bei verbundenem Steam-Konto, M4). Reihenfolge innerhalb von Rang 3: lokale Datei vor Download. Für manuelle Spiele ist SteamGridDB nach der Identifikation die automatische Quelle (ADR-0016, Q2: nach bestätigter Zuordnung automatisch; Typen mit manueller Auswahl werden übersprungen).
  4. danach das generierte Fallback
- Pro Spiel und Typ gibt es genau **eine** aktive manuelle Auswahl. Eine neue manuelle Auswahl ersetzt die vorherige.
- Automatik überschreibt nie eine manuelle Auswahl.

## Entscheidung

**Datenmodell `artwork`** (additive Migration):

| Feld | Bedeutung |
|---|---|
| `id`, `game_id`, `kind` | `kind`: `cover`/`hero`/`logo`/`icon` |
| `source` | `user_file`, `steam_librarycache`; Provider-Quellen nach ADR-0014 (`steamgriddb`, später `steamgriddb_auto`) |
| `is_override` | `1` = manuelle Auswahl. Abgeleitet aus der Quelle: `CHECK (is_override = (source IN ('user_file','steamgriddb')))` |
| `file_path` | relativer Pfad im jeweiligen Speicherort |
| `width`, `height`, `dominant_color`, `has_alpha` | ermittelt bei der Verarbeitung |
| `created_at` | Zeitpunkt der Verarbeitung |

- **Eindeutigkeit:** `CREATE UNIQUE INDEX ux_artwork_manual ON artwork(game_id, kind) WHERE is_override = 1`.
- Die Varianten `original` und `w300` liegen als Dateien nebeneinander.

**Aktives Artwork je `game` und `kind`**
1. der manuelle Datensatz (Rang 1 oder 2; beide können wegen der Eindeutigkeit nie gleichzeitig existieren)
2. sonst automatisch: `steam_librarycache`
3. sonst Fallback im Frontend

**Manuelle Auswahl (D1, ADR-0014)**
- Eine neue Auswahl ersetzt in einer Transaktion den bisherigen manuellen Datensatz desselben Typs, egal aus welcher Quelle.
- Die ersetzte Datei (Original + `w300`) wird nach dem Commit **gelöscht**. Verwaiste Dateien entfernt ein Aufräumen beim Start.
- Eigene Datei: Der Nutzer wählt JPEG, PNG oder WebP. Der Core prüft den Typ über die Signatur, ein Größenlimit (z. B. 20 MB [A]) und die Dekodierbarkeit. Danach kopiert er die Datei nach `app_data_dir\artwork\<gameId>\<kind>-<id>.<ext>`.
- „Auswahl entfernen“ löscht Datensatz und Datei. Danach greift die automatische Quelle bzw. das Fallback.

**Präzisierungen vom 2026-12-08** (CD `artwork-change.md` §7, ohne Änderung der Entscheidung)
- **Vorschau vor Übernahme bei eigenen Dateien** (RQ-AW1, beantwortet O-AW1 mit „Staging umsetzen“):
  - `artwork_preview_file(gameId, kind)` öffnet den Dateidialog im Core, prüft die Datei, legt eine Staging-Kopie in `app_cache_dir\artwork-staging\` ab und liefert `{stagingRef, previewUrl, width, height, hasAlpha, warnings[]}` (`previewUrl` in der Form aus „Auslieferung“).
  - `artwork_commit(stagingRef)` führt die Ersetzung durch: Kopie nach `app_data_dir`, Transaktion.
  - Nicht übernommene Staging-Dateien werden beim Schließen des Dialogs bzw. beim App-Start gelöscht.
  - Eine SteamGridDB-Auswahl hat keine Staging-Stufe; die Vorschau ist das `thumb` (ADR-0014).
- **Fehlercodes des Datei-Imports** (RQ-AW2): `ARTWORK_FORMAT_UNSUPPORTED`, `ARTWORK_TOO_LARGE{maxMb}`, `ARTWORK_FILE_NOT_FOUND`, `ARTWORK_DECODE_FAILED`, `ARTWORK_WRITE_FAILED`.
  - Warnungen (keine Fehler): `ARTWORK_BELOW_MIN_SIZE{min}`, `ARTWORK_ASPECT_MISMATCH{ratio}`, `ARTWORK_LOGO_NO_ALPHA`.
- **Manuelle Datei fehlt** (RQ-AW3):
  - Fehlt die Datei einer manuellen Auswahl, bleibt der **Datensatz erhalten**; es wird nicht automatisch gelöscht. Das ist konsistent mit der Invariante.
  - Wirksam ist für die Anzeige die nächste verfügbare Quelle. Das DTO meldet `manualMissing: true`. Der Nutzer entscheidet über neue Wahl oder „Auswahl entfernen“.
  - Das Aufräumen beim Start löscht nur verwaiste **Dateien**, nie Datensätze.
- **Wirksames Artwork je Typ (DTO):** `{source: 'user_file'|'steamgriddb'|'steam_librarycache'|'fallback', author|null, width|null, height|null, dominantColor|null, hasAlpha|null, availableSources[], manualMissing}`. Die genaue Form gehört zur Umsetzung.
- **Event** `artwork_changed{gameId, kind}` (RQ-AW5), nur IDs (ADR-0003). Es wird ausgelöst bei jeder Änderung des wirksamen Artworks, auch durch die Automatik.

**Invariante:** Automatische Prozesse schreiben nur `is_override = 0` und verändern bzw. löschen nie manuelle Datensätze oder deren Dateien. Durchsetzung über getrennte Repository-Funktionen sowie CHECK und Unique-Index; Testfälle in ADR-0014 (T-INV-1 bis T-INV-7).

**Verarbeitung**
- Einmalig beim Einlesen, mit `image`: `width`, `height`, `dominant_color` (32×32-Durchschnitt), `has_alpha`, Thumb `w300` (JPEG q85).
- Kein vorgerechneter Blur; der Blur entsteht per CSS auf `w300`.

**Speicher**
- Abgeleitete Dateien (Kopien aus `librarycache`, Thumbs automatischer Quellen) liegen in `app_cache_dir`; sie dürfen gelöscht werden.
- **Manuelle Auswahlen** (eigene Dateien und gewählte SteamGridDB-Bilder) liegen in `app_data_dir\artwork\` und überleben das Leeren des Caches.
- Quelldateien der Launcher werden nur gelesen.

**Auslieferung** (präzisiert 2026-12-08 nach S3)
- Eigenes URI-Schema `ichi-img`, registriert per `register_asynchronous_uri_scheme_protocol`. Die UI bekommt keine Pfade.
- *Durch Spike nachgewiesen (S3):* Unter Windows ist der Host in der WebView immer `ichi-img.localhost`; die ID kann nicht im Host stehen. Der Rust-Handler sieht die normalisierte Form `ichi-img://localhost/<pfad>`.
- *Entscheidung Architect:* Die ID steht im **Pfad**:
  - Artwork: `http://ichi-img.localhost/<artworkId>/<variant>` (`variant` = `original` | `w300`)
  - Provider-Vorschau (ADR-0014): `http://ichi-img.localhost/preview/<token>`
  - Staging-Vorschau eigener Dateien: `http://ichi-img.localhost/staging/<stagingRef>`
  - Die UI bildet URLs nur über einen Helfer in `frontend/src/shared/ipc/` (z. B. auf Basis von `convertFileSrc(…, "ichi-img")`). `convertFileSrc` kodiert `/` als `%2F`; der Handler dekodiert den Pfad und akzeptiert nur die drei Formen oben (sonst 404). IDs und Tokens werden gegen die DB bzw. den Speicher geprüft, nie als Dateipfad interpretiert.
- Die CSP steht in ADR-0011.

**Netz:** Für lokale Dateien und eigene Auswahlen nicht nötig. Automatische Plattformbilder können wie optionale Providerbilder Netzverkehr auslösen. Epic-Cover kommen bei Bedarf aus dem öffentlichen Store-Katalog. ICHI fragt nach dem Namespace der vorhandenen Bibliothek und bevorzugt den exakten Katalogeintrag. Der Abruf verwendet keine Kontodaten oder Launcher-Zugangsdaten. ICHI prüft HTTPS-CDN-Ziele sowie Bildformat und -größe und speichert das Original und eine 300-px-Variante im App-Cache.

**Launcher-Fallback:** Nach gespeicherten Auswahlen löst `ichi-img` für Epic ein passendes Hochformat-Cover und für Steam vorhandene lokale Hero- und Logo-Dateien auf. Die Referenzen enthalten nur die interne Spiel-ID. Es werden keine Plattform-URLs, Kontodaten oder Dateipfade in die WebView übergeben.

## Konsequenzen
- Für Epic greift nach dem öffentlichen Store-Artwork das generierte Fallback-Cover. Lokale Spiele verwenden vorhandenes Artwork oder das generierte Fallback-Cover.
- ~~Ohne R2 für `librarycache` darf die Auslieferung diese Quelle nicht nutzen (ADR-0013).~~ Gegenstandslos seit 2026-12-10 (keine Auslieferung). Manuelle Auswahl und Fallback funktionieren unabhängig davon.
- Nicht installierte Spiele (P1) haben kein `librarycache`-Bild; sie bekommen Plattform-Artwork (P3), sonst das Fallback-Cover.

## Offene Punkte
- ~~R2 für `librarycache`, inklusive der Frage nach Kopie und Thumb (ADR-0013).~~ Gegenstandslos seit 2026-12-10.
- ~~P3: Plattform- und Steam-CDN-Bilder als automatische Quelle.~~ → freigegeben 2026-12-10.
