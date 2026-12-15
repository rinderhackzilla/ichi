# ADR-0011: Sicherheitsmodell

- Status: **Accepted** (2026-12-08). Bedingung (S3 bestätigt CSP und IPC-Origins): **erfüllt 2026-12-08** mit korrigierter CSP, siehe unten.
- Bezug: E4, E7; ADR-0001, ADR-0013; Erweiterung durch Provider: ADR-0014 (Accepted mit Bedingungen)
- Präzisiert 2026-12-08 (ohne Änderung der Entscheidung): Host-Regel an ADR-0014 angeglichen; Opener-Regeln für Ordner und feste externe Links (CD O-13, RQ-F4, RQ-AW6).
- Präzisiert 2026-12-08 (Spike S3, `docs/spikes/S3-toolchain.md`): CSP für WebView2 korrigiert, Bild-URL-Form, Capability für Doppelklick-Maximieren (am selben Tag durch die native Titelleiste, ADR-0009, gegenstandslos).
- Geändert 2026-12-10 (E7 neu, ADR-0015 **Accepted**, P1–P6, Launcher-Vorgabe): Zugangsdaten je Plattform, Login-Fenster ohne Capabilities, Netz für Konto-Connectors. Abschnitt „Konto-Integration (ADR-0015)“ unten; er geht vor, wo er dem älteren Text widerspricht.

## Kontext
- Die WebView ist reine Präsentation (ADR-0001).
- ~~E7 schließt Logins und Tokens aus. Ausnahme (2026-12-08): eigener SteamGridDB-API-Key.~~ Seit 2026-12-10 (E7 neu): eigene Zugangsdaten des Nutzers je Plattform sind erlaubt; fremde Zugangsdaten als ICHI-Zugangsdaten und die Weitergabe an fremde Dienste sind ausgeschlossen (ADR-0013, ADR-0015).
- ICHI startet fremde Programme und liest fremde Dateien.

## Entscheidung
**Tauri-Capabilities**
- nur `core:default`, die App-Commands und die nötigen Fensterfunktionen (Fullscreen, Position, Fokus, Theme)
- **kein** `fs`, `shell`, `sql` oder `http` im Frontend
- `opener` nur im Core
- Keine Capability für eine eigene Titelleiste: Im MVP gilt die native Titelleiste (ADR-0009, PV-Entscheidung B vom 2026-12-08). `core:window:allow-internal-toggle-maximize` käme erst mit einer eigenen Titelleiste nach dem MVP.

**CSP** (korrigiert 2026-12-08 nach S3): `default-src 'self'; img-src 'self' ichi-img: http://ichi-img.localhost; connect-src ipc: http://ipc.localhost`
- *Durch Spike nachgewiesen (S3, Tauri 2.13.0, WebView2 158):*
  - Die App-Origin unter Windows ist `http://tauri.localhost` (`useHttpsScheme: false`, Standard).
  - WebView2 liefert eigene Schemata als `http://<schema>.localhost/…` aus. Mit der bisherigen CSP (nur `ichi-img:`) wird `http://ichi-img.localhost/…` **blockiert**; die Form `ichi-img://…` lädt in WebView2 gar nicht.
  - `connect-src http://ipc.localhost` ist nötig; ohne den Eintrag fällt IPC auf einen langsameren Weg zurück und erzeugt bei jedem Aufruf eine CSP-Verletzung.
  - Remote-Bild, Remote-`fetch` und `eval` werden mit der CSP blockiert.
- *Entscheidung Architect:*
  - Die CSP oben gilt. `ichi-img:` bleibt für andere WebViews enthalten und schadet nicht.
  - `useHttpsScheme` wird **nicht** umgestellt (änderte Origin, CSP-Einträge und WebView-Speicher).
  - Die Bild-URL-Form steht in ADR-0010 („Auslieferung“): `http://ichi-img.localhost/<artworkId>/<variant>`, gebildet nur über einen Helfer in `frontend/src/shared/ipc/`.
- Die WebView lädt **nie** Remote-Inhalte. Auch Vorschauen eines Providers laufen über den Core und das Schema `ichi-img` (ADR-0014).

**Netz:** Der Basisbetrieb baut keine Verbindungen auf. Netzwerkzugriff gibt es nur im Core und nur über einen optionalen, vom Nutzer aktivierten und deaktivierbaren Provider (ADR-0014): HTTPS; der API-Host ist fest. Bild-Downloads sind nur von den Bild-Hosts der Allowlist aus ADR-0014 erlaubt (seit 2026-12-10 zusätzlich von den Bild-Hosts der Connector-Allowlists, P3; Konto-Connectors siehe unten). Keine Weiterleitung auf Hosts außerhalb dieser Liste.

