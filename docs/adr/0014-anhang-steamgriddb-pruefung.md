# Anhang zu ADR-0014: Vor-Integrations-Prüfung SteamGridDB

- Stand und Abrufdatum aller Quellen: **2026-12-08**
- Prüfer: Architect
- Methode: nur öffentliche, nicht authentifizierte Abrufe offizieller Quellen. **Keine** Requests mit API-Key, keine Registrierung.
- Kennzeichnung: **[V]** verifiziert an der genannten Quelle; **[A]** nicht verifiziert, bleibt offener Abnahmepunkt; **[S]** Sekundärquelle, nicht offiziell.

## Quellen

| Kürzel | URL | Inhalt |
|---|---|---|
| Q1 | https://www.steamgriddb.com/api/v2 | offizielle API-Dokumentationsseite (Redoc), bindet Q2 ein |
| Q2 | https://www.steamgriddb.com/static/openapi.yml | offizielle OpenAPI-3.1-Spezifikation, `info.version: 2.10.0` |
| Q3 | https://www.steamgriddb.com/terms | „SteamGridDB, LLC Terms of Use“, Stand „Effective as of 2019-07-31“. Die Seite wird per JavaScript gerendert; der Text wurde aus dem offiziellen Seitenskript derselben Domain gelesen (`/static/assets/…`, Chunk 4083). |
| Q4 | https://www.steamgriddb.com/privacy | „Privacy Policy of SteamGridDB, LLC“ (gelesen wie Q3, Chunk 6856) |
| Q5 | https://www.steamgriddb.com/faq | FAQ (gelesen wie Q3, Chunk 8623): kein API-Bezug gefunden |
| S1 | https://bitbucket.org/jasondavidcarr/launchbox/issues/7454/scrape-from-steamgriddb | LaunchBox-Issue, **Sekundärquelle** |
| S2 | https://github.com/sonic2kk/steamtinkerlaunch/wiki/SteamGridDB | Wiki eines Drittprojekts, **Sekundärquelle** |

## Ergebnis je Prüfpunkt

