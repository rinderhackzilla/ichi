# ADR-0015: Hybride Plattformintegration – Konten, Authentifizierung und Synchronisierung

- Status: **Accepted** (2026-12-10), nach den PO-Entscheidungen P1–P6 und der Launcher-Vorgabe vom 2026-12-10. **Bedingung:** Connectors mit `WebSession` (ab Stufe 2) erst nach bestandenem Login-Fenster-Spike (siehe „Offene Nachweise“). Stufe 0 und Steam (Stufe 1) hängen nicht daran. Noch keine Implementierung und keine Migration.
- Bezug: E1, E2 (neu, P1), E3, E5, E7 (neu 2026-12-10); ADR-0001, ADR-0003, ADR-0004, ADR-0005, ADR-0006, ADR-0010, ADR-0011, ADR-0012, ADR-0013, ADR-0014

## Kontext
**PO-Vorgabe vom 2026-12-10:** ICHI ist ein privates Proof-of-Concept und wird dauerhaft nicht veröffentlicht. Ziel ist ein möglichst vollständiger Gaming-Hub für die eigenen Bibliotheken des Nutzers. Das bisher rein lokale Modell wird durch ein hybrides Modell ersetzt:
1. lokale Erkennung und Integration ohne Kontoanmeldung,
2. optionale Online-Kontoanbindung pro Plattform,
3. Synchronisierung von Bibliothek, Spielzeit, Erfolgen und weiteren verfügbaren Metadaten,
4. lokale Speicherung der synchronisierten Daten,
5. Plattformintegrationen funktionieren unabhängig voneinander und sind einzeln deaktivierbar.

Zulässig sind offizielle APIs und undokumentierte Endpunkte sowie OAuth, Browser-Login, Cookies, Tokens und plattformspezifische Verfahren. Grenzen: keine fremden Zugangsdaten oder Secrets als ICHI-Zugangsdaten, keine Übertragung persönlicher Zugangsdaten an fremde Dienste, Lizenzbedingungen übernommenen Community-Codes beachten.

Bisheriger Stand: Plattformadapter sind offline und nur lesend (ADR-0006). Netz gibt es nur über den Artwork-Provider SteamGridDB (ADR-0014). Das einzige Geheimnis ist dessen Key (ADR-0011).

