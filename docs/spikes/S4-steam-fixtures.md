# Spike S4 – Steam-Testdaten

- Datum: 2026-12-08 · Rolle: Core Developer · Code und Fixtures: `spikes/s4-steam-fixtures/` (Wegwerfcode, kein T1)
- Bezug: ADR-0004 (`LastPlayed`), ADR-0006 (Adapter, Mindestfelder, Crates), ADR-0010/0013 (`librarycache`, R1)
- Umfang: nur der Steam-Teil. **Epic-Manifeste (README, S4-Zeile) sind nicht Teil dieses Auftrags und bleiben offen.**

## Fragestellung
1. Ist Steam installiert?
2. Fixtures für Normalfall, zwei Bibliotheken, defektes `.acf`, fehlendes `libraryfolders.vdf`, Steam nicht installiert, Unicode, Leerzeichen, Laufwerk ≠ C:.
3. Felder in echten `appmanifest_*.acf`; gibt es `LastPlayed`?
4. Struktur von `librarycache` (alt und neu) und vorhandene Artwork-Arten.
5. `steamlocate` und Text-VDF-Parser gegen einen eigenen Minimalparser.

## Vorgehen
- Alle Zugriffe auf Steam waren **nur lesend**:
  - Registry `HKCU\Software\Valve\Steam` → `SteamPath`
  - `steamapps/libraryfolders.vdf`
  - `appmanifest_*.acf`
  - Verzeichnisliste von `appcache/librarycache`
- Nicht angefasst: `userdata/`, `localconfig.vdf`, `loginusers.vdf`, `appinfo.vdf`.
- `analyze_local_steam.py` gibt nur Zählwerte und Schlüsselnamen aus, keine Titel, SteamIDs oder Pfade.
- Die Fixtures erzeugt `make_fixtures.py` synthetisch nach dem beobachteten Format. Es wurden keine echten Dateien kopiert. Die appids sind 1001–1099; einzige echte appid ist die öffentliche Tool-appid 228980. Die Titel sind erfunden.
- `check_fixtures.py` führt eine Referenz-Scan-Semantik (die Empfehlung unten) gegen `expected.json` aus und prüft die Anonymisierung.
- `crate-eval/` lässt `steamlocate` und `keyvalues-parser` gegen dieselben Fixtures laufen.

## Ergebnis

### 1. Steam installiert: ja
```
> Get-ItemProperty HKCU:\Software\Valve\Steam | Select SteamPath
SteamPath: c:/program files (x86)/steam
```
`SteamPath` ist **kleingeschrieben und enthält Schrägstriche**. Der Adapter muss den Pfad normalisieren, Pfadvergleiche dürfen die Groß-/Kleinschreibung nicht beachten.

### 2. Lokale Auswertung (aggregiert)
```
> python -I spikes/s4-steam-fixtures/analyze_local_steam.py
libraryfolders entries: 3 | keys per entry: ['apps', 'contentid', 'label', 'path', 'time_last_update_verified', 'totalsize', 'update_clean_bytes_tally']
library drive=C: manifests=4 apps_in_vdf=4 vdf_without_manifest=0 manifest_without_vdf=0
library drive=F: manifests=61 apps_in_vdf=61 vdf_without_manifest=0 manifest_without_vdf=0
library drive=D: steamapps MISSING on disk, apps_in_vdf=0
manifests total: 65 | parse errors: 0
StateFlags distribution: {'4': 63, '6': 2}
LastPlayed: missing=0 zero=27 nonzero=38
non-ASCII name=3 non-ASCII installdir=0 installdir with space=45 installdir not on disk=0
```
Weitere Auswertung:
- Nicht-ASCII-Zeichen in den Namen: U+2122 ™, U+00AE ®, U+2014 —.
- Jahre von `LastPlayed`: 2026 ×36, 2025 ×2, 0 ×27.
- Kodierung: alle 65 Dateien UTF-8 ohne BOM, LF-Zeilenenden.
- Beide Manifeste mit `StateFlags=6` haben einen `LastPlayed`-Wert ungleich 0.

Erster Lauf (ohne Absicherung) **abgestürzt**: `FileNotFoundError … 'D:\\SteamLibrary\\steamapps'`. Das ist ein **echter veralteter Bibliothekseintrag** (D: existiert, `SteamLibrary` nicht). Daraus ist der Fixture-Fall `stale_library` entstanden.

