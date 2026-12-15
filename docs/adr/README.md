# ICHI – Architecture Decision Records

Format je ADR: Kontext, Optionen, Entscheidung, Konsequenzen, offene Punkte bzw. Nachweise. Status: `Proposed` → `Accepted` (ggf. mit Bedingungen) / `Rejected` / `Superseded by NNNN`.

## Grundlage

**Produktentscheidungen vom 2026-12-08**
- E1: kein Zusammenführen über Plattformen
- ~~E2: nur installierte Spiele~~ → **E2 neu (P1, 2026-12-10):** installierte und gekaufte, nicht installierte Spiele (`notInstalled`, nicht startbar)
- E3: Steam, Epic, lokal; seit 2026-12-10 erweitert um GOG, Ubisoft, Battle.net, EA (Reihenfolge unten)
- E4: Schließen beendet ICHI; kein Tray, kein Autostart
- E5: externe Starts werden erfasst, Daten bleiben lokal
- E6 (präzisiert): externe Artwork-Anbieter nur als optionaler Provider
- ~~E7: konservative rechtliche Leitplanken, mit Ausnahme für einen vom Nutzer eingegebenen SteamGridDB-API-Key~~ → **ersetzt 2026-12-10**, siehe unten
- E8: Zurück-Regeln und Haltegesten gelten produktweit

**PO-Vorgabe vom 2026-12-10: hybrides Modell, privates PoC** (ADR-0013 neu gefasst, ADR-0015 Accepted)
- ICHI ist ein privates PoC und wird dauerhaft nicht veröffentlicht. Ziel: ein möglichst vollständiger Gaming-Hub für die eigenen Bibliotheken.
- Fünf Punkte: (1) lokale Erkennung ohne Konto; (2) optionale Kontoanbindung je Plattform; (3) Sync von Bibliothek, Spielzeit, Erfolgen und Metadaten; (4) lokale Speicherung; (5) Integrationen unabhängig und einzeln deaktivierbar.
- **E7 neu:** keine DRM-Umgehung; eigene Zugangsdaten des Nutzers erlaubt (Key, OAuth, Browser-Login, Cookies, Tokens); offizielle APIs und undokumentierte Endpunkte zulässig; keine fremden Zugangsdaten bzw. Secrets als ICHI-Zugangsdaten; keine Weitergabe von Zugangsdaten an fremde Dienste; Lizenzen übernommenen Codes beachten; nur lesen.
- **Folgen:** R1/R2 und Release-Gate entfallen (ADR-0013). E3 wird um GOG, Ubisoft, Battle.net und EA erweitert (Reihenfolge unten, P6). E5 gilt weiter: Daten bleiben lokal, an Plattformen gehen nur die Anfragen des eigenen Kontos. E1 bleibt.

