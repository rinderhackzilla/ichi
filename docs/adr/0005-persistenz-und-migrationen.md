# ADR-0005: Persistenz und Migrationen

- Status: **Accepted** (2026-12-08)
- Bezug: ADR-0001, ADR-0004, D3; Local First
- Präzisiert 2026-12-08 (Spike S4 und Entscheidung C, ohne Änderung der Entscheidung): `platform_last_played_at` und `classification` in Migration 0001.
- Präzisiert 2026-12-08 (PV-Entscheidung O-TC3, ADR-0004): `classification_override` in Migration 0001.
- Ergänzt 2026-12-10 (ADR-0015, Accepted): Tabellen für Konto-Daten (konzeptionell, Migration erst mit dem Umsetzungsauftrag), Speicherorte für Geheimnisse und Login-Profile.

## Kontext
- Alle Daten liegen lokal: Bibliothek, Sessions, Settings, Artwork-Metadaten.
- Es gibt einen Nutzer und einen Prozess (Single Instance, ADR-0001).
- Upgrades dürfen keine Daten verlieren. Bei einem Absturz darf die DB nicht beschädigt werden.

## Optionen
1. **`rusqlite` (Feature `bundled`)** plus eingebettete SQL-Migrationen. Synchron, eine Verbindung, Zugriff über `spawn_blocking`.
2. `sqlx`: async, Compile-Time-Checks. Bringt eine Build-Zeit-DB und Async ohne Nutzen bei lokaler SQLite.
3. `diesel`: ORM-Overhead bei einem kleinen Schema.
4. `tauri-plugin-sql`: SQL aus dem Frontend. Verletzt ADR-0001, **abgelehnt**.

Backup vor der Migration (Befund B3):
- a) Dateikopie: **ungeeignet** bei WAL, weil Inhalte aus der `-wal`-Datei fehlen würden.
- b) SQLite-Online-Backup-API (`rusqlite`-Feature `backup`).
- c) **`VACUUM INTO '<pfad>'`**

## Entscheidung
Option 1. Backup über c).

**Zugriff**
- Eine Verbindung hinter einem `Mutex`, im laufenden Betrieb nie vom UI-Thread aufgerufen. **Ausnahme:** das einmalige `Store::open` (Öffnen, Backup, Migration) beim Start in `setup` auf dem Hauptthread, **bevor** das Fenster erzeugt wird; es gibt dann noch keine UI, die blockieren könnte, und kein Command kann vorher laufen (Ist-Stand `src-tauri/src/main.rs`). Folge: Ein langes Backup verzögert das Erscheinen des Fensters; im MVP unkritisch (Größe der DB). Umsetzung T1: Startscan und Speichern laufen in eigenen `std::thread`s statt `spawn_blocking` (vom Code Reviewer akzeptiert); die Store-Sperre wird nicht gehalten, während der Adapter läuft.
- Pragmas: `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout=5000`, `synchronous=NORMAL`.
- Repositories pro Aggregat in `ichi-core::store`.

**Migrationen**
- Nummerierte `.sql`-Dateien, per `include_str!` eingebettet. Die Version steht in `PRAGMA user_version`. Nur vorwärts, jede Migration in einer Transaktion.
- Die Wahl zwischen eigenem Runner und `rusqlite_migration` trifft der Core Developer.
- **Backup** vor jeder Migration einer nicht leeren DB, per `VACUUM INTO '<app_data_dir>/backup/ichi-v<alt>-<zeitstempel>.db'`:
  - Das erzeugt eine konsistente, kompakte Kopie inklusive aller WAL-Inhalte, in einer einzigen SQL-Anweisung [F: verfügbar ab SQLite 3.27; die gebündelte Version ist neuer].
  - Schlägt das Backup fehl, wird **nicht** migriert, und die App startet im Nur-Lese-Modus mit Hinweis.
  - Es werden höchstens 3 Backups behalten.