**Felder in `appmanifest` (Häufigkeit über 65 Dateien):**
- In allen 65 vorhanden: `appid`, `name`, `installdir`, `StateFlags`, **`LastPlayed`**, `universe`, `LauncherPath`, `lastupdated`, `SizeOnDisk`, `StagingSize`, `buildid`, `LastOwner` (SteamID64!), `DownloadType`, `UpdateResult`, `BytesToDownload`, `BytesDownloaded`, `BytesToStage`, `BytesStaged`, `TargetBuildID`, `AutoUpdateBehavior`, `AllowOtherDownloadsWhileRunning`, `ScheduledAutoUpdate` sowie die Blöcke `InstalledDepots{}`, `UserConfig{}`, `MountedConfig{}`.
- Variabel: `SharedDepots{}` (20), `InstallScripts{}` (9), `StagingFolder` (1).
- Schreibweise der Schlüssel ist uneinheitlich (`lastupdated` klein, `LastPlayed` gemischt). Öffentliche Beispiele älterer Clients zeigen `LastUpdated` und `Universe` [A]. Der Parser muss Schlüssel daher **ohne Beachtung der Groß-/Kleinschreibung** lesen.

**`libraryfolders.vdf`:** aktuelles Format mit `"libraryfolders"` → `"0".."n"` → `path`, `label`, `contentid`, `totalsize`, `update_clean_bytes_tally`, `time_last_update_verified`, `apps{appid→bytes}`. Eintrag 0 ist der Steam-Root. Das **ältere Format** (vor 2021, `"LibraryFolders"` mit `"1" "D:\\…"` als einfacher String) ist nur aus öffentlichen Quellen bekannt [A] und als synthetisches Fixture abgebildet.

### 3. `LastPlayed`: vorhanden
- Das Feld steht in **65 von 65** echten Manifesten, als Unix-Sekunden.
- Wert `0` bei 27 Manifesten, darunter das Tool 228980. Bedeutung: nie gespielt bzw. Tool.
- Die Werte ungleich 0 liegen plausibel in 2025/2026.
- Einschränkungen:
  - Die Semantik („letzter Start über Steam“) wurde nicht gegen eine zweite Quelle verifiziert [A]. `localconfig.vdf` ist gesperrt, eine Gegenprobe ist also nicht möglich. S2 kann sie liefern: Spiel starten und den Wert vorher und nachher vergleichen.
  - Ein Manifest ohne `LastPlayed` ist auf diesem Rechner nicht vorgekommen, wird aber tolerant behandelt (Fixture `field_variants`, 1032).

### 4. `librarycache`
```
appcache/librarycache/                      4351 Einträge: 4350 Ordner <appid>/ + assetcache.vdf (binär)
  <appid>/header.jpg | library_600x900.jpg | library_hero.jpg | library_hero_blur.jpg | logo.png | library_header.jpg   (flach)
  <appid>/<sha1>.jpg                         (40-Hex-Name, vermutlich Icon [A])
  <appid>/<sha1>/library_capsule.jpg | library_header.jpg | library_hero.jpg | library_hero_blur.jpg | logo.png | header.jpg | library_600x900.jpg | markers.svg
  Sprachvarianten: *_german.jpg/png (z. B. header_german.jpg, library_600x900_german.jpg, logo_german.png)
```
Dateizählung über alle Ordner (normalisiert):
- flach: header.jpg 3195, `<sha1>.jpg` 3081, library_600x900.jpg 2392, library_hero.jpg 2373, logo.png 1916, library_hero_blur.jpg 1856, library_header.jpg 267
- im Hash-Ordner: library_header.jpg 536, library_hero.jpg 475, logo.png 409, library_capsule.jpg 306, library_600x900.jpg 158, header.jpg 126
- 2050 Hash-Unterordner.

Abdeckung der 65 installierten Spiele:
- Layout: flach 26, nur Hash-Ordner 29, gemischt 10; alle 65 haben einen Ordner.
- Artwork: hero 65, hero_blur 65, logo 65, Icon 65, library_header 46, library_600x900 39, library_capsule 25, header 19.
- **Hochformat (600x900 oder capsule): 64 von 65.**

