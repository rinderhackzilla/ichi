# Spike S4-Epic – Prüfplan: Epic-Manifeste und Fixtures

- Stand: 2026-12-08 · Rolle: Core Developer · **nur Planung, nichts ausgeführt; auf Epic-Dateien wurde noch nicht zugegriffen**
- Bezug: ADR-0004 (Epic-`external_id`), ADR-0006 (Mindestfelder, Feature `epic`), ADR-0013 (#9 Manifeste, #10 Launch-URI, #11 `LauncherInstalled.dat` entfällt, #12 Anmeldedaten ausgeschlossen), S4-Bericht (Steam-Teil)
- **Freigabestand:** Für #9/#10 ist nur R1 erteilt (Entwicklung und Tests). **Auslieferung bis R2 gesperrt** (Cargo-Feature `epic` im Release-Build aus, CI-Gate nach ADR-0006). Fixtures sind nach ADR-0013 als anonymisierte echte bzw. synthetische Dateien erlaubt.

## Fragestellung
1. Ist der Epic Games Launcher installiert? Gibt es `C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item`?
2. Welche Felder haben echte `.item`-Dateien (JSON) [A: öffentlich bekannt u. a. `FormatVersion`, `AppName`, `CatalogNamespace`, `CatalogItemId`, `DisplayName`, `InstallLocation`, `LaunchExecutable`, `LaunchCommand`, `MainGameAppName`, `AppCategories`, `bIsIncompleteInstall`, `bIsApplication`, `bIsExecutable`]? Gibt es Feldvarianten zwischen `FormatVersion`s?
3. Lässt sich `external_id = namespace:catalogItemId:appName` (ADR-0004 [A]) stabil bilden? Bleibt sie bei Updates bzw. Neuinstallation gleich?
4. Wie werden DLC, Tools, Engines (Unreal Engine) und unvollständige Installationen erkannt und gefiltert (ADR-0006 [A])? Kandidaten:
   - `MainGameAppName != AppName` → DLC
   - `AppCategories` ohne `games`
   - `bIsIncompleteInstall == true`
   - `bIsExecutable == false`
5. Gibt es Epic-Spiele ohne lokales Artwork? Erwartet: ja, Fallback-Cover nach ADR-0010; nur bestätigen, nicht weiter untersuchen.
6. Encoding, Unicode in `DisplayName` und `InstallLocation`, Pfade mit Leerzeichen und auf Laufwerken ungleich C:, BOM.

## Vorgehen
| Schritt | Art | Inhalt |
|---|---|---|
| 1 | passiv | Existenz des Manifests-Ordners prüfen. Fehlt er: Ergebnis „Epic nicht installiert“, weiter mit Schritt 5 (rein synthetisch) und die Einschränkung deutlich kennzeichnen. |
| 2 | passiv | Wegwerfskript `spikes/s4-epic-fixtures/analyze_local_epic.py` (Muster wie `analyze_local_steam.py`): **nur lesen**, nur `*.item` im Manifests-Ordner. Ausgabe nur aggregiert: Anzahl, Schlüssel-Häufigkeit, Wertetypen, `FormatVersion`-Verteilung, Anzahl DLC/inkomplett/ohne `games`-Kategorie, Nicht-ASCII ja/nein, Laufwerke. **Keine** Titel, IDs, GUIDs oder Pfade in der Ausgabe. |
| 3 | passiv | Plausibilität `external_id`: Eindeutigkeit über alle Manifeste (nur Zählwerte). Stabilität über Updates nur, wenn der PV zufällig ein Update installiert; sonst offen. |
| 4 | – | **Nicht** lesen: `LauncherInstalled.dat` (#11, entfällt), `%LOCALAPPDATA%\EpicGamesLauncher\Saved\*` (Konfiguration, Webcache, Cookies, Anmeldedaten #12), Registry von Epic, `.mancpn`-Dateien in Spielordnern. Kein Netzwerk, kein Login. |
| 5 | – | Fixtures erzeugen mit `make_fixtures.py` (synthetisch nach beobachtetem Format, wie beim Steam-Teil). |
| 6 | – | `check_fixtures.py` mit Referenz-Scan und `expected.json` sowie Anonymisierungsprüfung. |

## Fixtures (geplant, `spikes/s4-epic-fixtures/fixtures/`)
| Fall | Inhalt |
|---|---|
| `normal` | 2 Spiele, vollständige Mindestfelder |
| `dlc_and_main` | Hauptspiel + DLC (`MainGameAppName` ≠ `AppName`) → DLC gefiltert |
| `engine_tool` | Unreal-Engine-/Tool-Eintrag (`AppCategories` ohne `games`) → gefiltert |
| `incomplete` | `bIsIncompleteInstall: true` → nicht installiert (E2) |
| `broken_json` | abgeschnitten, leer, falscher Typ (`DisplayName: 5`) → Datei übersprungen und protokolliert |
| `missing_fields` | ohne `LaunchExecutable` bzw. ohne `CatalogItemId` |
| `install_dir_missing` | `InstallLocation` existiert nicht → `missing` (ADR-0004) |
| `unicode_and_spaces` | Umlaute/CJK/™ in `DisplayName` und `InstallLocation`, Leerzeichen, Laufwerk-Token |
| `manifests_dir_missing` | kein Manifests-Ordner → `NotInstalled` |
| `empty_dir` | Ordner vorhanden, keine `.item` → erfolgreicher Scan mit 0 Spielen (Achtung: Folge nach ADR-0004 wäre `removed` für alle Epic-Listings; prüfen, ob das gewollt ist, siehe Risiken) |
| `field_variants` | unbekannte Zusatzfelder (neutralisiert), andere `FormatVersion`, BOM, CRLF |

**Anonymisierung (Pflicht):**
- Nur Mindestfelder behalten: `AppName`, `CatalogNamespace`, `CatalogItemId`, `DisplayName`, `InstallLocation`, `LaunchExecutable` plus die zum Filtern nötigen (`MainGameAppName`, `AppCategories`, `bIsIncompleteInstall`, `bIsExecutable`) und `FormatVersion`.
- Alle IDs synthetisch (z. B. `ns-0001`, `item-0001`, `App0001`). Echte Katalog-IDs werden nicht übernommen, auch wenn sie öffentlich sind (Minimierung).
- Pfade über das Token `{{FIXTURE_ROOT}}`, keine `C:\Users\<name>`.
- Entfernen: `InstallationGuid`, `ManifestLocation`, `StagingLocation`, `ExpectingDLCInstalled`, Hashes, `InstallTags`, `AppVersionString` sowie alles mit Konto- oder Lizenzbezug [A].
- Automatische Prüfung wie beim Steam-Teil: Regex auf `Users\`, GUID-Muster, unbekannte Felder außerhalb der Erlaubnisliste.

## Abbruchkriterien
- Eine Datei enthält Token, Cookies, E-Mail-Adressen oder Kontonamen → nicht weiter lesen, nicht protokollieren, Bericht an den PV (#12).
- Das Lesen erfordert erhöhte Rechte (z. B. ACL auf `ProgramData`) → abbrechen und eskalieren (ADR-0011 `asInvoker`).
- Schreibzugriff in einen Epic-Ordner wäre nötig → abbrechen.
- Epic nicht installiert → kein Ersatz durch Downloads oder Installation ohne Freigabe des PV; nur synthetische Fixtures mit gekennzeichneter Einschränkung.

## Benötigte Schritte des PV
- Keine Pflichtschritte.
- Optional: Bestätigen, ob der Epic Launcher installiert ist bzw. ein kostenloses Spiel plus ein DLC installiert werden darf, um echte Feldvarianten zu sehen. Installation nur durch den PV selbst.

## Ablage
- `spikes/s4-epic-fixtures/` (Skripte, Fixtures, `expected.json`)
- Bericht `docs/spikes/S4-epic-fixtures.md` mit den Abschnitten wie beim Steam-Teil (Fragestellung, Vorgehen, Ergebnis mit Befehlen und Ausgaben, technische Konsequenzen, Empfehlung, Auswirkungen)

## Risiken und offene Architekturfragen (vorab)
- **Leerer Manifests-Ordner** (Launcher frisch neu installiert, Manifeste später wiederhergestellt): Nach ADR-0004 würden alle Epic-Listings `removed`. Dieselbe Klasse wie die Frage zu unerreichbaren Steam-Bibliotheken im S4-Bericht. Klärung durch den Architect.
- `external_id`-Format ist [A]; ändert Epic die IDs, entstehen neue Games (E1 akzeptiert Duplikate, aber nicht für dasselbe Spiel).
- `LaunchExecutable` ist für den Launch nicht nötig (URI-Start nach ADR-0007), aber für `process_hints` und die Zuordnung. Bestätigung in S2.

## Abgrenzung zu T1
- T1 ist Steam-only (README: „Epic … nicht Teil von T1“). Dieser Spike blockiert T1 nicht und erzeugt keinen Produktionscode.
- Die Ergebnisse fließen in den späteren Epic-Adapter hinter Feature `epic` (Default an für Entwicklung und Tests, im Release aus bis R2).
- T1-Berührung nur indirekt: Das Adapter-Trait aus T1 muss die Epic-Fälle ohne Änderung abbilden können (Snapshot mit übersprungenen Dateien und `unavailable`), sonst Rückmeldung an den Architect.