**Start fremder Programme**
- URI-Schemata nur `steam://` und `com.epicgames.launcher://` (~~Epic in Release-Builds bis R2 aus~~, gegenstandslos seit 2026-12-10, ADR-0013), und nur aus Adapterdaten gebildet; Zulassung je aktiver Quelle (ADR-0016).
- Lokale Exes nur aus einem Eintrag, den der Nutzer per Dateidialog gewählt hat. Parameter sind nur Argumente der Exe (kein Shell-Aufruf, keine Interpretation durch `cmd`); Prüfregeln in ADR-0016: nur `.exe` mit PE-Signatur (Q3). Pfade für Plattformquellen (`root_override`) nur per Ordnerdialog im Core, nie als Text aus der UI (ADR-0016).

**Opener im Core (Ordner und externe Links)**
- Die UI übergibt **nie** Pfade oder URLs, sondern nur Kennungen. Der Core löst sie auf.
- `open_install_folder(installationId)`: öffnet `installation.install_path` aus der DB im Explorer. Das geschieht nur, wenn der Pfad existiert und ein **Verzeichnis** ist. Sonst `EXE_NOT_FOUND` bzw. `NOT_FOUND`.
- `open_logs_folder()`: öffnet `app_log_dir`.
- **Nur Ordner, nie Dateien:** Es gibt keinen Opener-Aufruf auf Dateien und damit keine Ausführung über Dateizuordnungen.
- `open_external_link(linkId)`: öffnet eine **feste, im Code hinterlegte** URL aus einer Allowlist im Standardbrowser. MVP: Nutzungsbedingungen bzw. Datenschutz und Key-Seite von SteamGridDB. Es gibt keine frei übergebenen URLs.

**Rechte:** Start als normaler Nutzer (`asInvoker`), keine Erhöhung, kein Dienst.

**Geheimnisse:** Das einzige zulässige Geheimnis ist der vom Nutzer eingegebene SteamGridDB-API-Key (E7-Ausnahme). Er liegt im Windows Credential Manager bzw. in DPAPI, nie in der DB, in Logs, IPC-Antworten oder Events (ADR-0014). Provider-Requests entstehen im MVP nur auf Nutzeraktion.

**Dateizugriff auf Launcher-Daten:** nur lesend, nur die Pfade aus ADR-0013, nur die Mindestfelder.

**Dateien vom Nutzer** (Artwork-Override, ADR-0010): Typprüfung über die Signatur, Größenlimit, Dekodierung im Core. Die Kopie landet im eigenen Datenverzeichnis.

**Konto-Integration (ADR-0015, ab 2026-12-10)**
- **Geheimnisse:** Zusätzlich zum SteamGridDB-Key sind die eigenen Zugangsdaten des Nutzers je Plattform zulässig (Key, Token, Session-Cookies). Ablage über `SecretStore`: Credential Manager, für größere Blobs DPAPI-Datei in `app_data_dir\secrets\`. Nie in DB, Logs, IPC oder Events; die UI sieht nur den Status. Ein Key geht nur in Richtung Core (`account_set_api_key`) und kommt nie zurück.
- **Netz:** Jeder Connector hat eine feste Host-Allowlist der eigenen Plattform. Steam-CDN und Steam-Shop (`store.steampowered.com`) stehen nur in der Allowlist des Steam-Connectors und werden nur bei verbundenem Konto angefragt (PO M4). HTTPS, keine Weiterleitung außerhalb, Zugangsdaten nur an die ausstellende Plattform. Requests nur im Core.
- **Login-Fenster** `auth-<plattform>`: lädt Remote-Inhalte der Plattform (Ausnahme von „die WebView lädt nie Remote-Inhalte“, die nur für dieses Fenster gilt). Das Fenster bekommt **keine Capability** (kein IPC, keine Commands), einen eigenen WebView2-Datenordner, keine injizierten Skripte, nur HTTPS, Navigation nur zur Host-Allowlist der Plattform; neue Fenster, Downloads, Dateidialoge und Berechtigungsanfragen sind blockiert (ADR-0015). Das Hauptfenster und seine CSP bleiben unverändert.
- **Start fremder Programme:** Die Schema-Whitelist wächst je Adapter-Auftrag um die Schemata aus ADR-0013 Teil A (`goggalaxy://`, `uplay://`, `origin2://`) bzw. um den Aufruf der Launcher-Exe von Battle.net oder GOG Galaxy (feste Exe aus Adapterdaten, festes Argumentmuster). Nie die Exe eines Plattformspiels (Launcher-Vorgabe 2026-12-10).
- **`open_external_link`:** feste Links zu den Konto- und Widerrufsseiten der Plattformen (ADR-0015 „Widerruf“).
- **Trennen:** löscht Geheimnisse und Login-Profil vollständig (ADR-0015).

## Konsequenzen
- Kleine Angriffsfläche: Selbst bei XSS in der WebView gibt es keinen Datei-, Shell- oder Netzwerkzugriff.
- Updater und Signierung brauchen einen eigenen ADR vor der Beta.

## Offene Nachweise
- ~~S3: CSP und IPC-Origins~~ → erledigt 2026-12-08 (CSP korrigiert). Jede Änderung der Tauri-Version wiederholt die CSP-Prüfung aus S3 (ADR-0003, „Tauri-Version“).
