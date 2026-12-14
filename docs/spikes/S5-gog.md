# S5: GOG Galaxy (ADR-0013 #20–#23)

**Rolle:** Core Developer · **Stand:** 2026-12-14 · **Status:** abgeschlossen mit dokumentierten Einschränkungen (n = 1 Spiel)
**Umgebung:** Windows 11, GOG Galaxy 2.1.13.83 unter `C:\Program Files\GOG Galaxy`, ein installiertes Spiel (`Spells & Secrets`, gameID `1377413834`, Unity, in einer eigenen Bibliothek auf einem zweiten Laufwerk), GOG-Konto mit 31 Spielen.
**Fixtures:** `crates/ichi-core/tests/fixtures/gog/` (anonymisiert), geprüft durch `crates/ichi-core/tests/gog_fixtures.rs`.
**Vorgehen:** nur lesend. Registry per `reg query`; Prozesse jede Sekunde per `Get-Process`, gefiltert auf den Spielordner und den Galaxy-Ordner (nichts anderes protokolliert); `galaxy-2.0.db` nur über eine temporäre Kopie, die direkt nach dem Lesen gelöscht wurde; Konto in einem separaten Browserprofil, Anmeldung durch den PO. Kein Prozess wurde von ICHI-Seite beendet.

## Ergebnis auf einen Blick

| # | Teil | Entscheidung |
|---|---|---|
| 20 | Lokale Erkennung über die Registry | **tragfähig** |
| 21 | Start über GOG Galaxy | **tragfähig über den Galaxy-Aufruf** `GalaxyClient.exe /command=runGame …`; **nicht** über `goggalaxy://` |
| 22 | Spielzeit aus `galaxy-2.0.db` | **tragfähig, optional**, mit strengem Zeilenfilter |
| 23 | Konto per `WebSession` | **tragfähig**, Login muss auf `www.gog.com` beginnen |

## #20 Lokale Erkennung