**Entscheidungen des PO vom 2026-12-10 (P1–P6 freigegeben)**
- **P1:** Nicht installierte Spiele erscheinen in der Bibliothek; E2 neu (ADR-0004, ADR-0007 `notInstalled`/`NOT_INSTALLED`).
- **P2:** Öffentliche Website-Kennungen der Plattform (z. B. `Ubi-AppId`, Client-ID der EA-Website) in der eigenen Browser-Session zulässig; keine fremden Client-Secrets oder Zugangsdaten (ADR-0013, ADR-0015).
- **P3:** Plattform-Artwork (Konto-Syncs, Steam-CDN) als automatische Quelle, Rang 3 (ADR-0010).
- **P4:** Steam `localconfig.vdf` ausschließlich für Spielzeit und zuletzt gespielt (ADR-0013 #4, ADR-0006).
- **P5:** GPL-Code ausschließlich als Referenz; Code nur aus permissiven Lizenzen übernehmen (ADR-0015).
- **P6:** Integrationsstufe 0, danach Steam (Reihenfolge unten).
- **Launcher-Vorgabe:** Alle Plattformspiele starten über ihren ursprünglichen Launcher; keine direkten Exe-Aufrufe, auch nicht bei DRM-freien GOG-Spielen (ADR-0007, ADR-0011, ADR-0013). Vom Nutzer hinzugefügte lokale Spiele haben keinen Launcher und starten weiter über ihre Exe.
- **Standardwerte** (ADR-0015, ohne Gegenentscheidung gültig): Sync beim Start höchstens einmal je 24 h plus manuell; Daten einer deaktivierten Integration bleiben gespeichert und ausgeblendet; „Konto trennen“ behält synchronisierte Daten; Plattform-Spielzeit vor ICHI-Spielzeit, nie addiert.

**Anforderungen des PO vom 2026-12-10: nutzerkontrollierte Plattform- und Spieleverwaltung** (ADR-0016, Accepted 2026-12-10 mit Q0–Q6)
- A1 freie Wahl der Plattformen, keine Pflicht, keine Meldungen für nicht konfigurierte; A2 erkannte Launcher nur vorschlagen, manuelles Hinzufügen und manueller Pfad immer möglich; A3 Adapter je Plattform; A4 lokal und Konto unabhängig, Konto ergänzt nicht installierte Spiele; A5 manuelle Spiele mit verwaltbarem Startziel, Parametern und Installationspfad; A6 SteamGridDB zentral für Identifikation und Artwork manueller Spiele, mehrdeutige Treffer manuell; A7 eine Bibliothek, keine Duplikate innerhalb einer Quelle, kein ungefragtes Zusammenführen; A8 Entfernen bzw. Deaktivieren löscht weder Dateien noch Daten.

**Entscheidungen des PO vom 2026-12-10 (Design-Abgleich ADR-0016)**
- **O-NI1:** Nicht installierte Spiele erscheinen im Fullscreen nur in der Bibliothek, nicht in der Home-Leiste „Alle Spiele“.
- **O-SM2:** „Beide behalten“ ist dauerhaft; kein erneuter Hinweis für dasselbe Paar (damit O-16-1 entschieden).
- **O-SM3:** Plattformen mit Textlabels, keine Herstellerlogos.
- **„Manuell“** statt „Lokal“ in der UI; intern bleibt `local`.
- **O-NI2:** nicht installierte Spiele erscheinen nicht in „Weiterspielen“.
- **O-SM4:** Quellenverwaltung, manuelle Spiele und SteamGridDB vor der Steam-Kontoanbindung.
- **O-AC1:** „Synchronisierte Daten entfernen“ beim Trennen standardmäßig aus. **O-AC2:** CD-Text für privates Steam-Profil übernommen; Link bis zum Steam-Spike unbestätigt [A] (ADR-0015).
- **M2 (Kontotrennung):** „Synchronisierte Daten entfernen“ (ausdrücklich bestätigt, Standard aus) löscht ausschließlich Account-Entitlements, Plattform-Spielzeiten, Erfolge und kontobezogene Listing-Metadaten. Spieleinträge, Bibliothekszuordnungen, ICHI-Spielzeiten, Sessions, Favoriten, manuelle Spiele, manuelles Artwork und Einstellungen bleiben (ADR-0004, ADR-0015).
- **Spielzeit-Grundsatz:** ICHI übernimmt die Spielzeit der Plattform, sofern sie eine verwertbare liefert, und weist dann keine eigene aus. Explizit gelieferte 0 Minuten gelten als verwertbar. Nur ohne Plattformunterstützung oder ohne verwertbare Daten gilt die ICHI-Spielzeit aus Sessions. ICHI zeichnet Sessions in beiden Fällen weiter auf. Beide Spielzeiten bleiben ihrer Quelle zugeordnet und werden nie addiert oder vermischt. Die Datenlöschung beim Trennen entfernt nur Plattform-Spielzeiten (ADR-0004).
- **M4:** Steam-CDN-Artwork und Steam-Shop-Metadaten nur bei verbundenem Steam-Konto. SteamGridDB und lokale Artwork-Quellen sind davon unabhängig (ADR-0013 #7/#19, ADR-0015).

**Weitere Entscheidungen**
- D1: Artwork-Overrides
- D2: kein „beim Spielstart minimieren“
- D3: Identifier `com.ichi.gaminghub`
- D4: Startmodus Desktop
- SteamGridDB im MVP: nur manuelle Auswahl am Desktop (ergänzt 2026-12-10 durch Q1/Q2: für manuelle Spiele automatisches Artwork nach bestätigter Zuordnung, ADR-0014 Stufe 1b)
- Artwork-Priorität je Typ: eigenes Bild > SteamGridDB manuell > automatisch > Fallback; eine aktive manuelle Auswahl pro Typ

**Entscheidungen des Projektverantwortlichen vom 2026-12-08 (nach S3/S4)**
- A: `tauri-specta` freigegeben, RC-Risiko akzeptiert. Auflagen: getestete Version exakt pinnen, vorher neuere RC-Versionen auf relevante Fehlerkorrekturen prüfen, reproduzierbare Generierung, CI erkennt Abweichungen Rust ↔ TS, `ts-rs =12.0.1` bleibt Rückfalloption, keine automatischen Updates (ADR-0003).
- B: native Windows-Titelleiste im MVP; keine eigene Titelleiste; Snap Layouts und native Fensterfunktionen haben Vorrang (ADR-0009).
- C: technische Komponenten wie `228980` standardmäßig ausblenden; nichts löschen oder ausschließen; Einstellung zum Einblenden (ADR-0004, ADR-0006).

**Entscheidungen des Projektverantwortlichen vom 2026-12-08 (technische Komponenten, M1)**
- O-TC1: technische Komponenten im Fullscreen grundsätzlich ausgeblendet, auch bei eingeschalteter Einstellung (ADR-0004).
- O-TC2: technische Komponenten nicht über ICHI startbar; keine Spielsitzungen und keine Spielzeit (ADR-0004, ADR-0007, ADR-0003 `LAUNCH_NOT_SUPPORTED`).
- O-TC3: Nutzer kann die Klassifizierung in beide Richtungen korrigieren; dauerhaft gespeichert, von Scan/Reconcile nie überschrieben (ADR-0004, ADR-0005 `classification_override`, ADR-0003 `game_set_classification`).
- O-TC4: automatische Klassifizierung nur nach expliziten, bekannten Merkmalen und IDs; keine Namensmuster (ADR-0004, ADR-0006).
- Offen (neu, CD-Vorschläge): O-TC5a Sperre der Umstufung während `launching`/`running`; O-TC5b automatisches Aufheben einer manuellen Wahl, die der automatischen gleicht (ADR-0004).
- M1: beim zweiten Start bestehende Instanz nach vorn holen; verweigert Windows die Aktivierung, Taskleisten-Blinken; kein erzwungenes Fokus-Stealing, keine simulierten Eingaben; M1 prüft der PV manuell; `titlebar-probe.ps1` bleibt ausgeschlossen (ADR-0001).

## Übersicht

| Nr. | Titel | Status | Kernentscheidung | Bedingungen bzw. offene Nachweise |
|---|---|---|---|---|
| [0001](0001-architekturstil-und-prozessmodell.md) | Architekturstil und Prozessmodell | Accepted 2026-12-08 | Tauri-2-Monolith, Logik nur in Rust, Single Instance; Basisbetrieb ohne Netz, Provider-Requests nur auf Nutzeraktion; kein Kill-Pfad | S3 Single Instance technisch erfüllt (2026-12-08); Fokusverhalten entschieden (PV, 2026-12-08); offen nur die manuelle Prüfung M1 |
| [0002](0002-repository-und-crate-struktur.md) | Repository- und Crate-Struktur | Accepted 2026-12-08 | Workspace `ichi-core` + `ichi-app`; Module inklusive `providers/` (nur von `artwork` genutzt); Frontend `shared/desktop/fullscreen` | – |
| [0003](0003-ipc-vertrag-und-typ-sharing.md) | IPC-Vertrag und Typ-Sharing | Accepted 2026-12-08 | Fehlercodes ohne Texte, `params` nullbar; Events mit IDs plus definierten Ausnahmen; Geheimnisse nie in IPC; Generator `tauri-specta` (RC, exakt gepinnt, Auflagen aus A); Tauri =2.13.0; keine 64-Bit-Integer in DTOs | S3 erfüllt; RC-Risiko akzeptiert (A); RC-Prüfung erfüllt (2026-12-08); Neubewertung bei rc.30 |
| [0004](0004-domaenenmodell-und-identitaet.md) | Domänenmodell und Identität | Accepted 2026-12-08, geändert 2026-12-10 | 1 Listing = 1 Game; nie hart löschen; Spielzeit aus Plattform (Konto, Steam `localconfig.vdf`), sonst ICHI-Sessions, nie addiert; nicht installierte Spiele sichtbar (P1); `platform_last_played_at`; `removed` nur bei belegter Abwesenheit; `classification` mit technischen Komponenten standardmäßig ausgeblendet (C); manuelle Klassifizierung (`classification_override`), technische Einträge ohne Start, Sessions und Fullscreen (O-TC1–O-TC4) | S4 erfüllt (2026-12-08); S2: Semantik `LastPlayed`; S4 Epic: `external_id` |
| [0005](0005-persistenz-und-migrationen.md) | Persistenz und Migrationen | Accepted 2026-12-08 | `rusqlite`, WAL, `VACUUM INTO`-Backup, `com.ichi.gaminghub` | D3: Kollisionsprüfung |
| [0006](0006-plattformadapter-und-fehlerisolation.md) | Plattformadapter und Fehlerisolation | Accepted 2026-12-08, geändert 2026-12-10 | offline, nur lesend, ohne Konto; Timeout ohne Thread-Abbruch; ~~Epic im Release bis R2 aus~~ nur hinzugefügte Plattformen (`platform_source`, ADR-0016); Steam: eigener VDF-Parser, kein `steamlocate`; technische Komponenten klassifiziert statt gefiltert (C), nur explizite Merkmale (O-TC4) | S4 Epic-Teil offen |
| [0007](0007-launch-session-tracking-und-spielstatus.md) | Launch, Session-Tracking, Spielstatus | Accepted 2026-12-08, geändert 2026-12-10 | Start nur über den Launcher (URI bzw. Launcher-Exe), Exe-Start nur für manuelle Spiele; Polling inklusive externer Starts, Status mit Push; technische Einträge ohne Start und Sessions (O-TC2) | S2 abgeschlossen mit Einschränkungen; Rest: Launch-Abnahme (ADR-0007 „Konsequenzen“) |
| [0008](0008-controller-input.md) | Controller-Input | Accepted 2026-12-08 | `gilrs`, Phasen inklusive `hold`/`cancel`; Druck/Halten im Fokusmanager | S1 |
| [0009](0009-fenster-und-moduswechsel.md) | Fenster und Moduswechsel | Accepted 2026-12-08 | ein Fenster, zwei Wurzeln; Startmodus Desktop; kein Minimieren; native Titelleiste (B) | Titelleisten-Bedingung durch PV-Entscheidung B erledigt (2026-12-08) |
| [0010](0010-artwork.md) | Artwork, Overrides, Auslieferung | Accepted 2026-12-08 | eine aktive manuelle Auswahl pro Typ (Unique-Index); Automatik schreibt nie manuell; manuelle Dateien in `app_data_dir` | – (P3 freigegeben 2026-12-10) |
| [0011](0011-sicherheitsmodell.md) | Sicherheitsmodell | Accepted 2026-12-08, Ergänzung Accepted 2026-12-10 | CSP ohne Remote (für WebView2 korrigiert: `http://ichi-img.localhost`, `http://ipc.localhost`); Geheimnisse: SteamGridDB-Key und eigene Plattform-Zugangsdaten (Credential Manager bzw. DPAPI); Login-Fenster ohne Capabilities | S3 erfüllt (2026-12-08); Login-Fenster-Spike (ADR-0015) |
| [0012](0012-logging-und-diagnose.md) | Logging und Diagnose | Accepted 2026-12-08 | lokal; nie Keys, Header, Provider-Bodies, Suchbegriffe | – |
| [0013](0013-integrationsgrenzen.md) | Integrationsgrenzen | Accepted 2026-12-08, **neu gefasst und Accepted 2026-12-10** | E7 neu; Quellenkatalog lokal (Teil A) und Konto (Teil B) für sechs Plattformen; R1/R2 entfallen; fremde Client-Secrets ausgeschlossen, Website-Kennungen zulässig (P2); Start nur über Launcher | Spike je Quelle vor der Umsetzung |
| [0014](0014-steamgriddb-artwork-provider.md) | SteamGridDB als optionaler Artwork-Provider | **Accepted 2026-12-08 mit Bedingungen** | Provider-Modul (`reqwest`), nur auf Nutzeraktion, nur Desktop; API verifiziert; Invarianten T-INV-1 bis 7 | ~~R2/OA-1~~ gegenstandslos (2026-12-10); `keyring` [A]; Epic-ID (OA-5) |
| [0015](0015-hybride-plattformintegration.md) | Hybride Plattformintegration | **Accepted 2026-12-10** mit Bedingung | lokaler Adapter + optionaler Konto-Connector je Plattform; `SecretStore` (Credential Manager/DPAPI); Browser-Login im isolierten Fenster; Sync nur lesend, lokal gespeichert; Spielzeit nie addiert; Trennen löscht alle Geheimnisse | `WebSession` erst nach Login-Fenster-Spike (Stufe 0); Spike je Connector |
| [0016](0016-quellenverwaltung-und-manuelle-spiele.md) | Quellenverwaltung und manuelle Spiele | **Accepted 2026-12-10** | `platform_source` statt Schalter; Erkennung nur als Vorschlag; manueller Pfad; manuelle Spiele nur per `.exe` mit Parametern und Arbeitsordner; SteamGridDB: Treffer bestätigen, danach Artwork automatisch (Rang 3); keine Duplikate je Quelle, Startziel-Prüfung gegen Plattformspiele; Reaktivierung entfernter manueller Spiele; Entfernen ist Soft-Delete | O-16-1 entschieden (O-SM2); Konflikte K1–K14 mit master |
| [0017](0017-design-desktop-und-vollbild.md) | Design: Desktop, Vollbild im Big-Picture-Stil, Themes | **Accepted 2026-12-15** | zwei Oberflächen, ein Datenbestand; Elemente aus tvOS-Steam (Startbild, Regale, Fokus-Karte, Glas); Glas abschaltbar; Themes `graphite`/`midnight`/`black`/`aurora`, Akzente; Einstellungen in sieben Bereichen, Schriftgröße, Bewegung reduzieren; ersetzt creative-foundation §2.4 Punkt 1 und 4 | CD zieht creative-foundation nach; WebView2 ungeprüft |
| [0018](0018-lokale-quellen-ubisoft-ea-battlenet.md) | Lokale Quellen Ubisoft Connect, EA app, Battle.net | **Accepted 2026-12-15** | nur lesend, offline, Registry bzw. `installerdata.xml`; Start nur über den Launcher (`uplay://`, `origin2://`, `Battle.net.exe --exec`); MIT-Vorlagen mit Hinweis, Origin-Plugin ohne Lizenz nur gelesen; keine eingebetteten Secrets | auf Windows ungeprüft |
| [0019](0019-marktdaten.md) | Marktdaten: Spielerzahl und beste Preise | **Accepted 2026-12-15** | Steam `GetNumberOfCurrentPlayers` und CheapShark, schlüssellos; kein SteamDB-Scraping; nur im Speicher zwischengespeichert; Einstellung `marketData`, Standard an | Live-Abruf ungeprüft |
| [0020](0020-kombinierte-freundesliste.md) | Kombinierte Freundesliste | **Accepted 2026-12-15** | `friends_list` über alle Konten; umgesetzt nur Steam (eigener Web-API-Key); GOG/Epic bleiben gesperrt, auch nach der PO-Freigabe (Client-Secrets gehören Epic/GOG), Ubisoft/EA/Battle.net ohne Konto | offizielle Schnittstellen abwarten |
| [0021](0021-module.md) | Eingebaute Module statt Plugin-Laufzeit | **Accepted 2026-12-15** | Keine nachladbaren Decky-/CSS-Loader-Plugins; eingebaute Module Gratis-Spiele (GamerPower), Sammlungen, Spielvorschläge, Klänge, Stil-Patches (Catppuccin, Rosé Pine); Einstellungen → Module | GamerPower-Abruf live ungeprüft |
| [0022](0022-spieldauer-sounds-seiten-logos.md) | Spieldauer, Soundpakete, modulare Seiten, Plattform-Logos | **Accepted 2026-12-15** | HowLongToBeat ohne Abfrage (Zeiten von Hand, Link zur Seite); Soundpakete im eigenen und im Audio-Loader-Format, Menümusik; Seiten aus schaltbaren, sortierbaren Abschnitten; Logos aus Simple Icons (CC0) | Sound und HLTB-Links nur unter Windows prüfbar |
| [0014-Anhang](0014-anhang-steamgriddb-pruefung.md) | Vor-Integrations-Prüfung SteamGridDB | Prüfbericht | Quellen mit Abrufdatum; P1–P17 verifiziert bzw. [A]; OA-1 bis OA-7 | – |

## Spikes

| ID | Inhalt | Voraussetzung / Status |
|---|---|---|
| S1 | Controller-Input inklusive Vibration | startklar |
| S2 | Launch und Session-Zuordnung, externe Starts, Recovery, Vordergrund-Quote | abgeschlossen mit dokumentierten Einschränkungen (PO, 2026-12-09; Steam und Epic je n=1); offene Punkte als Launch-Abnahmekriterien in ADR-0007; Schritt 9 („Spiel überlebt Schließen bzw. Absturz von ICHI“) ist als Abnahmekriterium in die Launch-Aufgabe verschoben (ADR-0007) |
| S3 | Typ-Generator, Single Instance, Titelleiste, CSP | **abgeschlossen 2026-12-08** (`docs/spikes/S3-toolchain.md`); übernommen in ADR-0001, 0003, 0009, 0010, 0011, 0014. M2–M6 für den MVP entfallen (B); offen: M1 |
| S4 | Fixtures `libraryfolders`, `appmanifest` (inklusive `LastPlayed`), Epic-Manifeste | **Steam-Teil abgeschlossen 2026-12-08** (`docs/spikes/S4-steam-fixtures.md`); übernommen in ADR-0004, 0005, 0006, 0013. **Epic-Teil offen** |
| S5 | GOG Galaxy: Registry, Startweg, `galaxy-2.0.db`, Konto (ADR-0013 #20–#23) | **abgeschlossen 2026-12-14 mit Einschränkungen** (n = 1 Spiel; `docs/spikes/S5-gog.md`, Fixtures `tests/fixtures/gog`): Registry und Konto tragfähig, Start nur über `GalaxyClient.exe /command=runGame`, nicht über `goggalaxy://`; Spielzeit optional |

**Manuelle Prüfungen aus S3** (Anleitung in S3, Abschnitt „Manuelle Prüfungen“)

| ID | Prüfung | betrifft | Stand |
|---|---|---|---|
| M1 | Single Instance: Vordergrund beim zweiten Start aus dem Explorer | ADR-0001 | Verhalten **entschieden** 2026-12-08 (vorn, sonst Taskleisten-Blinken, kein Fokus-Stealing); Prüfung **offen**, führt der Projektverantwortliche manuell durch; kein Blocker für T1 |
| M2–M6 | Snap Layouts, Aero Snap, Win+Pfeil, Doppelklick/Buttons, 150 % DPI der eigenen Titelleiste | ADR-0009 | **entfallen für den MVP** (Entscheidung B: native Titelleiste) |

Hinweis aus S3: Ein früher, fehlerhafter Lauf des Prüfskripts hat Klicks und Win+Pfeil-Tasten an das damals aktive Fenster gesendet.
- Das Titelleisten-Prüfskript `spikes/s3-toolchain/titlebar-probe.ps1` (nicht in master übernommen; Sicherheitsprüfung `docs/reviews/2026-12-08-titlebar-probe-security.md`) ist **abgelehnt und bleibt ausgeschlossen** (PV, 2026-12-08). Es gibt keine automatisierten Eingaben an Fenster (`SendInput` o. Ä.). Ein künftiger automatisierter GUI-Test braucht eine eigene Freigabe des PV und ein Code-Review.

SteamGridDB braucht keinen eigenen Spike. OA-5 und OA-6 (Epic-ID, Antwortfelder) prüft der Core Developer in der Umsetzung mit einem eigenen Key (~~R1~~, entfällt seit 2026-12-10).

## T1 „Walking Skeleton Steam“: Voraussetzungen
1. E1 bis E4 entschieden ✔
2. ADR-0002, 0004 und 0005 akzeptiert ✔
3. R1 Steam-Basis ✔ (2026-12-08)
4. S3 abgeschlossen ✔ (2026-12-08): Generator `tauri-specta` mit Auflagen (ADR-0003, Entscheidung A), Tauri =2.13.0, CSP mit `connect-src ipc: http://ipc.localhost` (ADR-0011), Single Instance (ADR-0001). M1 blockiert T1 nicht; M2–M6 entfallen.
5. S4, Steam-Teil, abgeschlossen ✔ (2026-12-08): `platform_last_played_at` und `classification` in der T1-Migration (ADR-0004/0005), Scan-Semantik und eigener VDF-Parser (ADR-0006).
6. Prüfung neuerer `tauri-specta`-RC-Versionen ✔ (2026-12-08, S3-Nachtrag): kein neueres RC auf crates.io, Pin unverändert, Toolchain 1.97.0, T1-Regeln in ADR-0003. Neubewertung bei rc.30 (kein Blocker).
7. Freigabe von T1 durch den Projektverantwortlichen ✔ **erteilt 2026-12-08, wirksam nach verifizierter Dokumentationsübernahme auf master.**

T1 darf beginnen, sobald die Übernahme dieser Dokumentation auf master verifiziert ist.

**Testbasis T1:** Die Fixtures `spikes/s4-steam-fixtures/fixtures/` (11 Fälle) und `expected.json` werden 1:1 als Steam-Adaptertests übernommen (Token-Ersatz wie in `check_fixtures.py::materialize`). Dazu kommen Reconcile-Tests für die `removed`-Regel aus ADR-0004 („Abwesenheit belegt“). Wegen Entscheidung C muss `expected.json` für `field_variants` angepasst werden: `228980` erscheint als Listing mit `classification: "technical"`, nicht als ausgelassen (ADR-0006). Dazu kommen Abfragetests für die Filterregel (ADR-0004) und der Test der Invariante „Scan überschreibt nie die manuelle Klassifizierung“ (ADR-0004, Konsequenzen; Override im Test direkt in der DB gesetzt).

Nicht Teil von T1: Epic, `librarycache`, Overrides, SteamGridDB, eigene Titelleiste, Launch und Sessions (damit auch `LAUNCH_NOT_SUPPORTED` und die Session-Regel für technische Einträge), Command `game_set_classification` und die Korrektur-UI, Fullscreen, Tabelle `setting` (es gilt der Standard `show_technical_components = false`). Die Spalte `classification_override` liegt in Migration 0001, wird in T1 aber nur gelesen (ADR-0004, ADR-0005).

## T1: Aufteilung und Akzeptanzkriterien
Quelle: `docs/reports/kickoff-archiv/KICKOFF-REPORT.md`, Abschnitt 8. Der Wortlaut der Kriterien ist unverändert übernommen. Wo ein Kriterium den heutigen ADRs widerspricht oder ungenau ist, steht die maßgebliche Lesart als **Präzisierung gemäß ADR-xxxx** daneben; bei Widerspruch gilt die Präzisierung.

**Aufteilung** (Schreibbereiche nach ADR-0002, ohne Überschneidung)

| Teil | Agent | Schreibbereich | Inhalt |
|---|---|---|---|
| T1a | Core Developer | `Cargo.toml` (Workspace), `crates/`, `src-tauri/` | Workspace, `ichi-core` und `src-tauri`, SQLite-Migration 0001, Trait `PlatformAdapter`, Steam-Adapter (`detect`, `scan`), `library::reconcile` (1 Listing = 1 Game), Command `library_list`, Event `library_changed`, generierte Typen (Export nach `frontend/src/shared/ipc/generated/` per `#[test]`, ADR-0003) |
| T1b | Frontend Developer | `frontend/` (ohne `frontend/src/shared/ipc/generated/`, das der Generator aus T1a schreibt) | Vite/React/TS mit `shared/` und `desktop/`, Liste mit Titel und Plattform, Leer- und Fehlerzustand |

*Präzisierung gemäß ADR-0004/0005/0006 (Inhalt T1a):* Migration 0001 enthält zusätzlich `platform_listing.platform_last_played_at`, `classification` und `classification_override`; der Snapshot liefert `unavailable_roots`, `unreadable_ids`, `unattributed_errors`; `reconcile` setzt die Regel „Abwesenheit belegt“ um und schreibt nie `classification_override`; `library_list` liefert alle nicht entfernten Einträge mit `isTechnical` (effektiv) und `hidden`.
*Präzisierung gemäß ADR-0004/0003 (Inhalt T1b):* Die Sichtbarkeit (technische Einträge standardmäßig aus) berechnet der eine Selektor in `frontend/src/shared/library/`, mit Tests; `shared/ipc/` re-exportiert die `*_Serialize`-Typen unter fachlichen Namen.
*Präzisierung gemäß ADR-0002:* Die generierten Dateien liegen physisch unter `frontend/`, werden aber nur vom Generator aus T1a geschrieben; T1b ändert sie nicht von Hand.

**Akzeptanzkriterien (vom Architect, unverändert übernommen)**

| AK | Wortlaut (Kickoff-Report, Abschnitt 8) | Präzisierung gemäß heutiger ADRs |
|---|---|---|
| 1 | `cargo test -p ichi-core` läuft ohne Tauri und ohne Steam grün. Es enthält Fixture-Tests für den Normalfall, zwei Bibliotheksordner, ein defektes `.acf` (wird übersprungen), fehlendes `libraryfolders.vdf` und „Steam nicht installiert“ (ergibt `NotInstalled`, keinen Fehler). | **Präzisierung gemäß ADR-0006/0004:** „defektes `.acf` wird übersprungen“ heißt: appid in `unreadable_ids`, kein neues Listing, ein bestehendes Listing bleibt **unverändert** (nicht `removed`, nicht `missing`). „Fehlendes `libraryfolders.vdf`“ ergibt einen **Scan-Fehler** `LIBRARYFOLDERS_MISSING` (defekt: `LIBRARYFOLDERS_INVALID`) ohne Zustandsänderung, keinen Rückfall auf den Steam-Root. Umfang: alle 11 S4-Fixtures mit angepasstem `expected.json` (`228980` als `technical`), Reconcile-Tests „Abwesenheit belegt“, Invariante manuelle Klassifizierung (ADR-0004). |
| 2 | Ein zweiter Scan mit unverändertem Fixture erzeugt keine neuen Datensätze. | Unverändert gültig. Ergänzend gemäß ADR-0004: `gameId`, `classification` und `classification_override` bleiben gleich. |
| 3 | Ein verschwundenes Spiel wird nach einem erfolgreichen Scan `missing`. Bei einem fehlgeschlagenen Scan bleibt alles unverändert. | **Präzisierung gemäß ADR-0004 („Abwesenheit belegt“) und ADR-0006 (nach S4) – weicht vom Wortlaut ab:** Ein Listing, das in einem erfolgreichen Scan fehlt, wird **`removed`** (nicht angezeigt, Daten bleiben), wenn seine Abwesenheit belegt ist (Bibliothek erreichbar oder nicht mehr gelistet). **`missing`** wird es, wenn es in einer gelisteten, aber nicht erreichbaren Bibliothek liegt; ebenso, wenn das Manifest da ist, der Installationsordner aber fehlt. Ein defektes Manifest ändert nichts. Satz 2 gilt unverändert und zusätzlich für `detect` = `NotInstalled`/`Error`. Testfälle: S4-Fixtures `stale_library` (→ `missing`), `broken_acf` (→ keine Änderung), erreichbare Bibliothek ohne Manifest (→ `removed`). |
| 4 | Die Migration läuft auf einer leeren DB genau einmal. Vor einer Migration einer nicht leeren DB entsteht ein Backup. | **Präzisierung gemäß ADR-0005:** Backup per `VACUUM INTO`; schlägt es fehl, wird nicht migriert (Nur-Lese-Modus mit Hinweis); höchstens 3 Backups; Downgrade-Schutz. Da T1 nur Migration 0001 hat, prüft der Test Satz 2 mit einer zusätzlichen, nur im Test vorhandenen Migration. |
| 5 | Unter Windows 11 erscheinen die Steam-Spiele ≤ 3 s nach Fensteröffnung. Ohne Steam erscheint ein Leerzustand, bei einem Adapterfehler ein Hinweis, und die App bleibt bedienbar. | **Präzisierung gemäß ADR-0004 (Entscheidung C):** „die Steam-Spiele“ sind die Einträge mit effektiver Klassifizierung `game`; technische Komponenten (`228980`) erscheinen in T1 nicht (Standardeinstellung). Sind nur technische Komponenten installiert, erscheint der Leerzustand nach CD (ES-3). Adapterfehler umfasst `LIBRARYFOLDERS_MISSING`/`_INVALID`. |
| 6 | Die TS-Typen sind generiert. Ein Check schlägt fehl, wenn sie veraltet sind. | **Präzisierung gemäß ADR-0003:** Generator `tauri-specta` (exakt gepinnt), Export per `#[test]`, Check `git diff --exit-code frontend/src/shared/ipc/generated` plus `tsc --noEmit`; `Cargo.lock` eingecheckt, Build mit `--locked`; keine 64-Bit-Integer in DTOs. |
| 7 | Das Frontend hat nur `core:default` und die App-Commands, kein FS-, Shell- oder SQL-Plugin. | **Präzisierung gemäß ADR-0011:** Für das gesamte MVP sind zusätzlich die nötigen Fensterfunktionen (Fullscreen, Position, Fokus, Theme) erlaubt; T1 braucht sie nicht, für T1 gilt der Wortlaut. `tauri-plugin-single-instance` (ADR-0001) ist ein Rust-Plugin ohne Frontend-Berechtigung und verletzt AK 7 nicht. |
| 8 | `cargo tree -p ichi-core` enthält kein `tauri`. | Unverändert gültig (ADR-0002). |
| 9 | Ein Start ohne Netzwerk läuft fehlerfrei. | Unverändert gültig (ADR-0001; T1 enthält keinen Provider). |

**Nachweis:** QA führt die Kriterien aus und dokumentiert die Ausgaben. Der Code Reviewer prüft vor der Integration (Kickoff-Report, Abschnitt 8).

**Klarstellung Coordinator 2026-12-08 (im Rahmen der ADRs)** – gilt für T1 als gemeinsamer Maßstab von QA, Code Reviewer und Entwicklern:
- **Scan** nur beim App-Start; es gibt in T1 **keinen** Rescan-Command (ADR-0006 „Scan beim Start und auf Anforderung“: der Teil „auf Anforderung“ ist nicht T1).
- **Keine Debug-Pfad-Überschreibung** (kein Schalter, der Steam-Pfade im Build umbiegt). Die AK5-Zustände „ohne Steam“ und „Adapterfehler“ werden über Core-Fixture-Tests (bis `AdapterStatus`, ADR-0006) und Frontend-Komponententests mit gemocktem Status (`adapter_status_list`, ADR-0003) nachgewiesen.
- **Manuell durch den PV:** M5 (Release-Exe, Liste ≤ 3 s, Sichtprüfung; AK5) und M9 (Start ohne Netzwerk; AK9) aus dem QA-Prüfplan `docs/qa/T1-pruefplan.md`. Diese Nummern sind nicht die S3-Prüfungen M1–M6 oben.
- **Nur-Lese-Hinweis (AK4):** einfacher Banner, gespeist aus `app_status()` (ADR-0003, ADR-0005).
- **ES-3** (nur technische Komponenten installiert) **ohne** Button „Technische Komponenten anzeigen“ (die Einstellung `setting` existiert in T1 nicht, ADR-0004).
- **Fehlerbanner** (Adapterfehler) **ohne Aktionen**.
- **AK6-Check** als lokales Skript `scripts/check-ipc-types.ps1` (Generierung, `git diff --exit-code frontend/src/shared/ipc/generated`, `tsc --noEmit`); kein Remote, keine CI in T1. Die CI-Formulierungen in ADR-0003 gelten ab Einführung einer CI.
- **Verbotene APIs (ADR-0001)** als lokales Skript `scripts/check-forbidden-apis.ps1`: Kill-APIs und verbotene Fokus-/Eingabe-APIs in `crates/`, `src-tauri/src/`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/*.json`, `frontend/src/`, `frontend/*.config.*`, dazu Cargo-/npm-Manifeste und Lockfiles auf Input-Simulations-Pakete (Treffer, fehlende Scanwurzel oder 0 Dateien → Exit 1; braucht PowerShell 7; dynamisch zusammengesetzte Namen werden nicht erkannt); Selbsttest mit `-SelfTest`. **Pflicht-Prüfschritt vor jedem Merge** wie der AK6-Check: beide Skripte müssen mit Exit 0 laufen.

## T2 „Launch und Sessions“: Spezifikation (Entwurf, 2026-12-09)
**Ort:** Dieser Abschnitt steht wie T1 im README und nicht in einer eigenen Datei. Er führt nur zusammen, was in ADR-0001, 0003, 0004, 0005, 0007, 0011 und 0012 entschieden ist. Die Abnahmekriterien stehen verbindlich in ADR-0007 („Konsequenzen“) und werden hier nicht neu formuliert. QA, Code Reviewer und Entwickler kennen den Ort aus T1. Neue Entscheidungen trifft der Abschnitt nicht; Vorschläge des Architekten sind als solche markiert; die PO-Entscheidungen vom 2026-12-09 stehen am Ende.

**Grundlage (PO-Entscheidungen 2026-12-09):** E1: T2 wird mit Maus und Tastatur umgesetzt und abgenommen; Controller ist eine eigene Aufgabe. E2: minimales strukturiertes Logging ist Teil von T2a. E3 (O-TC5a = ja): Umklassifizierung gesperrt, solange ein Spiel startet oder eine aktive Session hat (ADR-0004). O-TC5b bleibt offen. Dazu die Entscheidungen zu O-T2-1 bis O-T2-5, zu den Architect-Vorschlägen und zu den CD-Fragen O-LS1 bis O-LS6 (Liste am Ende dieses Abschnitts).

**Voraussetzungen**
1. **R-04** erledigt **vor** Migration 0002 (Backup-Rotation löst den Nur-Lese-Modus nicht fälschlich aus).
2. **R-03** erledigt, bevor `install_path` für Start oder Session-Tracking genutzt wird (`installdir` ist ein einzelner Ordnername).
3. ADR-0007 mit diesen Kriterien und dieser Abschnitt auf master; Freigabe T2 durch den PO.
4. PO-Fragen O-T2-1 bis O-T2-5 ✔ entschieden 2026-12-09.

**Aufteilung** (Schreibbereiche nach ADR-0002, ohne Überschneidung, wie T1). **Reihenfolge:** T2a vor T2b, weil T2b die von T2a generierten Typen (`GameDto`, Events, `ErrorCode`) braucht; T2b kann vorher nur mit Mocks arbeiten.

| Teil | Agent | Schreibbereich | Inhalt |
|---|---|---|---|
| T2a | Core Developer | `Cargo.toml` (Workspace), `crates/`, `src-tauri/` | Migration 0002; `launch/` (Steam-URI; Epic-URI nur im Dev-Build, mit Unit-Tests); `sessions/` (Tracker, Recovery); `library::status`; Commands, Events und `ErrorCode`-Erweiterung; generierte Typen; Logging nach E2; Tracker-Zustand als Grundlage der E3-Sperre |
| T2b | Frontend Developer | `frontend/` (ohne `frontend/src/shared/ipc/generated/`) | Spielen-Aktion, Desktop-Schnellstart per Doppelklick bzw. Ctrl+Enter (PH §4.3), Statusanzeige, „Zum Spiel wechseln“, Fehlertexte im Sprachkatalog (DE/EN) für alle neuen Codes, Toast „Gespielt“, Statusansagen; Gestaltung nach CD `docs/design/launch-states.md` (sobald auf master), nur Desktop, nur Maus und Tastatur |

**Migration 0002** (ADR-0004 Tabelle `session`, ADR-0005 Ablauf: Backup vor der Migration, eine Transaktion, `user_version` = 2, Test gegen eine Fixture-DB der Version 1)
- `session`: `id TEXT PK`, `game_id` → `game` und `installation_id` → `installation` (beide `NOT NULL`, `ON DELETE RESTRICT`), `started_at`, `ended_at NULL`, `last_seen_at`, `origin` (`ichi_launch`/`detected`, `CHECK`), `end_reason NULL` (`process_exit`/`ichi_closed`/`recovered_crash`, `CHECK`), `pid INTEGER`, `process_start_time`. Zeitstempel als ISO-8601-UTC-Text wie in 0001. `CHECK ((ended_at IS NULL) = (end_reason IS NULL))`.
- Indizes: `(game_id, started_at)` für Spielzeit und „zuletzt gespielt“; Teilindex auf offene Sessions (`WHERE ended_at IS NULL`) für Recovery und Sperre.
- Nicht in 0002: Tabelle `setting` (O-T2-4: keine Einstellung in T2), `artwork`.

**Commands und Events** (`tauri-specta`, `Result<T, IpcError>`, ADR-0003; keine 64-Bit-Integer in DTOs, `pid` bleibt im Core)

| Command / Event | Inhalt | Fehlercodes |
|---|---|---|
| `game_launch(gameId)` | Prüft im Core: Eintrag vorhanden, nicht technisch, Status erlaubt (`ready`, `error`, `unavailable`; abgelehnt `launching`/`running` und `missing`, ADR-0007 „Start erlaubt je Status“); bildet `launch_spec` aus Adapterdaten, prüft das Schema gegen die Whitelist (ADR-0011) und ruft den Launcher im Core auf. Antwort sofort nach dem Aufruf; der Fortschritt kommt per Event. | `NOT_FOUND`, `LAUNCH_NOT_SUPPORTED`, `LAUNCHER_NOT_FOUND`, `URI_HANDLER_FAILED`, `GAME_BUSY` (bei `launching`/`running`, gleiche Bedeutung wie bei der Klassifizierung, ADR-0003; nach `error` ist ein erneuter Versuch erlaubt, ADR-0007), `NOT_FOUND` auch bei unzulässigem `install_path`, `INTERNAL` |
| `game_focus_window(gameId)` | ADR-0007 „Zum Spiel wechseln“: Fenster der Session-PIDs, `SW_RESTORE` bei minimiert, `SetForegroundWindow`, kein zweiter Versuch | `NOT_FOUND`, `FOCUS_WINDOW_FAILED` (auch wenn kein `running`) |
| `library_list()` (erweitert) | `GameDto` zusätzlich: `status`, `runningSince`, `origin`, `errorCode`, `errorParams` (dieselben Werte wie im Event) und `playtimeMinutes` (`null` ohne Sessions, ADR-0004); `lastPlayedAt` nach ADR-0004 mit Sessions | wie bisher |
| `game_status_changed` | `{gameId, status, runningSince, origin, errorCode, errorParams}` (ADR-0007, ergänzt um `origin`) | – |
| `session_ended` | `{gameId, durationMinutes}`, **nur** bei `end_reason = process_exit`, für beide `origin`; danach `library_changed{gameIds}` für Spielzeit und „zuletzt gespielt“ | – |

- `status`: `ready`, `notInstalled`, `launching`, `running`, `error`, `unavailable`, `missing` (ADR-0007). Der Status ist jederzeit über `library_list` abfragbar, nicht nur per Event (RQ-LS5).
- `LAUNCH_TIMEOUT` trägt `errorParams = {timeoutSeconds}`, damit die UI die Zahl nicht fest im Text hat (RQ-LS5). Der Wert ist in T2 fest 90 s; „konfigurierbar“ aus ADR-0007 braucht die Settings und ist nicht T2.
- Neue Codes im Enum und im Sprachkatalog: `LAUNCH_TIMEOUT`, `LAUNCHER_NOT_FOUND`, `URI_HANDLER_FAILED`, `LAUNCH_NOT_SUPPORTED`, `FOCUS_WINDOW_FAILED`, `GAME_BUSY`. `EXE_NOT_FOUND` und `SPAWN_FAILED` nicht in T2 (keine lokalen Spiele, O-T2-2).
- `game_get` und `sources_available` sind für T2 nicht nötig.

**Tracker und Parameter** (ADR-0007, bestätigt durch S2 mit n=1)
- Poll alle 3 s, Ende nach 2 leeren Polls, Launch-Timeout 90 s, Heartbeat `last_seen_at` alle 60 s.
- `process_hints`: Mechanismus vorhanden, Liste leer (S2 lieferte keinen Eintrag); ein Unit-Test prüft den Ausschluss mit einem Test-Eintrag.
- Pfad-Index nur aus Installationen mit Status `installed` und wirksamer Klassifizierung `game`. Der Pfad-Index wird als veraltet markiert (nach einem Scan mit `library_changed`, nach `game_set_classification` unter dem Tracker-Lock) und vor dem nächsten Abgleich unter dem Tracker-Lock neu aufgebaut.
- **Pfadprüfung (Review T2, A1):** `install_path` aus der DB wird beim Aufbau des Pfad-Index **und** in `game_launch` erneut geprüft (ADR-0007): direkt unter `<Bibliothek>\steamapps\common`, letzter Teil genau ein Ordnername nach R-03. Sonst: nicht im Index, nicht startbar, Status `missing`, DB unverändert, Log-Eintrag nach E2 (siehe „Logging“). Test mit einer Fixture-Zeile mit unzulässigem Pfad. Die Pfadprüfung gilt in T2 nur für Steam; die Epic-Pfadprüfung gehört zur Aufgabe, die Epic-Einträge liefert. `game_launch` lehnt dann mit `NOT_FOUND` ab (Vorschlag Architect, kein neuer Code; die UI zeigt bei `missing` keinen Spielen-Button).
- Prozessabfrage nur mit `PROCESS_QUERY_LIMITED_INFORMATION`; keine Eingriffe in Prozesse (ADR-0001, Forbidden-API-Check).

**Recovery und Lebenszyklus** (ADR-0001, ADR-0007)
- Start: nach Öffnen und Migration der DB und **vor** dem Fenster werden offene Sessions mit `ended_at = last_seen_at`, `end_reason = recovered_crash` geschlossen. Läuft das Spiel noch, legt der erste Poll eine **neue** Session mit `origin = detected` an.
- Schließen (E4): offene Sessions mit `ended_at = jetzt`, `end_reason = ichi_closed`, innerhalb des 2-s-Timeouts. Kein Eingriff in Spielprozesse.
- Für `ichi_closed` und `recovered_crash` gibt es **kein** `session_ended` und keinen Toast (RQ-LS2).
- Nur-Lese-Modus der DB (ADR-0005; PO-Entscheidung 2026-12-09): Start und Status funktionieren im Speicher, Sessions werden nicht geschrieben; der bestehende Banner aus T1 genügt. Folge: Nach Spielende gibt es **kein** `session_ended` (keine Session, keine Dauer) und damit keinen Toast „Gespielt“; der Status wechselt nur per `game_status_changed`.
- Vordergrund nach Spielende: `SW_RESTORE` bei minimiertem ICHI, dann `SetForegroundWindow` (nicht Tauris `set_focus()`, ADR-0001 Präzisierung 2026-12-13), nach 500 ms `request_user_attention`, wenn ICHI nicht vorn ist. Immer aktiv, keine Einstellung (O-T2-4).

**Logging (E2, ADR-0012)**
- `tracing` mit Datei-Appender in `app_log_dir`, tägliche Rotation, höchstens 7 Dateien, Level fest `info` (die Umschaltung auf `debug` braucht die Settings und ist nicht T2). Initialisierung als Schritt 2 des Starts (ADR-0001).
- Genau diese Ereignisse, strukturiert mit Feldern: Start angefordert (`gameId`, `platform`) und Ergebnis (ok oder `ErrorCode`); Prozess erkannt (`gameId`, `pid`); Session begonnen (`sessionId`, `gameId`, `origin`) und beendet (`sessionId`, `endReason`, Dauer in Sekunden); Timeout (`gameId`); Fokuswechsel (`gameId`, ok oder `FOCUS_WINDOW_FAILED`); Vordergrund nach Spielende (fokussiert oder Taskleisten-Hinweis); Recovery beim Start (Anzahl geschlossener Sessions je `end_reason`); abgelehnter `install_path` (`gameId`, ohne Pfad; Level `warn`).
- Nie: Prozesslisten, nicht zugeordnete Prozesse, Exe-Pfade, URIs, Titel. Ein Test prüft mit einem simulierten Snapshot, dass ein nicht zugeordneter Prozess nicht in der Logdatei steht.
- Nicht T2: Logging der Adapter und des Scans, „Logs-Ordner öffnen“ (Rest von B-04).

**Sperre nach E3** (kommt mit der Aufgabe, die `game_set_classification` einführt; O-T2-3: nicht T2. T2 liefert den Tracker-Zustand und `GAME_BUSY` für den Doppelstart): `GAME_BUSY`, solange das Game `launching` ist oder eine offene Session hat; Prüfung im Core über den Tracker-Zustand, die UI deaktiviert die Einträge zusätzlich (ADR-0004). **Atomar (Review T2, A2):** Prüfung, Schreiben von `classification_override` und Markieren des Pfad-Index geschehen unter demselben Lock wie das Öffnen einer Session (Lock-Reihenfolge Tracker vor Store); Test: Umklassifizierung und erster Treffer eines extern gestarteten Spiels im selben Poll ergeben entweder `GAME_BUSY` oder keine Session, nie beides.

**Epic:** Launch nur im Dev-Build, solange R2 fehlt (ADR-0006, ADR-0013); im Release-Build ist das Schema `com.epicgames.launcher://` gesperrt (Sperre gegenstandslos seit 2026-12-10, ADR-0013 neu). T2 liefert den Epic-Startweg mit Unit-Tests; Kriterium 2 wird mit der Epic-Adapter-Aufgabe abgenommen (O-T2-1).

**Abnahme**
- **Manuell (PO):** Kriterien 1 und 3–7 der Launch-Aufgabe in ADR-0007 („Konsequenzen“); Kriterium 2 bedingt, mit der Epic-Adapter-Aufgabe (O-T2-1). Kriterium C1 gehört zur Controller-Aufgabe.
- **Automatisiert:** die Tracker-Tests aus ADR-0007 „Konsequenzen“; von den `GAME_BUSY`-Tests nur `game_launch` bei `launching`/`running` ohne zweiten Launcher-Aufruf. Die Tests zur Umklassifizierung (Sperre und Wettlauf gegen den Tracker) kommen mit der Umklassifizierungs-Aufgabe (O-T2-3); T2a stellt dafür keine zusätzliche interne Funktion bereit. Dazu Migrationstests (leere DB; Version 1 mit Backup); Recovery-Tests (`recovered_crash` mit `last_seen_at`, `ichi_closed`, neue Session `detected`); Logging-Test oben; Frontend-Komponententests für alle Status mit gemockten Daten; `scripts/check-ipc-types.ps1` und `scripts/check-forbidden-apis.ps1` mit Exit 0 vor jedem Merge. `cargo test -p ichi-core` bleibt ohne Tauri und ohne Steam grün.

**Nicht Teil von T2:** Controller-Eingabe (ADR-0008, Kriterium C1, Schnellstart H1), Fullscreen samt seiner Tastatur-Schnellstarts, Epic-Erkennung bzw. Epic-Teil von S4, lokale Spiele (O-T2-2), `game_set_classification` und Korrektur-UI samt E3-Sperre (O-T2-3), B-03, Rest von B-04, CI (R-05), SteamGridDB, Tabelle `setting`, Einstellung zum Vordergrund nach Spielende und konfigurierbarer Timeout (O-T2-4), „Spielzeit-Verlauf löschen“, O-TC5b.

**CD-Anforderungen** (`docs/design/launch-states.md`, Entwurf CD, noch nicht auf master)

| RQ | Umgang |
|---|---|
| RQ-LS1 `origin` im Status | übernommen: Feld `origin` in `game_status_changed` und `GameDto` |
| RQ-LS2 kein Event für `ichi_closed`/`recovered_crash` | übernommen: `session_ended` nur bei `process_exit` |
| RQ-LS3 Einstellung schaltet auch das Taskleisten-Blinken ab | **entfällt** (O-T2-4: keine Einstellung; damit auch O-LS5) |
| RQ-LS4 `GAME_BUSY` | übernommen (ADR-0003, ADR-0004) |
| RQ-LS5 Timeout lesbar | übernommen: Status über `library_list` abfragbar; `timeoutSeconds` in `errorParams`, Wert in T2 fest |
| Toast „Gespielt“ erst mit Fokus | übernommen (O-LS4 = ja); nur Frontend (Fensterfokus), keine Core-Folge |

**Entscheidungen des PO (2026-12-09, Empfehlungen angenommen)**
- **O-T2-1 Epic:** ja. T2a baut den Epic-Startweg nur im Dev-Build mit Unit-Tests; Kriterium 2 wird mit der Epic-Adapter-Aufgabe abgenommen.
- **O-T2-2 Lokale Spiele:** nein, nicht T2.
- **O-T2-3 Korrektur der Klassifizierung:** nein, `game_set_classification` und Korrektur-UI nicht in T2; die E3-Sperre kommt mit der Aufgabe, die die Umklassifizierung einführt. T2 liefert den Tracker-Zustand.
- **O-T2-4 Einstellung Vordergrund:** nein, keine Einstellung; ICHI kommt nach Spielende immer nach vorn, sonst blinkt die Taskleiste. RQ-LS3 und O-LS5 entfallen.
- **O-T2-5 Desktop-Schnellstart** per Doppelklick bzw. Ctrl+Enter: ja, in T2.
- **Architect-Vorschläge:** Doppelstart aus ICHI wird mit `GAME_BUSY` abgelehnt; bei Nur-Lese-DB startet ICHI trotzdem, ohne Session-Schreibzugriffe.
- **CD-Fragen:** O-LS1 ja („Erneut versuchen“ nach `LAUNCH_TIMEOUT` sofort aktiv, also keine Core-Sperre); O-LS2 nein (kein Hinweis nach Absturz, keine Recovery-Daten für die UI); O-LS3 nein (keine Sperre bei `error`); O-LS4 ja (Toast wartet auf Fokus); O-LS5 entfällt (O-T2-4); O-LS6 nein.
- **B1:** Es gelten die UI-Beschriftungen des CD für die Einstufung („Als Spiel behandeln“, „Als technische Komponente markieren“, „Zurück zur automatischen Einstufung ({Ergebnis})“); ADR-0004 verweist auf `creative-foundation.md` §4.7.1.

## Integrationsreihenfolge (freigegeben 2026-12-10, P6)
Kriterien: Nutzen (Bibliothek, Spielzeit, Erfolge), Stabilität der Quelle, Auth ohne Grenzfall, Aufwand. Jede Stufe beginnt mit einem Spike, der die [A]-Angaben aus ADR-0013 prüft.

| Stufe | Plattform | Lokal | Konto | Begründung |
|---|---|---|---|---|
| 0 | Fundament | – | `SecretStore`, Connector-Rahmen, Status, Quellenverwaltung (`platform_source`, ADR-0016), Login-Fenster-Spike | Voraussetzung für alle Connectors |
| 1 | **Steam** | vorhanden (T1) | Web API mit eigenem Key + OpenID (#17, #18) | offiziell dokumentiert, liefert Bibliothek, Spielzeit und Erfolge; kein Browser-Login nötig |
| 2 | **Epic** | Adapter nach S4-Epic (#9, #10) | Bestellhistorie per `WebSession` (#25) | Launch existiert schon (T2); Konto liefert nur die Bibliothek (Spielzeit nur aus ICHI-Sessions, #26 ausgeschlossen); erster `WebSession`-Connector |
| 3 | **GOG** | Registry (#20), Start nur über GOG Galaxy (#21) – **lokal umgesetzt 2026-12-14** (S5); Spielzeit optional aus Galaxy-DB (#22) – **umgesetzt 2026-12-14** | Web-Bibliothek per `WebSession` (#23) – **umgesetzt 2026-12-14** | einfache Formate; nutzt den `WebSession`-Rahmen aus Stufe 2 |
| 4 | **Battle.net** | `product.db`, Start über den Launcher (#40, #41) | Spieleliste per `WebSession` (#42) | kleine Bibliothek; Protobuf-Format und Start ohne URI erhöhen den Aufwand |
| 5 | **Ubisoft** | Registry, `uplay://` (#30, #31) | Web-Services mit Website-Kennung (#32, P2) | lokal einfach; Konto mit undokumentierten Diensten |
| 6 | **EA** | EA app (#50, #51) | GraphQL mit Website-Client-ID (#52, P2) | Formate wechseln häufig; höchster Pflegeaufwand |

Lokale Adapter späterer Stufen dürfen vorgezogen werden, weil sie keinen Konto-Teil brauchen.

## Offene Punkte für den Projektverantwortlichen
**Hybrides Modell (2026-12-10):**
- ~~P1–P6~~ → entschieden 2026-12-10 (Abschnitt „Grundlage“).
- **Offen, kein Blocker:** Aktion „Über den Launcher installieren“ für nicht installierte Spiele (Produkt- bzw. CD-Frage, ADR-0015). Bis dahin keine solche Aktion.

~~**Nächster Implementierungsschritt: Stufe 0 (Fundament)**~~ → ersetzt durch „Implementierungsreihenfolge“ unten (O-SM4); dieser Text ist die ursprüngliche Stufe 0 von ADR-0015 und entspricht jetzt Schritt 6 (ohne Credential-Manager-Teil), ein eigener Auftrag an den Core Developer nach PO-Freigabe:
1. `SecretStore` (Credential Manager über `keyring`, DPAPI-Datei für größere Blobs) mit Test „Geheimnis nie in Log, DB oder IPC“.
2. Connector-Rahmen: Trait `AccountConnector`, Thread mit Timeout, Status `account_status` analog `adapter_status`, Host-Allowlist, Drosselung.
3. ~~Laufzeitschalter `integration.<p>.local`/`.account` (Tabelle `setting`) und `integration_list()`.~~ Quellenverwaltung nach ADR-0016 (`platform_source`, `source_list`, Vorschläge, manueller Pfad), inklusive der Konflikte K1–K5 (Startscan, Leerzustände, Tracker, Launch). Upgrade nach Q0 (Steam gilt als hinzugefügt).
4. Migration für `account_link`, `account_entitlement`, `platform_playtime`, `achievement`, `listing_metadata` (gehört zu Stufe 0, nicht zu dieser Dokumentation).
5. Login-Fenster-Spike (Bedingung für `WebSession`), Ergebnis als Spike-Bericht.
Danach Stufe 1: Steam-Konto (#17, #18) und Steam `localconfig.vdf` (#4).

**Quellenverwaltung und manuelle Spiele (ADR-0016):**
- ~~Q0–Q6~~ → entschieden 2026-12-10 (ADR-0016 „PO-Entscheidungen“): Q0 Steam gilt beim Upgrade als hinzugefügt; Q1 eindeutiger Treffer vorausgewählt, Bestätigung nötig; Q2 Artwork nach Bestätigung automatisch, manuell hat Vorrang; Q3 nur `.exe`; Q4 „Nicht jetzt“ vorübergehend, Zugangsdaten beim Entfernen bestätigen (Standard Ja), Bibliotheksdaten bleiben; Q5 Reaktivierung samt ICHI-Spielzeit; Q6 keine Doppelführung, Vergleich des konkreten Startziels.
- ~~**O-16-1**~~ → entschieden mit O-SM2 (Hinweis mit drei Aktionen, „Beide behalten“ dauerhaft).
- ~~**O-NI2**, **O-SM4**~~ → entschieden 2026-12-10 (Abschnitt „Grundlage“).
- **O-SM1 (CD):** Spezifikation der Kontoanbindung, vor dem Steam-Konto. Eingaben des Architect stehen in ADR-0016 „Kontoanbindung (O-SM1)“.

**Implementierungsreihenfolge (freigegeben mit O-SM4, geprüft 2026-12-10)**
Jeder Schritt ist ein eigener Auftrag mit Review; Migrationen nur im jeweiligen Schritt.

| # | Inhalt | Braucht | Liefert / AK | Konflikte (ADR-0016) |
|---|---|---|---|---|
| 0 | **Integration der Dokumente** (siehe „Branch-Abgleich“) | Review; CD-Dokumente fertig (Spielzeit-Texte korrigiert, uncommittet) | gemeinsame Basis auf master | – |
| 1 | **Quellenverwaltung, Core:** Migration `0003` (`platform_source` mit Q0-Befüllung, `setting` mit Onboarding-Kennzeichen, `installation.working_dir`, `manual_platform_overlap`); `source_list`/`_suggestions`/`_add`/`_set_root`/`_set_enabled`/`_remove`/`_rescan`, `source_pick_folder`; Startscan, Tracker-Pfad-Index und `game_launch` nur für aktive Quellen (`SOURCE_NOT_CONFIGURED`); `root_override` im Steam-Adapter; Kommentar in `domain.rs` | 0 | Grundlage AK-SM1–SM7 | K1, K3–K7, K10 |
| 2 | **Quellenverwaltung, Frontend:** Einstellungen › Quellen, Onboarding ES-1, ES-3/ES-4 neu, Label „Manuell“, Filter „Installiert“, Selektoren O-NI1/O-NI2; QA-Prüfpläne T1/T2 anpassen | 1; CD-Dokumente auf master | AK-SM1–SM7 | K2, K8 |
| 3 | **Manuelle Spiele:** lokaler Adapter, `local_game_*` mit `pickRef`, Exe-Start detached mit `working_dir`, Pfad-Index für Exe außerhalb des Installationsordners, Duplikat/Reaktivierung (Q5), Q6-Prüfung, Overlap-Erkennung; Dialog zunächst ohne SteamGridDB | 1, 2 | AK-SM11 (ohne Plattform-Fall), AK-SM12, AK-SM13 (ohne Zuordnung) | K11 |
| 4a | **Artwork-Pipeline (ADR-0010):** Tabelle `artwork` (Migration, Nummer bei Übernahme), Schema `ichi-img`, Thumbs, Rangregel, `artwork_changed`; Steam `librarycache` | 1 (parallel zu 2/3 möglich) | Basis für 4b | K12 |
| 4b | **SteamGridDB (ADR-0014 Stufe 0/1/1b):** Credential-Manager-Teil des `SecretStore`, `reqwest`, Provider-Status, Key-UI, Suche mit Vorschau, Auswahl für Plattformspiele, Identifikation beim Hinzufügen und automatisches Artwork nach Bestätigung | 3, 4a; Bedingung `keyring` (ADR-0014) | AK-SM8–SM10, AK-SM13 (Zuordnung) | – |
| 5 | **Spielzeit nach Spielzeit-Grundsatz:** DTO (`playtimeSource`, `playtimePlatform`, ein ausgewiesener Wert), Tabelle `platform_playtime` mit PK `(listing_id, source)` (Migration, Nummer bei Übernahme), Steam `localconfig.vdf` (P4, Konto-ID nie gespeichert) | 1 (parallel zu 3/4 möglich); CD-Text ohne Zeile „In ICHI erfasst“ | Plattform-Spielzeit ohne Konto | K14 |
| 6 | **ADR-0015 Stufe 0:** DPAPI-Teil des `SecretStore`, Connector-Rahmen, Konto-Status, Konto-Tabellen inklusive `account_enabled`/`disconnected_at` (Migration), Trennen mit Datenlöschung nach M2, Login-Fenster-Spike mit Navigations-Allowlist | 4b, 5; **Konto-UI erst mit O-SM1** | Basis Kontoanbindung | – |
| 7 | **Steam-Konto** (#17, #18), dazu Steam-CDN-Artwork und Steam-Shop-Metadaten nur über den Connector (#7, #19, M4); danach Epic-Adapter; vor dem ersten Adapter von GOG, Ubisoft, Battle.net oder EA der Neuaufbau nach K13 (erledigt 2026-12-14, Migration 0008) | 6; **O-SM1 freigegeben**; S4-Epic beauftragt | Konto-Sync; mit Epic erst real testbar: Q6-Plattformfall (AK-SM11) und AK-SM14 | K9 (mit Epic), K13 |

**Prüfergebnis der Reihenfolge**
- **Ergänzt:** 4a Artwork-Pipeline (fehlte; ohne sie kein SteamGridDB und kein Q2). Exe-Start (K11) und „Erneut einlesen“ (K10) gibt es auf master noch nicht; sie gehören zu 3 bzw. 1.
- **Verschoben:** Der Credential-Manager-Teil des `SecretStore` entsteht mit 4b statt mit 6 (O-SM4), ohne Doppelbau.
- **Parallel möglich:** 4a neben 2/3; 5 neben 3/4. Migrationsnummern vergibt erst die Übernahme auf master (ADR-0005).
- **Nicht Teil dieser Reihenfolge, vor der Beta offen:** ~~B-03~~ (behoben 2026-12-14), Rest B-04, R-05 (CI), Controller (S1).

**Branch-Abgleich `Joe/architect` ↔ master (Stand 2026-12-10)**
- Basis `93d8e45`; master `65dab87` hat 30 Commits mehr. Die fünf älteren ADR-Commits dieses Branches (`d810569`..`426053a`) liegen auf master per Patch-ID gleich als `36b8f33`, `cf63ee3`, `8c8f376`, `546c199`, `004904c`; `git diff master 426053a -- docs/adr` ist leer.
- Zu übernehmen: `e1c1e45`, `9db3c4d` und der Nachbesserungs-Commit zum Review. `git merge-tree` mit Basis `426053a` gegen master ist für `9db3c4d` konfliktfrei (Code Reviewer).
- **Integrationsschritte** (vom PO freigegeben nach erfolgreichem Review):
  1. Auf master: `git cherry-pick e1c1e45 9db3c4d <Nachbesserungs-Commit>`; kein Merge des Branches (sonst kämen die fünf übernommenen Commits doppelt in die Historie).
  2. `Joe/architect`: `git merge --ff-only master`.
  3. CD: `docs/design` (vier geänderte Dateien, `sources-and-manual-games.md`, `account-connection.md`) committen, reviewen und vor Schritt 2 der **Implementierungsreihenfolge** auf master übernehmen.
- **Danach inhaltlich nachzuziehen** (eigene Aufträge): `docs/reports/projektstatus.md`, QA-Prüfpläne T1/T2, Code-Konflikte K1–K14 (ADR-0016).

**Bisherige Punkte:**
- ~~**SteamGridDB, Nutzungsbedingungen (ADR-0014, Anhang OA-1):**~~ gegenstandslos seit 2026-12-10 (keine Auslieferung). Ursprünglich: Die allgemeinen Bedingungen nennen „personal, non-commercial use“ und verbieten „automated use“. Vor R2 ist eine schriftliche Klärung mit SteamGridDB, LLC nötig, ebenso zu Caching (OA-2), Namensnennung (OA-3) und der Sekundärquelle zur Integrationsbitte (OA-7).
- ~~**ADR-0013 #15:** ausdrücklichen R1-Vermerk für SteamGridDB setzen~~ → gegenstandslos 2026-12-10 (E7 neu).
- ~~**ADR-0013:** R2 je Quelle vor dem Release~~ → gegenstandslos 2026-12-10 (keine Auslieferung).
- **ADR-0005:** Kollisionsprüfung `com.ichi.gaminghub` (inklusive Mutex-Name `com.ichi.gaminghub-sim` der Single Instance, ADR-0001).
- ~~**ADR-0003:** Prüfung neuerer `tauri-specta`-RC-Versionen~~ → erledigt 2026-12-08 (siehe T1-Voraussetzung 6).
- ~~**ADR-0004:** weitere Kriterien für technische Komponenten neben der ID-Liste~~ → entschieden 2026-12-08 (O-TC4): nur explizite Merkmale und IDs, keine Namensmuster.
- ~~**ADR-0004, technische Komponenten:** O-TC1, O-TC2, RQ-TC3, O-TC3~~ → entschieden 2026-12-08: im Fullscreen nie; kein Start; keine Sessions und keine Spielzeit; Korrektur in beide Richtungen, von Scans nie überschrieben (ADR-0004).
- ~~**ADR-0001, M1:** ob Taskleisten-Blinken genügt~~ → entschieden 2026-12-08: vorn, sonst Blinken, kein Fokus-Stealing. Offen bleibt nur die manuelle Prüfung M1 durch den PV (kein Blocker für T1).
- ~~**ADR-0004, O-TC5a:** Umstufung während `launching`/`running` sperren~~ → entschieden 2026-12-09 (PO E3): ja, `GAME_BUSY` (ADR-0004, ADR-0003).
- **ADR-0004, O-TC5b:** manuelle Wahl beim Setzen aufheben, wenn sie der automatischen gleicht (beim Scan nicht möglich, ohne O-TC3 zu verletzen). Technische Folgen beider Antworten in ADR-0004; bis zur Entscheidung gilt „nein“.
- ~~**T2:** offene Fragen O-T2-1 bis O-T2-5 und CD O-LS1 bis O-LS6~~ → entschieden 2026-12-09 (Abschnitt „T2“, „Entscheidungen des PO“).
- **Nach dem MVP:** eigene Titelleiste bzw. `tauri-plugin-decorum` nur mit eigener Freigabe (ADR-0009).
- **S4, Epic-Teil:** noch nicht beauftragt bzw. offen (ADR-0004 `external_id`, ADR-0006 Felder und Filter).
- **Befunde aus T1 (Review `Code-Reviewer` und QA, Stand `f50885a`):**
  - ~~**B-03 (Major): Store-Öffnungsfehler beendet ICHI ohne Hinweis.**~~ → behoben 2026-12-14: nativer Fehlerdialog vor dem Fenster, dann Beenden; die DB bleibt unverändert (ADR-0005). Ursprünglich verpflichtender Beta-Blocker (PV 2026-12-08).
  - R-03: `installdir` auf einen einzelnen Ordnernamen prüfen, bevor `install_path` genutzt wird (Start, Ordner öffnen, Session-Tracking).
  - R-04: Backup-Rotation darf den Nur-Lese-Modus nicht fälschlich auslösen; vor Migration 0002.
  - R-05: Pflichtprüfungen als CI-Jobs. Ist-Stand: zwei lokale Skripte, `scripts/check-ipc-types.ps1` (AK6) und `scripts/check-forbidden-apis.ps1` (Grep-Check auf Kill- und verbotene Fokus-APIs nach ADR-0001, vorhanden seit 2026-12-08). **Offen** bleibt der CI-Teil: Es gibt noch keine CI, beide Prüfungen laufen nur lokal.
  - B-04: kein Logging (Abweichung von ADR-0001, ADR-0006, ADR-0012); vor Beta.
  - B-05: altes `libraryfolders`-Format ohne Zusatzbibliothek wird abgelehnt (sicher, keine Zustandsänderung); Backlog.
  - B-10 (Minor): Scheitern das Speichern und das Schreiben des Status, bleibt der alte Status `ok` stehen.
- **ADR-0007:** Produktfrage „Spielzeit-Verlauf löschen“ (endgültiges Löschen von Sessions bzw. Spielzeit auf Wunsch des Nutzers): ob, wann und in welchem Umfang. Technisch wäre das eine eigene Löschregel neben dem Soft-Delete aus ADR-0004.

## Abgleich Design-Anforderungen (Stand 2026-12-08)
Quellen sind die Dokumente des CD unter `docs/design/`: `creative-foundation.md` (RQ-F), `empty-states.md` §7 (RQ-ES) und `artwork-change.md` §7 (RQ-AW).

Kategorien:
- **A** bereits durch ein ADR abgedeckt
- **P** ins ADR aufgenommen (Präzisierung ohne Entscheidungsänderung)
- **U** Detail für eine spätere Umsetzungsaufgabe
- **Q** Produktfrage

| RQ | Kurzinhalt | Kat. | Stelle / Bemerkung |
|---|---|---|---|
| RQ-F1 | `sort_title`-Normalisierung auch für die Suche | U | Die Regel steht in ADR-0004 (`game.sort_title`). Ob die Suche `sortTitle` aus `library_list` im Frontend nutzt oder einen Core-Command bekommt, entscheidet die Umsetzung (Suche ≤ 16 ms bei 2.000 Spielen spricht für das Frontend). |
| RQ-F2 | Lokales Spiel hinzufügen (Dateidialog im Core, Titelvorschlag) und entfernen (`removed`) | A + U | ADR-0004 (Zustandsregeln, „Lokal“), ADR-0006 (lokaler Adapter), ADR-0011 (lokale Exes nur per Dateidialog). Commands und Titelvorschlag in der Umsetzung. Duplikatprüfung und Startargumente: O-12 (CD + Architect). |
| RQ-F3 | `missing`: lokal „Exe neu wählen“, „Erneut prüfen“ | U | Folgt aus ADR-0004/0006. „Erneut prüfen“ = Scan der betroffenen Quelle über den bestehenden Scan-Command (bei lokalen Spielen nur die Existenzprüfung); „Exe neu wählen“ aktualisiert `installation.launch_exe` per Dateidialog im Core. |
| RQ-F4 | „Installationsordner öffnen“, „Logs öffnen“ über den Core-Opener | P | ADR-0011 „Opener im Core“: nur Ordner, nur über Kennungen (O-13 beantwortet: ja). |
| RQ-F5 | „Zum Spiel wechseln“ ohne Foreground-Umgehung | P | ADR-0007 „Zum Spiel wechseln bei `running`“: zulässig auf Nutzeraktion, `FOCUS_WINDOW_FAILED` als Fallback (O-11 beantwortet: ja, mit Grenzen [A, Launch-Abnahme]). |
| RQ-ES1 | Status „Scan läuft“ pro Adapter | P | ADR-0006, Fehlerisolation: `scanning: bool` im Status-DTO |
| RQ-ES2 | `Available{root}` als Anzeigepfad | U | `detect()` liefert `root` bereits (ADR-0006). Die Ausgabe an die UI ist ein Detail; den Pfad nach ADR-0012 nur lokal anzeigen. |
| RQ-ES3 | Vollständiger Katalog der Adapter-Fehlercodes | U | ADR-0003: Liste nicht abschließend, maßgeblich ist das Enum `ErrorCode`. Der Katalog entsteht mit T1. |
| RQ-ES4 | `last_successful_scan_at` pro Adapter | A | ADR-0006 (`last_success_at`), im DTO `lastSuccessAt` (P, ADR-0006) |
| RQ-ES5 | Kennung der Quellen im Build | P | ADR-0006: Command `sources_available()` |
| RQ-ES6 | Kennzeichen „Erststart abgeschlossen“ | U | Einstellung in der Tabelle `setting` (ADR-0005) |
| RQ-AW1 | Vorschau ohne Übernahme (Staging) für Dateien | P | ADR-0010, Präzisierungen: `artwork_preview_file` / `artwork_commit` (O-AW1 beantwortet: Staging umsetzen) |
| RQ-AW2 | Fehlercodes des Datei-Imports inklusive `ARTWORK_TOO_LARGE{maxMb}` | P | ADR-0010 (Codes und Warnungen), ADR-0003 (Codeliste) |
| RQ-AW3 | Wirksames Artwork je Typ mit Quelle, Rängen, `manualMissing` | P + U | ADR-0010: Regel „Datei fehlt → Datensatz bleibt, nächste Quelle wirksam, `manualMissing`“ (P); genaue DTO-Form (U) |
| RQ-AW4 | `retryAfterSec` bei `rate_limited` | P | ADR-0014, Vorschau / Präzisierungen |
| RQ-AW5 | Event `artwork_changed{gameId, kind}` | P | ADR-0010, ADR-0003 (Event-Tabelle) |
| RQ-AW6 | Feste externe Links über den Core mit Allowlist | P | ADR-0011 `open_external_link(linkId)` |
| RQ-AW7 | `total` und „weitere Seiten“ in `sgdb_list_assets` | A + P | ADR-0014 (`page`, `total`), ergänzt um `hasMore` |
| RQ-AW8 | Kandidaten der Titelsuche mit `name`, `releaseYear?` | P | ADR-0014: `{remoteGameId, name, verified}`. **`releaseYear` liefert die API nicht** (Anhang P4); der CD sollte die Kandidatenliste ohne Jahr gestalten. |
| RQ-AW9 | Ersetzen entfernt die vorherige Kopie; nie zwei manuelle Datensätze | A | ADR-0010 (Unique-Index, Ersetzung, Löschen der alten Datei), ADR-0014 (Invarianten T-INV-3/4) |
| RQ-TC1 | `isTechnical` je Spiel; alle Einträge liefern, UI filtert | P | ADR-0004/0003 (2026-12-08): `library_list` liefert alle Einträge mit `isTechnical` und `hidden`; Filter in **einem** Selektor in `frontend/src/shared/library/` (ersetzt „Filter im Core“) |
| RQ-TC2 | Anzahl technischer Einträge je Quelle | P | aus `library_list` abgeleitet (gleicher Modulordner wie der Selektor), kein eigener Command |
| RQ-TC3 | Sessions und `launch_spec` für technische Einträge | Q → P | entschieden 2026-12-08 (PV, O-TC2): kein `launch_spec`, `LAUNCH_NOT_SUPPORTED`, keine Sessions (ADR-0004, ADR-0007) |
| RQ-TC4 | Manuelle Einstufung: wirksame Einstufung, Herkunft, automatische Einstufung im DTO; Command `game`/`technical`/`auto` mit Push; Ablehnung bei `launching`/`running` | P + Q | ADR-0004/0003: `classification_override`, `classificationSource`, `autoClassification`, `game_set_classification(gameId, target)`, danach `library_changed`. Die Ablehnung ist offen beim PV (O-TC5a), bis dahin keine Sperre. Nicht T1 |
| RQ-TC5 | Sessions, Spielzeit und Favorit bleiben bei Umstufung erhalten; Sessions nur bei wirksamer Einstufung „Spiel“ | P | ADR-0004 (Erhalt bei Umstufung), ADR-0007 (Pfad-Index) |

**Beantwortete offene Punkte des CD**
- **O-AW2:** erledigt. ADR-0014 und ADR-0010 beschreiben genau eine aktive manuelle Auswahl je Typ (Unique-Index); die Formulierung „gleichrangig, neueste gewinnt“ ist entfernt.
- **O-11:** ja, ohne Foreground-Umgehung, auf Nutzeraktion (ADR-0007).
- **O-13:** ja, nur Ordner (ADR-0011).
- **O-AW1:** Staging umsetzen (ADR-0010).
- Keine der RQ ist eine reine Produktfrage. Offen bleibt O-12 (Details „Lokales Spiel hinzufügen“), CD + Architect.

## Abhängigkeiten zum Creative Director
- ADR-0008: Druck/Halten ist abgeglichen.
- ADR-0009: Titelleiste ist nativ (Entscheidung B). Der CD legt fest, welches Theme die native Leiste zeigt (fest dunkel, Systemthema oder App-Thema; technisch per `set_theme`). `titlebar.md` (Variante A/B) ist für den MVP gegenstandslos.
- ADR-0004 (Entscheidung C): Zähler, Leerzustände und Suchhinweise rechnet der gemeinsame Selektor aus `library_list` (RQ-TC1/TC2 erledigt). O-TC1–O-TC4 und RQ-TC3 entschieden 2026-12-08 (ADR-0004). RQ-TC4/RQ-TC5 übernommen; O-TC5 offen beim PV. Neu für den CD: Detailansicht technischer Einträge ohne Spielen-Button, Korrektur der Einstufung (Ort, Texte, Kennzeichnung „manuell“), Anzeige vorhandener Spielzeit bei nachträglich technischen Einträgen, Text für `LAUNCH_NOT_SUPPORTED`.
- ADR-0010/0014: Desktop-Dialog „Artwork ändern“ mit eigener Datei und SteamGridDB, Zuordnung bestätigen bzw. korrigieren, Vorschau mit Paging, Autor anzeigen, „Auswahl entfernen“, Fehlerzustände des Providers; Einstellungen mit Opt-in, Key und Datenschutzhinweis. Keine Verwaltung im Fullscreen.
- ADR-0004: Leerzustände, weil die Spielzeit beim Erststart leer ist.
- ADR-0007/0003: Sprachkatalog für alle Fehlercodes, inklusive `SCAN_TIMEOUT` und `PROVIDER_*`.