| # | Punkt | Ergebnis | Status | Quelle |
|---|---|---|---|---|
| P1 | Basis-URL | `https://www.steamgriddb.com/api/v2` | **[V]** | Q2 (`servers`, `info.description` „Base URL“) |
| P2 | Authentifizierung | HTTP Bearer: `Authorization: Bearer <token>`. Den Key erzeugt der Nutzer in seinen Profileinstellungen (`/profile/preferences`). Fehlender oder ungültiger Token → `401` mit `{success:false, errors:[…]}`. | **[V]** | Q2 (`components.securitySchemes`, `responses.UnauthorizedError`) |
| P3 | Spiel per Steam-appid | `GET /games/{platform}/{platformId}` mit `platform=steam`. `platform` aus dem Enum `steam, origin, egs, bnet, uplay, flashpoint, eshop`. Antwort `Game{id, name, types[], verified}`; `404`, wenn nicht gefunden. | **[V]** | Q2 (`/games/{platform}/{platformId}`, `Platforms`) |
| P3a | Spiel per Epic-ID | Plattformwert `egs` existiert. **Welche Epic-Kennung** erwartet wird (AppName, CatalogItemId, Namespace), ist nicht dokumentiert. | **[A]** | Q2 (nur Enum) |
| P4 | Titelsuche | `GET /search/autocomplete/{term}`; erfordert API-Key; Antwort `Games{success, data: Game[]}` | **[V]** | Q2 (`/search/autocomplete/{term}`) |
| P5 | Grids / Heroes / Logos / Icons | `GET /grids/game/{gameId}`, `/heroes/game/{gameId}`, `/logos/game/{gameId}`, `/icons/game/{gameId}`. Varianten per Plattform-ID: `/{grids\|heroes\|logos\|icons}/{platform}/{id}`, auch mehrere IDs komma-getrennt; dann nur das bestbewertete Asset je Spiel, eventuell HTTP `207`. Es gibt außerdem Upload- und Lösch-Endpunkte (`POST /grids`, `DELETE /grids/{ids}` usw.); **ICHI nutzt sie nicht.** | **[V]** | Q2 (Pfadliste) |
| P6 | Filter | `styles` (Grids: `alternate, blurred, white_logo, material, no_logo`; Heroes: `alternate, blurred, material`; Logos: `official, white, black, custom`; Icons: `official, custom`)<br>`dimensions` (Grids: `460x215, 920x430, 600x900, 342x482, 660x930, 512x512, 1024x1024`; Heroes: `1920x620, 3840x1240, 1600x650`; Icons: Pixelgrößen)<br>`mimes` (Grids/Heroes: png, jpeg, webp; Logos: png, webp; Icons: png, `image/vnd.microsoft.icon`)<br>`types` (`static`, `animated`; Standard `static`)<br>`nsfw`, `humor`, `epilepsy` (`false`/`true`/`any`, jeweils Standard `false`)<br>`oneoftag` | **[V]** | Q2 (`components.schemas` …Param) |
| P7 | Paging | Query `page` (Standard 0) und `limit` (Standard 50, „Values > 50 will be ignored“). Antwort enthält `page`, `total`, `limit`, `data[]`. | **[V]** | Q2 (`LimitParam`, `PageParam`, `Grids`) |
| P8 | Antwortfelder eines Assets | `id`, `score`, `style`, `url` (Vollbild), `thumb` (Vorschau; für Grids beschrieben als „380x178 thumbnail“), `tags[]`, `author{name, steam64, avatar}`. **`width`/`height` sind im Schema nicht enthalten.** ICHI ermittelt die Maße selbst beim Verarbeiten (ADR-0010). | **[V]** (Schema) / **[A]** tatsächliche Felder in echten Antworten | Q2 (`Grid`, `Author`) |
| P9 | Rate-Limits | In der offiziellen Spezifikation **nicht dokumentiert**. Eine Sekundärquelle erwähnt Rate-Limits bei vielen Spielen. | **[A]** | Q2 (nicht vorhanden); S2 [S] |
| P10 | API-Versionierung | Die Spezifikation ist Version 2.10.0. Ein Hinweis auf Abkündigung wurde nicht gefunden. | **[V]** (kein Hinweis) | Q2 |
| P11 | API-spezifische Nutzungsbedingungen | **Keine eigenen API-Bedingungen gefunden.** Die Spezifikation listet Client-Bibliotheken (darunter eine für Tauri) und „Projects using the API“ (u. a. Launcher wie Playnite-Erweiterung, GameHub). Das spricht für eine erwünschte Nutzung durch Dritt-Apps, ist aber keine Rechtszusage. | **[V]** (Befund) / **[A]** (Rechtslage) | Q2 (`info.description`) |
| P12 | Allgemeine Nutzungsbedingungen | Q3 gilt für „Site“ und „Service … accessed via the Site or desktop application“. Relevante Klauseln (Zitate):<br>(a) „access the Service for any reason other than your **personal, non-commercial use** solely as permitted by the normal functionality of the Service“ ist untersagt<br>(b) „make any **automated use** of the Site, the Service or the related systems, or take any action that we deem to impose … an unreasonable or disproportionately large load“ ist untersagt<br>(c) „distribute any part or parts of the Site or the Service without our explicit written permission“ ist untersagt<br>(d) Nutzer-Uploads: Uploader gewähren „each user of the Service“ eine Lizenz „to use, reproduce, distribute, prepare derivative works of, display and perform such Content **to the extent permitted by the Service** and under these Terms of Use“ | **[V]** (Wortlaut) | Q3 |
| P13 | Kommerzielle bzw. App-Nutzung | Nach P12(a) ist die Nutzung auf **persönliche, nicht kommerzielle** Nutzung beschränkt. Ob ICHI als Produkt (je nach Vertriebsmodell) und ein API-Client unter P12(b) „automated use“ fallen, ist **ungeklärt**. Eine Sekundärquelle berichtet, SteamGridDB habe ein anderes Launcher-Projekt gebeten, die damals aktuelle API nicht zu integrieren (ohne Begründung). | **[A]**: rechtlich zu klären | Q3; S1 [S] |
| P14 | Caching und lokale Speicherung | Keine ausdrückliche Regel zu Caching gefunden. P12(d) erlaubt Nutzern „use, reproduce … display“ im Rahmen des Service; ob lokales Caching in einer Dritt-App darunter fällt, ist **ungeklärt**. | **[A]** | Q3 |
| P15 | Namensnennung | Keine ausdrückliche Pflicht zur Namensnennung gefunden. Die API liefert `author.name`. | **[A]** (keine Pflicht gefunden; Empfehlung: anzeigen) | Q2, Q3 |
| P16 | Inhalte | Inhalte sind von Nutzern hochgeladen; Uploader behalten die Rechte (Q3: „You retain all ownership rights in your User Content“). DMCA-Verfahren vorhanden. Tags `nsfw`, `humor`, `epilepsy` sind filterbar (P6). | **[V]** | Q3, Q2 |
| P17 | Datenschutz beim Anbieter | Q4 beschreibt „Log Data“ beim Besuch des Service, u. a. „Internet Protocol (‘IP’) address … time and date of your visit“, dazu Cookies und Werbepartner (Website). Ob und wie API-Requests protokolliert werden, ist nicht gesondert beschrieben. | **[V]** (Website) / **[A]** (API) | Q4 |

## Abgeleitete technische Festlegungen für ADR-0014
- Endpunkte und Parameter nach P1–P8 sind verifiziert und werden ohne [A] verwendet; Ausnahme ist P3a (Epic-ID).
- Standardfilter von ICHI: `nsfw=false`, `humor=false`, `epilepsy=false`, `types=static`; MIME-Typen png, jpeg und webp, Icons nur png (ICO nicht nötig).
- `limit=50` (Maximum), Paging über `page`.
- Keine Mehrfach-ID-Abfragen (die gibt es nur für Automatik, und Automatik ist nicht im MVP).
- Rate-Limit (P9) unbekannt → Drosselung auf Client-Seite bleibt.

## Offene Abnahmepunkte
| # | Punkt | Vorschlag zur Klärung |
|---|---|---|
| OA-1 | P13: Ist die Nutzung durch ICHI (Dritt-App, gegebenenfalls kommerziell vertrieben) mit „personal, non-commercial use“ und dem Verbot „automated use“ vereinbar? | **schriftliche Anfrage bzw. Erlaubnis bei SteamGridDB, LLC vor R2**. Bis dahin nur R1 (Entwicklung mit persönlichem Key). |
| OA-2 | P14: lokales Caching manuell gewählter Bilder | in derselben Anfrage klären |
| OA-3 | P15: Namensnennung | in derselben Anfrage klären. Bis dahin Autor in der Vorschau anzeigen (CD). |
| OA-4 | P9: Rate-Limits | bei SteamGridDB erfragen; technisch über Drosselung und `429`-Behandlung abgesichert |
| OA-5 | P3a: Format der Epic-ID für `platform=egs` | Test mit Entwickler-Key in R1 (nicht Teil dieser Prüfung) |
| OA-6 | P8: tatsächliche Antwortfelder | Test mit Entwickler-Key in R1 |
| OA-7 | S1: Bitte von SteamGridDB an ein Launcher-Projekt, die API nicht zu integrieren | in der Anfrage zu OA-1 ansprechen |
