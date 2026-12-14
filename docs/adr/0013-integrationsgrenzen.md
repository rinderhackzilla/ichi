# ADR-0013: Rechtliche und technische Integrationsgrenzen

- Status: **Accepted** (2026-12-08). **Neu gefasst 2026-12-10** nach der PO-Vorgabe „hybrides Modell, privates PoC“ (E7 neu). Die neuen Teile sind **Accepted 2026-12-10** mit den PO-Entscheidungen P1–P6 und der Launcher-Vorgabe (README). Das ist **keine** rechtliche Bewertung durch den Architect.
- Bezug: E2, E3, E5, E6 (präzisiert), E7 (neu 2026-12-10); ADR-0006, ADR-0007, ADR-0010, ADR-0011, ADR-0014, ADR-0015
- Präzisiert 2026-12-08 (Spike S4, ohne Änderung der Freigaben): #3 Felder nachgewiesen, `LastOwner` ausdrücklich ausgeschlossen; #6 `assetcache.vdf` nicht ausgewertet.
- Geändert 2026-12-10: R1/R2 und Release-Gate entfallen (keine Auslieferung). Konto-Quellen (Teil B) aufgenommen. „Steam Web API“ und „inoffizielle Authentifizierung“ sind nicht mehr pauschal ausgeschlossen; es gilt die Regel zu fremden Zugangsdaten.

## Kontext
**E7 neu (PO-Vorgabe 2026-12-10):** ICHI ist ein privates PoC, das dauerhaft nicht veröffentlicht wird. Lokale Integration ohne Konto und optionale Kontoanbindung je Plattform sind beide Ziel. Es gelten:
- keine DRM-Umgehung
- **eigene** Zugangsdaten des Nutzers sind erlaubt: Keys, OAuth, Browser-Login, Cookies, Tokens
- **keine** fremden Zugangsdaten oder Secrets als ICHI-Zugangsdaten
- **keine** Übertragung persönlicher Zugangsdaten an fremde Dienste; Zugangsdaten gehen nur an die Plattform, die sie ausgestellt hat
- offizielle APIs **und** undokumentierte Endpunkte bzw. Formate sind zulässig; jede genutzte Quelle steht in diesem Katalog
- Lizenzbedingungen übernommenen Community-Codes werden beachtet (ADR-0015)
- nur lesen: nie in Launcher-Dateien schreiben, keine schreibenden Endpunkte
- öffentliche Kennungen der Plattform-Website in der eigenen Browser-Session sind zulässig, Client-Secrets und Launcher-Clients nicht (P2)
- **Launcher-Vorgabe (PO 2026-12-10):** Alle Plattformspiele starten über ihren ursprünglichen Launcher. Keine direkten Exe-Aufrufe, auch nicht bei DRM-freien GOG-Spielen.

Die frühere Fassung (2026-12-08) war konservativ: keine Zugangsdaten außer dem SteamGridDB-Key, R1/R2 je Quelle, Release-Gate. Sie ist durch diese Fassung ersetzt.

## Einstufung und Freigabe
- **D** dokumentiert; **U-L** undokumentiert, nutzerlokal; **U-R** undokumentiert, remote.
- **Auth:** `ApiKey`, `OpenId`, `OAuthOwnClient`, `WebSession`, `None` (ADR-0015).
- **Freigabe:** Es gibt nur noch eine Stufe, die Nutzung im privaten PoC. Bisherige R1-Vermerke gelten als diese Freigabe. **R2 entfällt**, weil kein Build an Dritte geht.
- Neue Quellen der Klassen D, U-L und U-R mit eigener Auth sind durch die Vorgabe vom 2026-12-10 grundsätzlich zulässig. Vor der Umsetzung braucht jede Quelle einen Spike, der die [A]-Angaben prüft. Grenzfälle stehen als P-Punkte im README.
- **Keine Auslieferung:** Soll ICHI je an Dritte gehen, braucht das ein neues ADR mit Prüfung von Nutzungsbedingungen, Lizenzen und Datenschutz.

## Teil A: Lokale Quellen (ohne Konto)