Einordnung [A]: Die alte Struktur ist flach mit festen Namen. Die neue (seit ca. 2024) legt Dateien in `<appid>/<sha1>/` ab und nennt das Hochformat `library_capsule.jpg`; beide existieren nebeneinander. `assetcache.vdf` ist **binär**; es wird nicht ausgewertet, ein Verzeichnisscan reicht. Bilder wurden nicht kopiert; die Fixtures enthalten 0-Byte-Platzhalter (`normal/…/librarycache/1001` flach, `1002` Hash-Ordner und Sprachvariante).

### 5. Fixtures und Prüfskript
```
> python -I spikes/s4-steam-fixtures/make_fixtures.py
> python -I spikes/s4-steam-fixtures/check_fixtures.py
PASS normal
PASS two_libraries
PASS broken_acf
PASS missing_libraryfolders
PASS steam_not_installed
PASS steam_path_dangling
PASS unicode_and_spaces
PASS non_c_drive_parse_only
PASS stale_library
PASS legacy_libraryfolders
PASS field_variants
ANONYMIZATION PASS
exit=0
```
Beim ersten Lauf war `broken_acf` FAIL: Mein `expected.json` hatte `appmanifest_1013.acf` (appid `abc` ≠ Dateiname) nicht als `invalid` erfasst. Die Erwartung wurde korrigiert, der Scan war richtig.

| Fall | Inhalt | Quelle |
|---|---|---|
| `normal` | 1 Bibliothek (= Steam-Root unter `Program Files (x86)\Steam`), 2 Spiele (`LastPlayed` ≠ 0 und = 0), `librarycache`-Platzhalter | Format echt, Werte synthetisch |
| `two_libraries` | Root plus zweite Bibliothek `Other Drive\SteamLibrary`, `StateFlags=6` | echt beobachtet (C: + F:, Flags 6) |
| `broken_acf` | abgeschnitten, leer, ohne `installdir`, appid ≠ Dateiname; plus 1 gültiges | synthetisch |
| `missing_libraryfolders` | Manifeste ohne `libraryfolders.vdf` | synthetisch |
| `steam_not_installed` | kein Registry-Wert (Test injiziert `None`) | synthetisch |
| `steam_path_dangling` | Registry-Wert vorhanden, Ordner fehlt (Steam deinstalliert) | synthetisch |
| `unicode_and_spaces` | ™ ® — (echt), Umlaute/CJK in Titel, `installdir` und Bibliothekspfad, `\"` im Titel | Nicht-ASCII in Pfaden ist **synthetisch** (lokal 0 Fälle) |
| `non_c_drive_parse_only` | Pfade `C:\…`, `F:\SteamLibrary`, `D:\SteamLibrary`, nur Parsen | Laufwerke echt, Pfade generisch |
| `stale_library` | Bibliothek gelistet, auf der Platte fehlend | echt beobachtet (D:) |
| `legacy_libraryfolders` | Format vor 2021 | öffentlich bekannt [A] |
| `field_variants` | Tool 228980, `StateFlags` 1026 und 2 [A], ohne `LastPlayed`, unbekannte Blöcke mit neutralen Werten, CRLF und BOM (defensiv), `installdir` fehlt auf der Platte | gemischt |

Pfade in den VDFs nutzen das Token `{{FIXTURE_ROOT}}`. Der Test kopiert den Fall in ein Temp-Verzeichnis und ersetzt das Token durch den absoluten, VDF-escapten Pfad (`check_fixtures.py::materialize`).