- Alternative b) nur, falls `VACUUM INTO` bei großen DBs messbar zu langsam ist. Das ist im MVP nicht zu erwarten.
- **Downgrade-Schutz:** Ist `user_version` größer als die vom Binary unterstützte Version, öffnet die App die DB nur lesend und zeigt einen Hinweis.
- **Beschädigte Datenbank** (PV 2026-12-08, Befund B-03): Eine Datenbank, die sich nicht öffnen oder migrieren lässt, wird **nie automatisch gelöscht, neu angelegt oder überschrieben**, auch nicht aus einem Backup. Wiederherstellung nur auf ausdrückliche Nutzeraktion. Umsetzung (2026-12-14, B-03 behoben): Lässt sich der Datenordner nicht anlegen oder die DB nicht öffnen bzw. migrieren, zeigt ICHI vor dem Fenster einen nativen Fehlerdialog (DE/EN) und beendet sich. Der Dialog sagt, dass nichts verändert wurde, und nennt Datenordner, `backup`-Ordner und Log-Ordner; das Log erhält nur die Fehlermeldung, ohne Pfade (ADR-0012). Eine geführte Wiederherstellung in der UI gibt es nicht; der Hinweistext ist ein Vorschlag ohne CD-Abnahme.
- Den Nur-Lese-Zustand liefert `app_status()` mit `dbReadOnlyReason` `BACKUP_FAILED` bzw. `DB_NEWER_VERSION` (ADR-0003, Command-Liste T1).

**Migration 0001 (T1):** `game`, `edition`, `platform_listing`, `installation`, `adapter_status`. `platform_listing.platform_last_played_at` ist enthalten (nachgewiesen in S4, eingetragen in ADR-0004 am 2026-12-08), ebenso `platform_listing.classification` (`game`/`technical`, Standard `game`; Entscheidung C, ADR-0004) und `platform_listing.classification_override` (nullable, `game`/`technical`, `NULL` = automatisch; PV-Entscheidung O-TC3, ADR-0004). Die Spalte liegt bewusst schon in 0001, obwohl Command und UI zur Korrektur nicht Teil von T1 sind: `reconcile` schreibt sie nie, und die Invariante „Scan überschreibt nie die manuelle Klassifizierung“ wird in T1 getestet. Weitere Tabellen kommen additiv: `session`, `artwork`, `setting`, später `provider_game_link` (ADR-0014) sowie `account_link`, `account_entitlement`, `platform_playtime`, `achievement`, `listing_metadata` (ADR-0015). **Geheimnisse liegen nie in der DB** und damit nie in Backups. Mit ADR-0016 kommen `platform_source` und `installation.working_dir` hinzu; die Migration legt für jede Plattform mit vorhandenen Listings eine `platform_source`-Zeile an (Q0, heute nur Steam). Dieselbe Migration (voraussichtlich `0003`) bringt `setting` (Onboarding-Kennzeichen RQ-ES6; beim Upgrade mit vorhandenen Daten als abgeschlossen gesetzt) und `manual_platform_overlap` (O-SM2). Die Konto-Tabellen nach ADR-0015 kommen mit deren Stufe 0, getrennt.

**Nummern und Reihenfolge (2026-12-10):** Migrationsnummern vergibt erst der Schritt, der auf master übernommen wird; parallele Schritte (README „Implementierungsreihenfolge“ 4a und 5) reservieren keine Nummer. Jede Migration ist vorwärts und additiv, außer der unten beschriebenen.