| # | Quelle | Einstufung | Zugriff / Felder | Ausgeschlossen | Vermerk |
|---|---|---|---|---|---|
| 1 | Steam Registry `HKCU\Software\Valve\Steam` → `SteamPath` | U-L | lesen; `SteamPath`; `ActiveProcess\ActiveUser` (nur zur Wahl des `userdata`-Ordners für #4) | Schreiben; alle anderen Werte | freigegeben (R1 2026-12-08; `ActiveUser` P4 2026-12-10) |
| 2 | `steamapps/libraryfolders.vdf` | U-L | lesen; nur Pfade | Schreiben | freigegeben (R1 2026-12-08) |
| 3 | `steamapps/appmanifest_<appid>.acf` | U-L | lesen; appid, name, installdir, StateFlags, `LastPlayed` (S4) | Schreiben; `LastOwner` und alle übrigen Felder (ADR-0006) | freigegeben (R1 2026-12-08) |
| 4 | `userdata/<id>/config/localconfig.vdf` | U-L, enthält weitere persönliche Daten [A] | lesen; ausschließlich je appid `Playtime` und `LastPlayed` des aktiven Nutzers | alle übrigen Felder: weder übernommen noch gespeichert noch geloggt. Die Konto-ID aus #1 (`ActiveUser`) bzw. der Ordnername `<id>` wird nur zur Ordnerwahl genutzt: nie gespeichert, nie geloggt, nie über IPC übertragen | **freigegeben 2026-12-10 (P4)**, nur Spielzeit und zuletzt gespielt |
| 5 | `config/loginusers.vdf` | U-L, Konto- und Anzeigenamen | – | jeder Zugriff | ausgeschlossen (nicht nötig: Konto-ID kommt aus #18) |
| 6 | `appcache/librarycache/` | U-L; Bilder Dritter | lesen; Kopie und Thumb im ICHI-Cache (ADR-0010) | Schreiben, Weitergabe; binäre `assetcache.vdf` | freigegeben (R1 2026-12-08) |
| 7 | Steam-CDN-Bilder | U-R, öffentlich | lesen; Bilder zu bekannten appids als automatische Artwork-Quelle (ADR-0010), **nur über den Steam-Connector bei verbundenem Konto** (PO M4) | Massenabrufe; Abruf durch den Adapter oder ohne Konto | **freigegeben 2026-12-10 (P3, M4)** |
| 8 | `steam://rungameid/<appid>` | D (teilweise) | nur `rungameid` | andere Steam-URI-Befehle | freigegeben (R1 2026-12-08) |
| 9 | Epic: Legacy-Manifeste in `%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\*.item`; [Launcher Preview](https://www.epicgames.com/help/c-32735058/c-Trending_0/what-is-the-epic-games-launcher-early-preview-a12104725): `installations.jsonl` im Registry-Pfad `HKCU\Software\Epic Games\EpicGamesLauncher\AppDataPath` | U-L [A] | Legacy: AppName, CatalogNamespace, CatalogItemId, DisplayName, InstallLocation, LaunchExecutable. Preview: Kopfversion, Eintragsanzahl, Installations-ID, Abschlussstatus, Plattform, Namespace, Item-ID, Artifact-ID, Installationsordner und Startdatei | Schreiben, andere Felder oder Dateien | Legacy freigegeben; Preview-Format am lokalen Launcher verifiziert |
| 10 | Epic-Launch-URI `com.epicgames.launcher://apps/…?action=launch` | U-L [A] | nur `action=launch` | andere Aktionen | freigegeben (R1 2026-12-08) |
| 11 | Epic `LauncherInstalled.dat` | U-L [A] | – | redundant zu #9 | entfällt |
| 12 | Token-, Cookie- und Anmeldedatenspeicher **anderer Programme** (Launcher, Browser, Legendary, Heroic, Playnite, Steam `ssfn*`) | U-L, Zugangsdaten | – | **jeder Zugriff** | ausgeschlossen (E7 neu: nicht die eigenen Zugangsdaten von ICHI) |
| 13 | Lokale Exe (vom Nutzer gewählt) | D (Windows-API) | Start als Nutzer, detached | Erhöhung der Rechte | keine Prüfung nötig |
| 14 | Windows-Prozessliste | D | lesen; nur zugeordnete Prozesse führen zu Daten (ADR-0007) | Speichern oder Loggen nicht zugeordneter Prozesse | keine Prüfung nötig |
| 16 | Artwork-Dateien des Nutzers (D1) | lokal | lesen, kopieren (ADR-0010) | – | keine Prüfung nötig |
| 20 | GOG: Registry `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id>` [A] | U-L | lesen; gameID, gameName, path, exe, workingDir, launchParam [A] | Schreiben | zulässig (Vorgabe 2026-12-10); Spike |
| 21 | GOG: Start | – | nur über GOG Galaxy (URI `goggalaxy://` bzw. Galaxy-Aufruf mit Spiel-ID [A]) | **direkter Exe-Start** (Launcher-Vorgabe 2026-12-10) | zulässig; Weg im Spike. Ohne Galaxy ist das Spiel nicht startbar (`LAUNCHER_NOT_FOUND`) |
| 22 | GOG Galaxy 2.0 `galaxy-2.0.db` (SQLite) [A] | U-L | nur lesend über eine Kopie in `app_cache_dir`, die direkt nach dem Lesen gelöscht wird (sie enthält Daten anderer Plattformen); nur GOG-Zeilen: Spielzeit, zuletzt gespielt [A] | Zeilen anderer Plattformen, Tabellen mit Konto- oder Token-Daten | zulässig, optional nach #23 |
| 30 | Ubisoft: Registry `HKLM\SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs\<id>` → `InstallDir` [A] | U-L | lesen | Schreiben, Launcher-Cache-Dateien mit Kontobezug | zulässig; Spike |
| 31 | Ubisoft-Start `uplay://launch/<id>/0` [A] | U-L | nur `launch` | andere Aktionen | zulässig; Spike |
| 40 | Battle.net: `%ProgramData%\Battle.net\Agent\product.db` (Protobuf) bzw. Uninstall-Registry [A] | U-L | lesen; Produktcode, Installationspfad | Schreiben | zulässig; Spike |
| 41 | Battle.net-Start: `Battle.net.exe --exec="launch <code>"` [A] | U-L | nur `launch` | andere Befehle | zulässig; Spike. Es gibt keine dokumentierte Start-URI [A] |
| 50 | EA app: installierte Spiele (Registry bzw. `installerdata.xml`, Daten unter `%ProgramData%\EA Desktop`) [A] | U-L | lesen; Offer-ID, Titel, Pfad | Schreiben, verschlüsselte Konto-Caches | zulässig; Spike (Format wechselt häufig [A]) |
| 51 | EA-Start `origin2://game/launch?offerIds=<id>` [A] | U-L | nur `launch` | andere Aktionen | zulässig; Spike |

## Teil B: Konto-Quellen (online, optional je Plattform)

| # | Quelle | Einstufung / Auth | Daten | Ausgeschlossen | Vermerk |
|---|---|---|---|---|---|
| 15 | SteamGridDB API v2 (Artwork-Provider, ADR-0014) | D / `ApiKey` des Nutzers | Suche, Assets | Upload, Löschen, Mehrfach-ID-Abfragen; automatische Ergänzung (nicht im MVP) | freigegeben 2026-12-08. **R2-Klärung entfällt.** Der Key ist kein Sonderfall mehr, sondern regulär nach E7 neu |
| 17 | Steam Web API (`api.steampowered.com`): `IPlayerService/GetOwnedGames`, `ISteamUserStats/GetPlayerAchievements`, `GetSchemaForGame`, `IPlayerService/GetRecentlyPlayedGames`, `ISteamUser/GetPlayerSummaries` (nur `personaname`, RQ-AC1) | **D** / `ApiKey` (eigener Key des Nutzers) + SteamID | Bibliothek inklusive nicht installierter Spiele, Spielzeit gesamt, `rtime_last_played`, Erfolge mit Freischaltzeit, Erfolgsdefinitionen | schreibende Interfaces; Daten fremder Konten | zulässig. [A]: Liefert die API bei privatem Profil mit eigenem Key Daten? Im Spike prüfen; sonst muss der Nutzer „Spieldetails“ freigeben |
| 18 | Steam OpenID (`steamcommunity.com/openid`) | **D** / `OpenId` | nur SteamID64 | – | zulässig. Alternative: SteamID bzw. Profil-URL von Hand eingeben |
| 19 | Steam Store `store.steampowered.com/api/appdetails` | U-R, ohne Auth | Metadaten (Beschreibung, Genres, Erscheinungsdatum), **nur über den Steam-Connector bei verbundenem Konto** (PO M4) | Massenabrufe; Abruf ohne Konto | zulässig, gedrosselt |
| 23 | GOG Web (`embed.gog.com/user/data/games`, `…/account/getFilteredProducts`) [A] | U-R / `WebSession` | Bibliothek inklusive nicht installierter Spiele, Titel, Bilder | Bestellungen, Wunschliste, Freunde | zulässig; Spike. Keine Fremd-Client-Daten nötig [A] |
| 24 | GOG Galaxy-APIs (z. B. `gameplay.gog.com` für Erfolge und Spielzeit) | U-R / Token des **Galaxy-Clients** | – | **ausgeschlossen**: braucht Client-ID und -Secret von GOG Galaxy (fremde Zugangsdaten) [A] | Ersatz: #22 lokal |
| 25 | Epic Web: Bestellhistorie (`accounts.epicgames.com/account/v2/payment/ajaxGetOrderHistory`) | U-R / `WebSession` | gekaufte bzw. geschenkte Titel mit Namespace und ggf. Offer-ID | Zahlungsdaten (nicht übernehmen) | zulässig; Host und Pagination im Live-Test des früheren Epic-Connectors bestätigt. Zuordnung zu #9 über Namespace. Epic-Anmeldung im Auth-Fenster, [hCaptcha](https://www.epicgames.com/help/c-36624475/a15422130) nur in eingebetteten Frames. |
| 26 | Epic Launcher-APIs (Library-Service, Spielzeit, Erfolge) | U-R / OAuth mit dem **Launcher-Client** | – | **ausgeschlossen** (fremde Client-ID und -Secret, wie in Legendary bzw. Heroic) | Epic-Spielzeit nur aus ICHI-Sessions |
| 27 | Epic Games Services (EOS) mit eigenem Client | D / `OAuthOwnClient` | nur Profil, Freunde, Präsenz; **keine Bibliothek** [A] | – | ohne Nutzen für die Bibliothek; nicht geplant |
| 32 | Ubisoft Web-Services (`public-ubiservices.ubi.com`) [A] | U-R / `WebSession` **plus** `Ubi-AppId` der Ubisoft-Website | Bibliothek, Spielzeit, Erfolge [A] | Client-Secrets, Launcher-Client-Daten | **zulässig (P2, 2026-12-10)**; Spike |
| 42 | Battle.net Account (`account.battle.net`, Spieleliste) [A] | U-R / `WebSession` | Bibliothek | Zahlungs- und Sicherheitsseiten | zulässig; Spike |
| 43 | Blizzard Game Data/Profile APIs (`develop.battle.net`) | **D** / `OAuthOwnClient` (vom Nutzer registriert) | spielbezogene Profile (z. B. Erfolge in einzelnen Spielen) | – | zulässig, nachrangig; keine Bibliothek, keine Spielzeit |
| 52 | EA Service-Aggregation (GraphQL, `service-aggregation-layer.juno.ea.com`) [A] | U-R / Token aus Web-Login mit der **Client-ID der EA-Website** | Bibliothek, Spielzeit, Erfolge [A] | Client-Secrets, EA-app-Client | **zulässig (P2, 2026-12-10)**; Spike |

## Generell ausgeschlossen (E7 neu)
- DRM-Umgehung
- Start eines Plattformspiels am Launcher vorbei, auch bei DRM-freien GOG-Spielen (Launcher-Vorgabe 2026-12-10, ADR-0007)
- fremde Client-IDs, Client-Secrets, App-Keys oder Signaturschlüssel als ICHI-Zugangsdaten; zulässig sind nur öffentliche Website-Kennungen nach P2
- Lesen von Token-, Cookie- oder Passwortspeichern anderer Programme (#12)
- Übertragung von Zugangsdaten oder Kontodaten an andere Hosts als die der ausstellenden Plattform
- Passworteingabe in ICHI-eigener UI, Skript-Injektion in Login-Seiten
- schreibende Endpunkte; jedes Schreiben in Launcher-Dateien oder -Registry
- Injektion in Spielprozesse, Overlay im Spiel
- binäre `appinfo.vdf` (nicht nötig, Metadaten kommen aus #17 bzw. #19)

## Konsequenzen
- Spielzeit: Steam über #17 oder lokal #4, GOG über #22, Ubisoft #32 und EA #52. Epic, Battle.net und lokale Spiele nur aus ICHI-Sessions.
- Bibliothek inklusive nicht installierter Spiele: Steam #17, GOG #23, Epic #25, Battle.net #42, Ubisoft #32, EA #52. Sie werden angezeigt (P1, E2 neu).
- Fixtures: anonymisierte echte Dateien und Antworten sind erlaubt. Konto-IDs, Namen, Cookies und Tokens werden vor dem Einchecken entfernt.
- ADR-0006 „Freigabe-Gate R1/R2“ und der geplante CI-Check entfallen.

## Offene Punkte (PO)
Keine. P1–P6 entschieden 2026-12-10. Erledigt bzw. gegenstandslos: R2 je Quelle; R1-Vermerk für SteamGridDB (der Key ist nach E7 neu regulär).