**Anonymisierung:**
- Fixtures enthalten nur `appid`, `name`, `installdir`, `StateFlags`, `LastPlayed` bzw. in den Bibliotheken `path`.
- Ausnahme: die neutralen Zusatzblöcke in 1033 (alle Werte `0`/`1`) zum Test der Fehlertoleranz.
- Keine SteamID, kein `LastOwner`/`contentid`/`buildid`, keine Nutzerpfade, keine Bilder.
- Die Prüfung erfolgt automatisch (Regex auf SteamID64 `7656119…`, `Users\`, Feldnamen, Bildgröße 0 Byte).

### 6. Bewertung der Crates
Befehl: `crate-eval` gegen die materialisierten Fixtures (`cargo build`, `s4-crate-eval.exe <tmp>`). Auszug:
```
== unicode_and_spaces
  steamlocate app 1021 name=Some("Café Déjà Vu 日本語") flags=Some(4)
  steamlocate app 1022 name=Some("Quote \"Inside\" Title") flags=Some(4)
== broken_acf
  steamlocate app 1001 …  ✔ ; 1010/1011/1012/1013 je einzeln: "Failed parsing VDF file …"
  keyvalues-parser appmanifest_1012.acf: ok … installdir=None   (Pflichtfeldprüfung bleibt bei uns)
== stale_library
  steamlocate library ERR Encountered an I/O error … (os error 3)   (nur diese Bibliothek)
== legacy_libraryfolders
  steamlocate libraries ERR … File did not match expected structure   (gesamter Scan)
== field_variants
  steamlocate app ERR … appmanifest_1033.acf   (BOM)
  keyvalues-parser appmanifest_1033.acf: ERR Failed parsing input --> 2:1   (BOM)
```

| Kriterium | `steamlocate` 2.1.1 | `keyvalues-parser` 0.2.4 | eigener Minimalparser |
|---|---|---|---|
| Lizenz | MIT | MIT OR Apache-2.0 | – |
| Reife und Wartung | 23 Releases seit 2021, letztes 2026-08-13, ca. 83 k Downloads in 90 Tagen | 6 Releases seit 2021, letztes 2026-05-17, ca. 149 k Downloads; Repo nach Codeberg umgezogen | eigener Code, ca. 40–80 Zeilen plus Tests |
| Abhängigkeiten | 27 transitive Crates (`keyvalues-serde`, `serde`, `crc`, `winreg 0.56`, `pest`, `stacker`/`psm`) | `pest`, `pest_stack_guard` (`stacker`, `psm` mit C/ASM-Buildskript), `ucd-trie`, `memchr` | keine |
| Unicode-Pfade und -Titel | ✔ | ✔ (auch `\"`) | ✔ (Referenzparser in Python) |
| Fehlerisolation | ✔ pro App und pro Bibliothek | ✔ pro Datei | nach Bedarf |
| `LastPlayed` | **✘ nicht im `App`-Struct**, separates Parsen nötig | ✔ beliebige Schlüssel | ✔ |
| Datenminimierung (ADR-0013) | ✘ deserialisiert **alle** Felder inklusive `LastOwner` (SteamID64) in den Speicher; ein fehlerhaftes Nebenfeld (z. B. eine Zahl) macht die ganze App ungültig | ✔ wir lesen nur Mindestfelder | ✔ |
| Registry | ✘ `locate()` liest `HKLM\…\Valve\Steam\InstallPath`, freigegeben ist nur **HKCU `SteamPath`** (#1); nur `from_dir` wäre nutzbar | – | – |
| Altes `libraryfolders`-Format | ✘ ganzer Scan schlägt fehl | ✔ (generisch) | ✔ |
| UTF-8-BOM | ✘ | ✘ (BOM vorher entfernen) | ✔ |
| Schlüssel ohne Groß-/Kleinschreibung | Serde-Renames, fest | ✘ (BTreeMap, case-sensitiv), selbst normalisieren | ✔ |

`new-vdf-parser` 1.0.0 scheidet aus (LGPL-2.1). `vdf-reader` 0.3.4 (MIT, ca. 20 k Downloads gesamt) wurde nur über die Metadaten betrachtet und ist weniger verbreitet; nicht weiter geprüft.

## Technische Konsequenzen (Scan-Semantik, umgesetzt in `check_fixtures.py`)
- `detect`: kein `SteamPath` oder Ordner fehlt → `NotInstalled`. Pfad normalisieren (`/` → `\`, Vergleich ohne Groß-/Kleinschreibung).
- `libraryfolders.vdf` fehlt oder ist defekt → **Scan-Fehler** (`LIBRARYFOLDERS_MISSING`/`_INVALID`), also keine Zustandsänderung nach ADR-0006. Kein Rückfall auf „nur Root“, sonst würden alle Spiele in anderen Bibliotheken fälschlich `removed`.
- Altes Format: numerische Schlüssel mit String-Wert sind Bibliothekspfade, der Root ist implizit.
- Bibliothek nicht erreichbar (`stale_library`, abgezogene externe Platte) → `unavailableLibraries`.
- Manifest: BOM entfernen, Schlüssel ohne Groß-/Kleinschreibung, Pflichtfelder `appid` (= Dateiname), `name`, `installdir`. Sonst wird die Datei übersprungen (`invalid`) und protokolliert.
- `StateFlags & 4` (FullyInstalled) → aufnehmen. Dazu zählt `6` (Update nötig, spielbar); sonst überspringen (`not_fully_installed`) [A: Bitbedeutung aus öffentlichen Quellen].
- Installationsordner fehlt → `state = missing` (ADR-0004).
- `LastPlayed`: `0` oder fehlend → `null`, sonst Unix-Sekunden → UTC-ISO.
- Tools wie 228980 (Steamworks Common Redistributables) sind als installierte „Apps“ gelistet. Ohne `appinfo.vdf` (ausgeschlossen) gibt es keine Typinformation, deshalb eine statische Ausschlussliste.

## Empfehlung
1. **`platform_last_played_at` aufnehmen.** Die Bedingung aus ADR-0004 ist erfüllt: Das Feld steht in 65/65 Manifesten. Abbildung `0` → `null`. Die semantische Gegenprobe läuft in S2. Die Entscheidung trägt der Architect in ADR-0004 ein.
2. **Kein `steamlocate`.** Es verletzt die Datenminimierung (liest `LastOwner`), nutzt einen nicht freigegebenen Registry-Wert, liefert kein `LastPlayed` und bricht beim alten Format.
3. **Parser: eigener Minimalparser** (Tokenizer für Strings und Klammern, Escapes `\\` `\"`, BOM, Schlüssel ohne Groß-/Kleinschreibung, eine Rekursionstiefe-Grenze) **statt `keyvalues-parser`.**
   - Begründung: Dateien unter 10 KB, nur 5 Felder gebraucht, keine Abhängigkeit mit nativem Build-Schritt (`psm`), BOM und Groß-/Kleinschreibung bräuchten ohnehin eigenen Code.
   - ADR-0006 bevorzugt ein vorhandenes Crate „sofern Lizenz und Reife passen“. Das trifft auf `keyvalues-parser` zu; er ist die **gleichwertige Alternative**. Die Wahl ist eine Architektur-Abwägung, Entscheidung durch den Architect.
4. **Bei unerreichbarer Bibliothek oder defektem Manifest nicht `removed` setzen.**
   - Listings aus einer nicht erreichbaren Bibliothek und appids aus defekten Manifesten (die appid ist aus dem Dateinamen bekannt) behalten ihren bisherigen Zustand bzw. werden `missing`.
   - ADR-0004 definiert `removed` heute als „fehlt in einem erfolgreichen Scan“. Ein teilweise erfolgreicher Scan würde sonst bei jedem Abziehen einer externen Platte Spiele aus der Bibliothek entfernen (E2). **Klärung durch den Architect nötig** (Präzisierung ADR-0004/0006).
5. **Tool-Ausschlussliste** (anfangs `228980`) im Adapter; das ist eine Produktsicht und die Bestätigung liegt beim Projektverantwortlichen. Ohne Liste erscheint „Steamworks Common Redistributables“ als Spiel.
6. `librarycache` (nicht T1): Reihenfolge für das Hochformat `library_600x900*` vor `<sha1>/library_capsule*`, flach und Hash-Ordner gleichermaßen durchsuchen, Sprachvarianten als Fallback, `assetcache.vdf` ignorieren.

## Auswirkungen auf T1
- T1-Voraussetzung 5 (S4 Steam-Teil inklusive `LastPlayed`) ist inhaltlich erfüllt. Offen ist nur, dass der Architect in ADR-0004 einträgt: Spalte `platform_listing.platform_last_played_at` in die T1-Migration.
- T1-Adaptertests können die Fixtures 1:1 übernehmen: `fixtures/` und `expected.json`, Token-Ersatz wie in `materialize`. Die `expected.json` beschreibt die empfohlene Semantik; weicht die Entscheidung zu Punkt 4 oder 5 ab, müssen die Erwartungen angepasst werden.
- Die Registry ist im Adapter injizierbar zu halten (`Option<PathBuf>`), damit `steam_not_installed` und `steam_path_dangling` ohne Registry testbar sind.
- Keine neue Dependency für Steam nötig, wenn Empfehlung 3 gilt.

## Artefakte
`analyze_local_steam.py` (nur lesend, nur Aggregate), `make_fixtures.py`, `check_fixtures.py`, `expected.json`, `fixtures/` (11 Fälle), `crate-eval/` (`target/` in `.gitignore`).