## Optionen
1. **Je Plattform eine Integration aus zwei unabhängigen Teilen:** lokaler Adapter (ADR-0006, unverändert offline) und optionaler Konto-Connector (neu, online). Dazu ein gemeinsamer Geheimnisspeicher und ein eigener Sync-Abgleich.
2. Konto-Funktionen in den bestehenden `PlatformAdapter` aufnehmen. Vermischt Offline-Scan und Netz, ein Netzfehler würde den lokalen Scan treffen. Widerspricht Punkt 5 der Vorgabe. **Abgelehnt.**
3. Fremden Aggregator als Basis nutzen (z. B. die lokale Datenbank von GOG Galaxy 2.0, die Bibliotheken mehrerer Plattformen spiegelt [A]). Macht ICHI von einem Drittprogramm und dessen Kontoverbindungen abhängig. **Abgelehnt als Basis**; als zusätzliche lokale Quelle je Plattform möglich (ADR-0013 #22).
4. Connectors als externe Prozesse bzw. Plugins (z. B. Playnite-Erweiterungen). Fremde Laufzeit (.NET), überdimensioniert für ein PoC. **Abgelehnt.**

## Entscheidung
Option 1.

**Reihenfolge (PO O-SM4, 2026-12-10):** Quellenverwaltung, manuelle Spiele und SteamGridDB (ADR-0016, ADR-0014) kommen vor der Steam-Kontoanbindung. Der Teil Credential Manager des `SecretStore` entsteht dabei schon für den SteamGridDB-Key und wird hier wiederverwendet; DPAPI-Blobs, Connector-Rahmen und Login-Fenster bleiben bei Stufe 0 dieses ADR. Kontoanbindung erst mit der CD-Spezifikation O-SM1.

**Launcher-Vorgabe (PO 2026-12-10):** Alle Plattformspiele starten über ihren ursprünglichen Launcher. Keine direkten Exe-Aufrufe, auch nicht bei DRM-freien GOG-Spielen. Connectors starten nie Spiele; der Start bleibt bei ADR-0007 und den lokalen Adaptern. Vom Nutzer hinzugefügte lokale Spiele haben keinen Plattform-Launcher und starten weiter über ihre Exe (ADR-0007, unverändert).

### Bausteine
| Baustein | Ort (ADR-0002) | Aufgabe |
|---|---|---|
| `PlatformAdapter` | `ichi-core::adapters::<plattform>` | wie ADR-0006: lokal, offline, nur lesend, ohne Konto |
| `AccountConnector` | `ichi-core::connectors::<plattform>` (neu) | Konto verbinden, prüfen, synchronisieren, trennen; einziger Ort mit Plattform-Netzzugriff |
| `SecretStore` | `ichi-core::secrets` (neu) | Ablage, Lesen und Löschen von Zugangsdaten je Plattform |
| `library::reconcile_account` | `ichi-core::library` | einzige Stelle, die Sync-Ergebnisse in die DB schreibt (analog `reconcile`) |
| Login-Fenster | `src-tauri` | isoliertes WebView-Fenster für Browser-Login (siehe „Browser-Login“) |

```rust
pub trait AccountConnector: Send + Sync {
    fn platform(&self) -> Platform;
    fn auth_kind(&self) -> AuthKind;
    fn verify(&self, s: &SecretHandle) -> Result<AccountInfo, ConnectorError>;      // Zugang gültig?
    fn sync(&self, s: &SecretHandle, scope: SyncScope) -> Result<AccountSnapshot, ConnectorError>;
    fn revoke(&self, s: &SecretHandle) -> Result<(), ConnectorError>;              // best effort, nur Plattform-Host
}
// AccountSnapshot { entitlements, playtime, achievements, metadata, complete: bool }
```
Blocking-HTTP im eigenen `std::thread` mit Timeout, wie der Scan in ADR-0006. `reqwest` (rustls) ist bereits mit ADR-0014 freigegeben. Neue Abhängigkeiten werden je Connector im Umsetzungsauftrag benannt.

### Aktivierung und Unabhängigkeit (Vorgabe 5)
- ~~Je Plattform zwei Schalter in `setting`: `integration.<p>.local` und `integration.<p>.account`.~~ Ersetzt 2026-12-10 durch `platform_source.local_enabled` und `account_link.account_enabled` (ADR-0016). Beide wirken zur Laufzeit; kein Neustart, kein Build-Feature. Eine Plattform ist nur aktiv, nachdem der Nutzer sie hinzugefügt hat; nicht hinzugefügte Plattformen erzeugen keinen Status und keine Meldung.
- **Lokal aus:** kein Scan, kein Pfad-Index im Tracker, kein Launch über diese Plattform. **Konto aus:** keine Requests; Geheimnisse bleiben, bis der Nutzer trennt.
- Gespeicherte Daten einer deaktivierten Integration bleiben erhalten (nie hart löschen, ADR-0004). Sie werden nicht angezeigt (Standard, README; Darstellung CD).
- Fehler, Timeout oder Panic eines Connectors setzen nur dessen Status. Adapter und andere Connectors laufen weiter.
- Status je Connector analog `adapter_status`: `disconnected` | `connecting` | `connected` | `syncing` | `auth_expired` | `error{code}` plus `lastSyncAt`.
- **Abgleich mit der CD-Spezifikation `account-connection.md` (O-SM1, Entwurf 2026-12-10):**
  - **RQ-AC1 Kontoname:** `account_link.account_label` (nur lokale Anzeige, nie geloggt, ADR-0012). Steam: `personaname` aus `ISteamUser/GetPlayerSummaries` (ADR-0013 #17), andere Plattformen je Spike. Fehlt er, zeigt die UI die Plattform ohne Namen.
  - **RQ-AC2 Widerrufsseiten:** feste Links in der Allowlist von `open_external_link` (ADR-0011). Steam: Seite zum Verwalten bzw. Widerrufen des eigenen Web-API-Keys auf `steamcommunity.com` (`/dev/apikey`). OpenID braucht keinen Widerruf, weil ICHI nur die SteamID speichert. **RQ-AC5:** Link zu den Privatsphäre-Einstellungen des Steam-Profils für `ACCOUNT_PROFILE_PRIVATE`: `https://steamcommunity.com/my/edit/settings` (leitet auf das eigene Profil um, Anmeldung im Browser nötig) [A, im Spike Stufe 1 prüfen]. Die Seiten der übrigen Plattformen legt der jeweilige Connector-Spike fest [A].
  - **RQ-AC3 OpenID-Fortschritt:** Status `connecting` (nur im Speicher), gepusht per `account_status_changed`; Ergebnis `connected`, bei Abbruch oder Timeout (5 min [A]) zurück auf den vorherigen Status mit `errorCode` `AUTH_CANCELLED` bzw. `AUTH_TIMEOUT`. Abbrechen per `account_connect_cancel(platform)`; der Loopback-Listener wird dabei geschlossen.
  - **RQ-AC4 privates Steam-Profil:** Code `ACCOUNT_PROFILE_PRIVATE`. Erkennung [A, Spike Stufe 1]: `GetOwnedGames` antwortet ohne `game_count` bzw. mit leerem `response`, während der Key gültig ist. Ein Konto mit 0 Spielen liefert `game_count = 0` und ist kein Fehler. Kein Datenverlust: Der Sync gilt als unvollständig (`complete = false`), nichts wird `gone`.
  - **„Nur mit Konto“ (A4):** `source_add(platform, mode: 'local' | 'accountOnly', pickRef?)` (einheitliche Signatur, ADR-0016) legt `platform_source` mit `local_enabled = false` an und startet den Konto-Ablauf (ADR-0016).
  - **O-AC1 (PO 2026-12-10):** „Synchronisierte Daten entfernen“ ist beim Trennen standardmäßig deaktiviert.
  - **O-AC2 (PO 2026-12-10):** Der CD-Text für ein privates Steam-Profil wird übernommen; der Link (RQ-AC5) bleibt bis zur Prüfung im Steam-Spike als [A] markiert.

### Authentifizierungsarten
| `AuthKind` | Verfahren | Was ICHI speichert |
|---|---|---|
| `ApiKey` | Der Nutzer erzeugt einen eigenen Key bei der Plattform und gibt ihn ein (z. B. Steam Web API) | Key |
| `OpenId` | Identität per offizieller OpenID im Systembrowser, Rückkehr über Loopback-Redirect (RFC 8252) | nur die Konto-ID |
| `OAuthOwnClient` | OAuth 2.0 mit PKCE über einen **eigenen**, vom Nutzer registrierten Client (z. B. Blizzard Developer Portal) | Access- und Refresh-Token; Client-Secret des Nutzers |
| `WebSession` | Login auf der offiziellen Login-Seite im isolierten Login-Fenster; danach Session-Cookies dieser Plattform | Cookies der Plattform-Domains |
| `None` | nur lokal | – |

**Ausgeschlossen** (E7 neu):
- Client-IDs, Client-Secrets, App-IDs, Signaturschlüssel oder Keys fremder Anwendungen als ICHI-Zugangsdaten. Beispiele: Launcher-Clients von Epic, GOG Galaxy, EA oder Ubisoft, die Community-Projekte übernehmen.
- **Zulässig (P2, 2026-12-10):** öffentliche Kennungen, die die offizielle Website der Plattform in der Browser-Session des Nutzers selbst sendet (z. B. `Ubi-AppId`, Client-ID der EA-Website), zusammen mit der eigenen Session des Nutzers. Nie ein Client-Secret, nie die Kennung eines Launcher-Clients, nie fremde Zugangsdaten. Jede genutzte Kennung steht mit Herkunft im Quellenkatalog (ADR-0013).
- Passworteingabe in ICHI-eigener UI. Die Anmeldung geschieht nur auf der Seite der Plattform.
- Skript-Injektion in Login-Seiten, Auslesen von Formularfeldern.
- Lesen von Token- oder Cookie-Speichern anderer Programme (Launcher, Browser, Legendary, Heroic, Playnite).
- Umgehung von 2FA, Captcha oder Rate-Limits.
- Schreibende Endpunkte (Käufe, Profil, Freunde, Bewertungen). Connectors lesen nur.

### Browser-Login (`WebSession`)
- Eigenes Fenster `auth-<plattform>` mit eigenem WebView2-Datenordner `app_data_dir\auth\<plattform>\` (Tauri `data_directory` [A, Spike]).
- **Keine Capability** für dieses Fenster: keine Commands, kein IPC. Capabilities in Tauri 2 hängen am Fensterlabel. Die CSP des Hauptfensters bleibt unverändert (ADR-0011).
- Navigation nur über HTTPS und nur zu den Hosts einer festen Allowlist je Plattform: Login-Hosts der Plattform plus die im Connector-Spike benannten SSO- und Captcha-Hosts (abschließende Liste im Quellenkatalog, ADR-0013). Andere Ziele werden blockiert, nicht im Systembrowser geöffnet.
- Blockiert: neue Fenster bzw. `window.open`, Downloads, Dateidialoge, Berechtigungsanfragen (Kamera, Mikrofon, Standort, Benachrichtigungen). Nachweis im Login-Fenster-Spike.
- Der Core erkennt den Abschluss an der Ziel-URL und liest nur die Cookies der Plattform-Domains aus diesem Profil. Weg: Tauri-Cookie-API bzw. WebView2-`CookieManager` [A, Spike]. Danach schließt sich das Fenster.
- Das Profil bleibt bestehen, damit ein abgelaufener Login ohne erneute Eingabe erneuert werden kann. „Trennen“ löscht es.

### Geheimnisse (`SecretStore`)
- Kleine Geheimnisse (Key, Token) liegen im Windows Credential Manager, Ziel `ichi/<plattform>/<art>`, über `keyring` (ADR-0014).
- Größere Blobs (Cookie-Sätze; der Credential Manager fasst höchstens 2.560 Byte je Eintrag [A]) liegen DPAPI-verschlüsselt (`CryptProtectData`, Nutzerbereich) in `app_data_dir\secrets\<plattform>.bin`.
- Nie in DB, Logs, IPC-Antworten, Events, Fehlertexten oder Backups (ADR-0011, ADR-0012). `VACUUM INTO` sichert nur die DB.
- Geheimnisse gehen nur an die Hosts der Plattform, die sie ausgestellt hat (feste Allowlist je Connector, keine Weiterleitung außerhalb). Keine Übertragung an Dritte, auch nicht an SteamGridDB.
- Im Speicher nur so kurz wie nötig; `zeroize` für Klartextpuffer [Vorschlag].

### Widerruf und Trennen
- **„Konto trennen“ je Plattform:**
  1. Abmelde- bzw. Revoke-Endpunkt der Plattform aufrufen, falls vorhanden (best effort).
  2. Einträge im Credential Manager, DPAPI-Datei und Login-Profil löschen.
  3. `account_link` bleibt bestehen: `disconnected_at` setzen, `auth_kind` und `account_label` leeren, `account_enabled = false`. Status `disconnected`.
- Synchronisierte Daten bleiben standardmäßig erhalten (O-AC1). **„Synchronisierte Daten entfernen“** (Option im Trennen-Dialog, ausdrücklich zu bestätigen, Standard aus; PO M2) löscht ausschließlich `account_entitlement`, `platform_playtime` mit `source = account`, `achievement` und `listing_metadata` mit Konto-Quelle dieser Plattform. Alles andere bleibt (ADR-0004, „Einzige Ausnahme“). Danach ist für betroffene Listings wieder die ICHI-Spielzeit wirksam (Spielzeit-Grundsatz).
- Wo nur die Plattform widerrufen kann (z. B. eigenen Steam-Web-API-Key zurückziehen, alle Sitzungen abmelden), zeigt ICHI einen festen Link (ADR-0011 `open_external_link`).
- **„Alle Konten trennen“** als Notfallaktion.
- `auth_expired` (401/403, Cookie abgelaufen) führt nie zu Datenverlust, nur zum Hinweis „erneut anmelden“.

### Synchronisierung
- **Auslöser:** ausschließlich eine Nutzeraktion je Plattform bzw. „alle“. Die Anmeldung und das Aktivieren des Kontos lösen keinen Bibliotheks-Sync aus. Eine neue Verbindung beginnt mit ausgeschalteter Synchronisierung. Läuft nur, solange ICHI läuft (ADR-0001). Kein paralleler Sync derselben Plattform.
- **Drosselung:** Mindestabstand je Host, `Retry-After` bei 429 beachten, exponentielles Backoff, Timeout je Request 20 s und je Sync 5 min [A].
- **Abgleich:** Ein fehlgeschlagener Sync ändert nichts. Nur ein Snapshot mit `complete = true` darf Einträge als nicht mehr im Konto markieren (analog „Abwesenheit belegt“, ADR-0004).
- **Identität (E1 bleibt):** Konto-Einträge und lokale Installationen werden über `(platform, external_id)` verbunden. Liefert die Plattform online eine andere ID als lokal (Epic, Ubisoft, EA [A]), bildet der Connector die lokale `external_id` nur aus expliziten Feldern ab. Gelingt das nicht, entsteht ein eigenes Listing. **Kein** Abgleich über Titel (Grundsatz wie O-TC4).
- **Spielzeit:** Es gilt der Spielzeit-Grundsatz des PO (ADR-0004, „Konto-Daten“): Plattformwert, wenn verwertbar; sonst ICHI-Spielzeit aus Sessions; nie addiert, nie beide als Spielzeit ausgewiesen. Quellen der Plattformwerte: Konto-Sync oder lokale Datei (Steam `localconfig.vdf`, P4; GOG Galaxy-DB). Liegen beide vor, gilt der Konto-Wert.
- **Erfolge:** Definitionen und Freischaltstatus je Listing; Icons über den Core-Cache (ADR-0010), nie als Remote-URL in der WebView.
- **Plattform-Artwork (P3, 2026-12-10):** Bild-URLs aus Syncs und Steam-CDN-Bilder sind automatische Artwork-Quellen (ADR-0010, Rang 3). Download nur im Core von den Bild-Hosts der Connector-Allowlist.
- **Steam-CDN und Steam-Shop-Metadaten (PO M4, 2026-12-10):** werden **ausschließlich** vom Steam-Connector bei verbundenem und aktivem Steam-Konto abgerufen (Teil des Syncs, gleiche Drosselung). Nie vom Steam-Adapter, nie ohne Konto. SteamGridDB (ADR-0014) und lokale Quellen (`librarycache`, eigene Dateien) sind davon unabhängig.

### Datenmodell (konzeptionell, keine Migration)
Additiv zu ADR-0004. Die Migration entsteht erst mit dem Umsetzungsauftrag.
| Tabelle | Inhalt |
|---|---|
| `account_link` | `platform` (PK), `account_enabled`, `auth_kind?` (leer nach dem Trennen), `account_label?` (nur lokale Anzeige), `connected_at?`, `disconnected_at?`, `last_sync_at?`, `last_error_code?` (nur ein `ErrorCode`, nie Text, ADR-0012). Die Zeile bleibt beim Trennen bestehen. |
| `account_entitlement` | `listing_id`, `first_synced_at`, `last_synced_at`, `state` (`owned` / `gone`) |
| `platform_playtime` | `listing_id`, `source` (`local_file` / `account`), `minutes`, `last_played_at?`, `synced_at`. PK `(listing_id, source)` |
| `achievement` | `listing_id`, `key`, `name`, `description?`, `icon_ref?`, `hidden`, `unlocked_at?`, `rarity?`, `synced_at` |
| `listing_metadata` | `listing_id`, `source`, `schema_version`, `data` (JSON), `synced_at`. Beliebige weitere Metadaten ohne Schemaänderung |

- Listing ohne Installation = nicht installiert (`notInstalled`, ADR-0007). Solche Einträge erscheinen in der Bibliothek (P1, 2026-12-10; E2 neu). Starten lassen sie sich nicht (`NOT_INSTALLED`, ADR-0007).
- `gone` (Lizenz entfernt, Rückerstattung) löscht nie. Anzeige wie `removed`, wenn auch keine Installation besteht.

### IPC (Skizze, endgültig in ADR-0003 mit dem Umsetzungsauftrag)
- Commands: ~~`integration_list()`, `integration_set_enabled(platform, part, on)`~~ (ersetzt durch `source_list`/`source_set_enabled`, ADR-0016), `account_connect(platform)`, `account_set_api_key(platform, key)` (Key nur Richtung Core), `account_disconnect(platform, removeSyncedData)` (Standard `false`, M2), `account_sync(platform?)`, `account_connect_cancel(platform)` (RQ-AC3), `game_achievements(gameId)`.
- Events: `account_status_changed{platform, state, errorCode, lastSyncAt}`, danach `library_changed`.
- Fehlercodes (neu): `NOT_INSTALLED` (ADR-0007), `AUTH_REQUIRED`, `AUTH_EXPIRED`, `ACCOUNT_RATE_LIMITED{retryAfterSec}`, `ACCOUNT_UNREACHABLE`, `ACCOUNT_FORMAT_CHANGED`, `INTEGRATION_DISABLED`, `ACCOUNT_PROFILE_PRIVATE`, `AUTH_CANCELLED`, `AUTH_TIMEOUT` (RQ-AC3/AC4).

### Undokumentierte Endpunkte
- Erlaubt (Vorgabe). Jeder Endpunkt steht mit Host, Pfad, Methode, Zweck und genutzten Feldern im Quellenkatalog (ADR-0013 Teil B). Nur genutzte Felder werden übernommen.
- Antworten werden tolerant geparst. Eine Formatänderung wird zu `ACCOUNT_FORMAT_CHANGED` und verändert keine Daten.
- Tests laufen gegen aufgezeichnete, **anonymisierte** Antworten (keine Konto-IDs, Namen, Cookies). Im Test gibt es keine Live-Requests.
- Bewusstes Restrisiko (vom PO mit der Vorgabe akzeptiert): Nutzungsbedingungen einzelner Plattformen untersagen automatisierten Zugriff; theoretisch droht eine Kontosperre. Gegenmittel: nur lesen, niedrige Frequenz, keine parallelen Massenabrufe.

### Community-Code und Lizenzen
- Formate, Endpunkte und Abläufe aus Community-Projekten dürfen als **Wissen** genutzt werden (Quelle im Code-Kommentar).
- **Code übernehmen** nur aus permissiven Lizenzen (MIT, Apache-2.0, BSD, Zlib), mit Lizenztext und Herkunft in `THIRD_PARTY_NOTICES.md`.
- GPL-, LGPL- und AGPL-Code (z. B. Legendary, Heroic) wird nicht kopiert, nur als Referenz gelesen (P5, 2026-12-10).
- Nie übernommen werden fremde Zugangsdaten aus diesem Code, auch nicht in Tests.
- Neue Crates: Lizenzprüfung mit `cargo deny` [Vorschlag, mit R-05].

## Konsequenzen
- ADR-0006 bleibt für lokale Adapter gültig. „Online-Funktionen gehören in Provider“ wird zu „…in Provider (Artwork) bzw. Connectors (Konto)“.
- Das R1/R2-Gate entfällt, weil nichts ausgeliefert wird (ADR-0013). Die Abschaltung erfolgt zur Laufzeit statt per Build-Feature.
- ADR-0011 erweitert die Geheimnisse, das Netz und die Fenster (Login-Fenster ohne Capabilities).
- ADR-0012 erweitert die Liste „nie geloggt“.
- Mehr Pflege: Undokumentierte Endpunkte brechen. Die Isolation je Connector begrenzt den Schaden auf eine Plattform.
- Spielzeit und „zuletzt gespielt“ gibt es auch für Spiele, die nie über ICHI liefen.

## Offene Nachweise (je Connector als Spike vor der Umsetzung)
- **Login-Fenster-Spike** (Bedingung für `WebSession`, Stufe 0): Tauri 2.13 `data_directory` je Fenster, Cookie-Zugriff im Core, Fenster ohne Capability unter WebView2. Scheitert er, braucht es eine Architekturentscheidung vor Stufe 2.
- Steam-OpenID mit Loopback-Rückkehr (Stufe 1); Rückfall: SteamID von Hand eingeben.
- Je Plattform: Endpunkte, Felder, ID-Abbildung lokal ↔ online, Verhalten bei Ablauf, Rate-Limits (ADR-0013 Teil B, Spalte [A]).
- Credential-Manager-Grenze und `keyring`-Backend (ADR-0014 Bedingung 2).

## Entscheidungen des PO (2026-12-10)
- P1–P6 freigegeben (README, „Grundlage“), dazu die Launcher-Vorgabe.
- **Offen, kein Blocker:** Ob ICHI für nicht installierte Spiele eine Aktion „Über den Launcher installieren“ anbietet (Produkt- bzw. CD-Frage). Bis dahin gibt es keine solche Aktion.