**Erweiterung des Plattform-CHECK (Review M1, 2026-12-10):** `0001_init.sql` begrenzt `platform_listing.platform` und `adapter_status.platform` per `CHECK (platform IN ('steam','epic','local'))`. SQLite kann einen CHECK nicht per `ALTER TABLE` ändern. Für `gog`, `ubisoft`, `battlenet`, `ea` werden beide Tabellen neu aufgebaut, in **einer** Migration, spätestens mit dem ersten Adapter bzw. Connector einer neuen Plattform:
- Backup nach den Regeln oben (`VACUUM INTO`); ohne Backup keine Migration.
- Ablauf nach dem SQLite-Verfahren für Schemaänderungen: `PRAGMA foreign_keys=OFF` **vor** der Transaktion, neue Tabelle anlegen, Daten kopieren, alte Tabelle löschen, umbenennen, Indizes neu anlegen, `PRAGMA foreign_key_check` muss leer sein, Commit, `PRAGMA foreign_keys=ON`. Die Werte der IDs bleiben unverändert, daher bleiben alle `ON DELETE RESTRICT`-Verweise (`edition`, `installation`, `session` und spätere Tabellen) gültig.
- Test gegen eine Fixture-DB jeder früheren Version mit Sessions und Overrides: gleiche Zeilenzahl, `foreign_key_check` leer, `gameId`s unverändert.
- Neue Tabellen (`platform_source`, `account_link`, …) bekommen den CHECK gleich mit allen sieben Werten (`steam`, `epic`, `gog`, `ubisoft`, `battlenet`, `ea`, `local`, bei `platform_source` ohne `local`), damit sie nicht erneut umgebaut werden müssen.
- **Q0-Befüllung:** zählt Listings in **jedem** Zustand (auch `removed`), schließt `platform = 'local'` aus.
- **Umgesetzt (2026-12-14, K13):** Migration `0008_platforms.sql` baut beide Tabellen nach diesem Verfahren neu auf; der Runner schaltet die Fremdschlüssel vor den Transaktionen ab, prüft auf neue Verletzungen (sonst Rollback) und danach wieder ein. Tests: Upgrade von jeder früheren Version (Zeilen und `gameId`s unverändert, `foreign_key_check` leer), Upgrade der letzten Vorversion mit Sessions, Override, Overlap, Konto-, Spielzeit-, Erfolgs- und Metadatenzeilen samt Backup, Index und wirksamen Verweisen, sowie alle sieben Plattformwerte erlaubt, unbekannte abgelehnt. Das Rust-Enum `Platform` und `PlatformDto` bekommen neue Werte erst mit dem jeweiligen Adapter.

**Bundle-Identifier (D3):** vorläufig `com.ichi.gaminghub`. Vor dem Release ist er auf Kollisionen zu prüfen. Er bestimmt die Pfade; eine Änderung nach dem ersten Release würde die Daten verwaist zurücklassen.

**Speicherorte** (Tauri-Pfad-API):

| Was | Ort |
|---|---|
| DB und `backup/` | `app_data_dir` = `%APPDATA%\com.ichi.gaminghub\` |
| Artwork-Overrides des Nutzers (D1) | `app_data_dir\artwork\` |
| abgeleiteter Artwork-Cache (darf gelöscht werden) | `app_cache_dir` = `%LOCALAPPDATA%\com.ichi.gaminghub\` |
| Logs | `app_log_dir` |
| Geheimnisse, die nicht in den Credential Manager passen (DPAPI-verschlüsselt, ADR-0015) | `app_data_dir\secrets\` |
| WebView2-Profile der Login-Fenster je Plattform (ADR-0015) | `app_data_dir\auth\<plattform>\` |

**Offline:** Der Basisbetrieb braucht kein Netz. Netz entsteht nur über einen optionalen, deaktivierbaren Provider (ADR-0014) oder Konto-Connector (ADR-0015). Synchronisierte Daten liegen lokal und bleiben offline nutzbar. Die Persistenz ist davon unabhängig.

## Konsequenzen
- Einfache, testbare Persistenz. Migrationstests laufen gegen Fixture-DBs jeder früheren Version, mit Prüfung, dass ein Backup existiert und lesbar ist.
- `VACUUM INTO` braucht kurzzeitig Speicherplatz in der Größe der DB.

## Offene Punkte
- D3: Kollisionsprüfung des Identifiers vor dem Release.