Befunde (`registry.json`):
- Pro installiertem Spiel ein Schlüssel `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id>` (32-Bit-Ansicht). Schlüsselname = `gameID` = `productID`, nur Ziffern. **`external_id` = `gameID`**; dieselbe ID steht als `gameId`/`rootGameId` in `goggame-<id>.info` im Spielordner und als Produkt-`id` im Konto (#23).
- `path` ist der Installationsordner. Er liegt **nicht** zwingend unter `DefaultPackPath` (hier anderes Laufwerk); maßgeblich ist nur `path`.
- `exe` (absolut, unter `path`), `exeFile`, `workingDir` (unter `path`), `launchCommand` = `exe` + Leerzeichen + `launchParam`. `launchParam` ist vorhanden, aber **leer**; `dependsOn`, `supportLink`, `DLC` ebenso leer vorhanden.
- `goggame-<id>.info`: JSON mit `playTasks`; genau ein `isPrimary`-Task vom Typ `FileTask`, Pfad relativ zu `path` und gleich `exe`.
- **Deinstallation (indirekt):** Vor der Galaxy-Installation war auf demselben Rechner ein früher entferntes GOG-Spiel sichtbar als leerer Schlüssel `Games`, leerer Ordner `C:\GOG Games` und ein Rest unter `Dependencies`. Ein deinstalliertes Spiel hat also **keinen** Unterschlüssel mehr. Live beobachtet wurde eine Deinstallation nicht.

Folgerungen für den Adapter:
- Listing je Unterschlüssel mit Ziffern-ID; Titel `gameName`; `install_path` = `path`; `launch_exe` wird **nicht** gespeichert bzw. nie gestartet (Launcher-Vorgabe).
- Zustand: Schlüssel vorhanden und `path` ist ein Ordner → `installed`; Schlüssel vorhanden, Ordner fehlt → `missing`; Schlüssel fehlt bei lesbarem `Games` → Abwesenheit belegt → `removed` (ADR-0004).
- Pfadprüfung nach ADR-0007 für GOG: absoluter Pfad, kein `..`, existierender Ordner.

## #21 Start

Gemessen (Prozessbeobachtung, 1-s-Takt):

| Aufruf | Galaxy | Ergebnis |
|---|---|---|
| `goggalaxy://openGameView/<id>` | läuft | kurzlebige zweite `GalaxyClient`-Instanz übergibt an die laufende; nur Spielansicht, **kein Start** (15 s) |
| `goggalaxy://runGame/<id>` | läuft | **kein Start** in 60 s |
| `GalaxyClient.exe /command=runGame /gameId=<id> "/path=<path>"` | läuft (warm) | Spielprozess nach **3 s** |
| derselbe Aufruf | beendet (kalt, Galaxy angemeldet) | Galaxy startet, Spielprozess nach **8 s** |

- Der Spielprozess `<path>\Spells & Secrets.exe` (mit Hauptfenster) und `UnityCrashHandler32.exe` liegen beide **unter `path`**; beide enden gemeinsam mit dem Spiel. Der bestehende Pfad-Index (ADR-0007) erkennt das Spiel damit ohne Änderung; `process_hints` braucht keinen Eintrag.
- **Fehlender Launcher:** Ohne Galaxy fehlen `HKLM\…\GOG.com\GalaxyClient` und die Protokoll-Registrierung `goggalaxy` (vor der Installation beobachtet). Der Adapter erkennt das ohne Startversuch → `LAUNCHER_NOT_FOUND`. Spiele können per Offline-Installer auch ohne Galaxy im Schlüssel `Games` stehen; sie sind dann sichtbar, aber nicht startbar.
- Der Galaxy-Aufruf ist von ADR-0011 bereits gedeckt („Aufruf der Launcher-Exe von … GOG Galaxy, feste Exe aus Adapterdaten, festes Argumentmuster“).

Entscheidung: **Start nur über `GalaxyClient.exe`** aus `GalaxyClient\paths\client` + `clientExecutable` (Dateiname muss `GalaxyClient.exe` sein, Datei muss existieren), Argumente fest `/command=runGame`, `/gameId=<Ziffern>`, `/path=<geprüfter install_path>`, detached, ohne Handle (ADR-0001). `goggalaxy://` nur als Erkennungsmerkmal, nicht als Startweg.

## #22 Spielzeit (optional)

Befunde (`galaxy-db.json`; Kopie von `galaxy-2.0.db` + WAL bei laufendem Galaxy problemlos lesbar, sofort gelöscht):
- `GameTimes(userId, releaseKey, minutesInGame)` und `LastPlayedDates(userId, gameReleaseKey, lastPlayedDate)`; Schlüssel `gog_<gameID>`.
- Nach einer Sitzung von etwa 84 s: `minutesInGame = 1`; `lastPlayedDate` = Sitzungsende in UTC ohne Zonenangabe (`YYYY-MM-DD HH:MM:SS`).
- Die DB enthält **Zeilen anderer Plattformen** aus Galaxys eigenen Integrationen (`steam_`, `epic_`, `psn_`, `xboxone_`, `origin_`, `uplay_`), in `GameTimes` sogar mehr als GOG-Zeilen.
- `userId` ist die GOG-Kontokennung.

Entscheidung: **optional tragfähig.** Nur Zeilen mit Präfix `gog_` lesen, nie andere Plattformen (auch nicht als Ersatz für Steam/Epic); `userId` nie speichern oder protokollieren; nur `GameTimes` und `LastPlayedDates`, keine Konto-, Token- oder Verbindungstabellen (`Users`, `ExternalAccounts`, `PlatformConnections`, `ProductAuthorizations`). Gibt es für ein Spiel Zeilen mehrerer `userId`s, wird keine Plattform-Spielzeit übernommen (ICHI-Spielzeit gilt). Ziel: `platform_playtime` mit `source = 'local_file'` und `platform_last_played_at` (Spielzeit-Grundsatz, ADR-0004).

## #23 Konto (`WebSession`)

Befunde (`web.json`):
- Ohne Sitzung leitet `embed.gog.com/user/data/games` auf eine HTML-Seite `https://embed.gog.com/en/##openlogin` um; **kein** Fehlerstatus, kein JSON.
- Der Login-Dialog auf `embed.gog.com` (`##openlogin`) scheitert bei GOG mit `redirect_uri_mismatch`. Nach der Anmeldung auf **`www.gog.com`** gilt die Sitzung auch für `embed.gog.com`.
- `user/data/games` → `{"owned": [<IDs als Zahlen>]}`: 54 IDs, darunter Nicht-Spiele (23 IDs ohne Eintrag in der Spieleliste).
- `account/getFilteredProducts?mediaType=1&page=<n>` → Spieleliste mit Seiten (`totalPages`, `productsPerPage` = 100), je Produkt `id`, `title`, `image` (protokollrelativ, ohne Größe), `isGame`, `isHidden`, `isGalaxyCompatible`, `worksOn`, `dlcCount`. Alle 31 Spiele sind in `owned` enthalten. `mediaType=2` (Filme): 0.

Entscheidung: **tragfähig.** Login-Fenster beginnt auf `www.gog.com` (Navigations-Allowlist `www.gog.com`, `login.gog.com`, `embed.gog.com`); Bibliothek aus `getFilteredProducts` mit allen Seiten, `owned` nur zur Kontrolle. Endet ein Abruf auf einer HTML-Seite bzw. auf `##openlogin` statt JSON, ist das `AUTH_EXPIRED`. Keine fremden Client-IDs oder Secrets nötig (P2).

## Umsetzung (2026-12-14)

Schritte 1–3 der Empfehlung sind umgesetzt (`crates/ichi-core/src/adapters/gog`, Tests `tests/gog_adapter.rs`):
- `Platform::Gog`, `PlatformDto`/`SourcePlatform` `gog`, eigene Quelle in `sources::SUPPORTED` mit eigenem Scan-Worker; Hinzufügen, Ein-/Ausschalten, Ordnerwahl und Rescan über die bestehende Quellenverwaltung, unabhängig von Steam und Epic.
- Der Adapter liest nur `gameID`, `gameName`, `path` und `exe`. `exe` dient nur dem Session-Index (nur wenn unter `path`) und wird nie gestartet. `workingDir` und `launchParam` werden nicht übernommen: Den Start übernimmt Galaxy.
- Quelle verfügbar = Galaxy gefunden (`root_override` mit `GalaxyClient.exe`, sonst `GalaxyClient\paths\client`). Ohne Galaxy ist der Adapter `not_installed` und liest keine Spiele; per Offline-Installer installierte GOG-Spiele erscheinen dann nicht (pragmatische Entscheidung, weil sie ohne Galaxy nicht startbar wären).
- Start als `LaunchSpec::Galaxy` über `Launcher::open_program`; der Galaxy-Pfad wird beim Start bestimmt, ein gesetzter Galaxy-Ordner wird nie durch die Registry ersetzt.
- Spielzeit #22 umgesetzt (2026-12-14, `adapters/gog/playtime.rs`, Tests `tests/gog_playtime.rs`):
  - Beim Scan einer aktiven GOG-Quelle wird `%ProgramData%\GOG.com\Galaxy\storage\galaxy-2.0.db` samt WAL in einen frischen Ordner unter dem System-Temp-Ordner kopiert und dort gelesen; der Ordner wird auf jedem Weg (auch bei Fehlern) gelöscht. Galaxys Dateien werden nie geöffnet oder verändert. Abweichung von ADR-0013 #22 (`app_cache_dir`): Adapter kennen keine App-Pfade; die Kopie lebt nur für die Dauer des Lesens.
  - Nur `GameTimes`/`LastPlayedDates` mit `gog_<Ziffern>`; andere Plattformen (Steam, Epic, PSN, Xbox, Ubisoft, Origin) werden nie selektiert. Die `userId` verlässt SQLite nicht: Die Abfrage zählt nur verschiedene Benutzer je Spiel; bei mehr als einem gilt ICHIs eigene Spielzeit.
  - Ergebnis: `platform_playtime` mit `source = 'local_file'` (explizite 0 zählt) und `platform_last_played_at` des Listings, nur für Spiele desselben Scans. ICHI-Sessions bleiben unverändert und gelten nach dem Spielzeit-Grundsatz nur ohne Plattformwert.
  - Fehlende, gesperrte, zu große (> 512 MB) oder anders aufgebaute Datenbank: keine GOG-Spielzeit, Log nur mit Grund (ohne Pfad); Bibliothek, Scan und Start sind davon unabhängig.

**Konto-Connector #23 (2026-12-14, `crates/ichi-core/src/gog_account.rs`):**
- `WebSession` im bestehenden isolierten Login-Fenster; Start `https://www.gog.com/##openlogin`, Navigation nur `www.gog.com`, `login.gog.com`, `embed.gog.com`, `gog.com`. Übernommen werden nur Cookies für `embed.gog.com/account/getFilteredProducts` (Domain `embed.gog.com` oder `.gog.com`, passender Pfad), gespeichert im bestehenden `SecretStore`.
- Bibliothek nur aus `getFilteredProducts?mediaType=1`, alle Seiten (höchstens 100), nur lesend; `owned` wird nicht abgerufen. Produkt-ID = lokale `gameID`, daher kein Duplikat neben dem installierten Spiel; reine Kontospiele erscheinen als nicht installiert, solange das Konto aktiv ist. `isGame = false` wird übersprungen, ausgeblendete GOG-Spiele bleiben im Besitz.
- Keine `userId`, keine E-Mail, kein Profilname: Der Connector liest keine Profil-Endpunkte, das Konto hat kein Label.
- Abgelaufene Sitzung: 3xx (die Login-Umleitung aus S5; Weiterleitungen werden nie verfolgt), 401/403 oder ein HTML-Körper ergeben `AUTH_EXPIRED`, nie eine leere Bibliothek; andere unerwartete Formen `ACCOUNT_FORMAT_CHANGED`. Ein Abbruch liefert nie einen Teilstand.
- Konto und lokaler GOG-Adapter sind getrennt schaltbar (wie Steam/Epic, ADR-0016).
- **[A], beim ersten echten Login zu bestätigen:** Abschlussseite `www.gog.com/on_login_success` (auch mit Sprachpräfix) und kein eingebettetes Captcha (`challenge_domain` leer). S5 hat beides nicht aufgezeichnet.

## Adapterempfehlung (Reihenfolge)

1. `Platform::Gog` mit `PlatformDto`, Eintrag in `sources::SUPPORTED`; die DB nimmt `gog` seit Migration 0008 (K13) an.
2. Lokaler Adapter nach #20 (Registry nur lesend, 32-Bit-Ansicht), Zustände `installed`/`missing`/`removed`, Erkennung des Launchers über `GalaxyClient\paths\client`, `detect_at` für einen manuell gewählten Galaxy-Ordner.
3. Startweg nach #21 als neue `LaunchSpec`-Variante „Launcher-Exe mit festen Argumenten“ (ADR-0011 bereits freigegeben), Pfadprüfung für GOG in `launch::prepare` und `sessions::path_ok`.
4. Optional #22 (Spielzeit) als eigener Schritt.
5. Konto-Connector nach #23 auf dem `WebSession`-Rahmen von Epic.

## Einschränkungen und offene Nachweise

- **Nur ein Spiel gemessen** (Ziel waren mindestens zwei): kein nicht-leeres `launchParam`, kein abweichendes `workingDir`, kein DLC, keine Mehrfach-`playTasks`.
- Deinstallation nur indirekt belegt (Reste vor der Galaxy-Installation), nicht live beobachtet.
- Kaltstart nur mit angemeldetem Galaxy; Kaltstart mit Login-Aufforderung, der 90-s-Timeout und ein Spiel mit eigenem Launcher-Zwischenprozess sind nicht gemessen.
- Die Galaxy-Kommandozeile ist von GOG nicht dokumentiert; sie kann sich mit Galaxy-Updates ändern. Abnahme mit der Adapter-Aufgabe (wie ADR-0007 Kriterium 1).
- #23 im Chromium-Browserprofil geprüft, nicht im WebView2-Login-Fenster von ICHI; Rundung von `minutesInGame` unbekannt.
