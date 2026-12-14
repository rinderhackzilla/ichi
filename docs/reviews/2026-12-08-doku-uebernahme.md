# Prüfung der Rollen-Commits C1–C5 vor dem Merge nach master

- Datum: 2026-12-08 · Rolle: ICHI Code Reviewer · Auftrag: task_38f4287125e0
- Methode: lesende Git-Befehle und Textsuche; einzige Skriptausführung `python -I -B check_fixtures.py` im Core-Worktree (`-B`, damit kein `__pycache__` geschrieben wird). Kein Merge, Commit oder Checkout.

## Review-Votum

| Commit | Hash | Urteil |
|---|---|---|
| C1 architect | `57b31eaa` | **FREIGABE MIT AUFLAGEN** (Auflage darf nach dem Merge erfüllt werden) |
| C2 creative-director | `59eb0d67` | **FREIGABE MIT AUFLAGEN** (Auflage darf nach dem Merge erfüllt werden) |
| C3 core-developer | `4541e8a6` | **KEINE FREIGABE** (F1, F2) |
| C4 Code-Reviewer | `42a6a429` | **FREIGABE** für Umfang und Prüfsumme (eigener Commit, Zweitprüfung durch den Coordinator) |
| C5 Project-Coordinator | `1489f5ce` | **FREIGABE MIT AUFLAGEN** (F3; Merge erst nach der Korrektur von C3 empfohlen) |

Der Übernahmeplan §3.6 erlaubt einen Merge nur bei FREIGABE. Ob „MIT AUFLAGEN“ für C1, C2 und C5 genügt, entscheidet der PV. Aus Sicht der Prüfung spricht nichts gegen den Merge von C1 und C2.

## Geprüfter Umfang

| Prüfpunkt | Ergebnis |
|---|---|
| Parent | alle fünf = `84c6443` |
| Dateien | C1 16, C2 5, C3 71, C4 1, C5 8; nur die vorgesehenen Pfade, alle Modus `100644` |
| Überschneidung | keine |
| Ausgeschlossenes | `spikes/s3-toolchain/` (inkl. `titlebar-probe.ps1`), `crate-eval/`, `analyze_local_steam.py`, `__pycache__`, Lockfiles, Build-Ausgaben, Temp-Dateien: **fehlen** |
| Binärdateien | keine mit Inhalt; alle Fixture-Bilder 0 Byte |
| Grenzen | kein `crates/`, `src-tauri/`, `frontend/`, keine CI-Dateien, kein T1-Code; Code nur `check_fixtures.py` und `make_fixtures.py` |
| Integrität | SHA-256 der Blobs **D01–D27: 27 von 27 identisch** mit dem Index, Zeilenzahlen passen |

## Geheimnisse, Datenschutz, Anonymisierung

Textsuche über alle fünf Commits: keine API-Keys oder Tokens, keine SteamIDs, keine Benutzerpfade mit echtem Benutzernamen, keine E-Mail-Adressen in Dateiinhalten, keine Kontonamen. `Joe/…` kommt als Branchname im Index und im Übernahmeplan vor.

**Anonymisierung der Steam-Fixtures: bestätigt (F2 des Plans).**
- appids 1001–1034, dazu die öffentliche Tool-appid 228980 und der absichtlich ungültige Wert `abc`.
- Titel und Ordnernamen erfunden; Pfade nutzen `{{FIXTURE_ROOT}}` oder generische Laufwerkspfade.
- Kein `LastOwner`, `contentid`, `buildid`; Zeitstempel sind runde Kunstwerte; Zusatzblöcke nur mit neutralen Werten.
- `check_fixtures.py`: 11 von 11 Fällen PASS, `ANONYMIZATION PASS`, Exit 0. Die Arbeitsdateien sind bis auf F2 bytegleich mit den Blobs.

Zur Kenntnis, kein Mangel nach den Kriterien:
- S3/S4 nennen aggregierte Fakten des Entwicklungsrechners (Anzahl Manifeste, Laufwerksbuchstaben, Monitor, Overlay-Name `LumoTray`).
- Die Commit-Metadaten (Autor/Committer) enthalten wie üblich eine E-Mail-Adresse. Vor einem späteren Push (F4) bewusst entscheiden.

## Findings

### F1 · Major · C3: `check_fixtures.py` ist auf master nicht lauffähig
- **Stelle:** `spikes/s4-steam-fixtures/check_fixtures.py:10`: `from analyze_local_steam import parse_vdf`.
- **Evidenz:** `analyze_local_steam.py` ist bewusst nicht im Commit. Der erfolgreiche Lauf oben gelingt nur, weil die Datei untracked im Core-Worktree liegt.
- **Auswirkung:** Nach dem Merge bricht das Skript in jedem sauberen Checkout mit `ModuleNotFoundError` ab. Die Anonymisierungsprüfung und die Referenzsemantik, auf die ADR-0006:102 und ADR-README:90 verweisen, sind nicht ausführbar. `S4-steam-fixtures.md:92–93` dokumentiert einen Aufruf, der so nicht funktioniert.
- **Empfehlung:** `parse_vdf` und `TOKEN` nach `check_fixtures.py` verschieben (`import re` ist schon da) und den Import entfernen. `analyze_local_steam.py` bleibt ausgeschlossen.

### F2 · Major · C3: Der CRLF-Testfall ist im Commit verloren
- **Stelle:** `spikes/s4-steam-fixtures/fixtures/field_variants/Program Files (x86)/Steam/steamapps/appmanifest_1033.acf`.
- **Evidenz:** Arbeitsdatei 295 Byte mit 21 CR; Blob (`git cat-file`) 274 Byte mit **0 CR**. Ursache: `core.autocrlf=true`, keine `.gitattributes`. `git status` zeigt wegen der Normalisierung nichts an.
- **Auswirkung:** Der Fall „CRLF und BOM“ (`make_fixtures.py`, `S4-steam-fixtures.md` Tabelle `field_variants`) prüft aus dem Repository kein garantiertes CRLF mehr. ADR-0006 übernimmt die Fixtures „1:1“ als T1-Tests. Ein Checkout mit `autocrlf=true` wandelt außerdem alle übrigen LF-Fixtures in CRLF um; ein Checkout ohne diese Einstellung liefert 1033 mit LF.
- **Empfehlung:** In einem Folgecommit auf `Joe/core-developer` `.gitattributes` mit `spikes/s4-steam-fixtures/fixtures/** -text` anlegen (erst mit T1a ist zu spät) und 1033 neu stagen (`git add --renormalize <pfad>`). Danach mit `git cat-file blob` prüfen, dass die 21 CR im Blob sind.

### F3 · Major · C5: Übernahmeplan behauptet das Gegenteil von F2
- **Stelle:** `docs/review/2026-12-08-uebernahmeplan.md:90`: „Der CRLF-Fixture-Fall … ist im Blob mit CRLF erhalten.“
- **Auswirkung:** Falscher Prüfnachweis auf master; die Entscheidung über `.gitattributes` wird deshalb auf T1a verschoben. Der Index erfasst von den Fixtures keine Prüfsummen (nur D24), daher fiel der Verlust nicht auf.
- **Empfehlung:** Zeile 90 korrigieren.

### F4 · Minor · C1, C2: Pfade mit Worktree-Präfix existieren auf master nicht
- **Stellen:** ADR-0001:6 und :90, ADR-0003:6 und :70, ADR-0004:5, ADR-0006:5 und :102, ADR-0011:6, ADR-README:64, :65, :75, :90, :95, :139; `docs/design/creative-foundation.md:4`.
- **Evidenz:** z. B. `core-developer/docs/spikes/S3-toolchain.md` liegt nach dem Merge unter `docs/spikes/S3-toolchain.md`. Der Plan §1 (Zeile 27) spricht vom „genau“ gleichen Pfad, tatsächlich entfällt das Präfix.
- **Auswirkung:** Verweise sind nur sinngemäß auflösbar. Alle Markdown-Links dagegen lösen korrekt auf.
- **Empfehlung:** Folgecommit nach dem Merge: Präfixe entfernen. `titlebar-probe.ps1` (ADR-0001:90, README:75) als „nicht im Repository“ kennzeichnen. Die Prüfsummen der geänderten Dateien ändern sich dann.

### F5 · Minor · C3: Verweise auf nicht übernommene Dateien und alte Auflage
- `S3-toolchain.md:3, :48, :145, :163, :177` verweisen auf `spikes/s3-toolchain/`, `S4-steam-fixtures.md:24, :37, :196` auf `crate-eval/` und `analyze_local_steam.py`. Der Ausschluss ist richtig, sollte in beiden Berichten aber mit einem Satz vermerkt werden.
- `S3-toolchain.md:99–100` nennt weiterhin `SendInput` und „Das Skript ist seitdem abgesichert“. Das widerspricht der Sicherheitsprüfung (D27, F2/F8; Pflichtauflage 3) und ADR-README:75. Vor einer erneuten Nutzung korrigieren; kein eigener Merge-Blocker.

### Hinweis ohne Handlungsbedarf
Pfade wie `spikes/s2-launch/` oder `spikes/s4-epic-fixtures/` (S2-/Epic-Plan) und `docs/ARCHITECTURE.md` (ADR-0002) beschreiben geplante Artefakte.

## Positive Beobachtungen
- Saubere Trennung je Rolle, keine Überschneidung, alle 27 Prüfsummen stimmen.
- Der abgelehnte Spike-Code und das Skript mit Zugriff auf die echte Steam-Installation sind nicht enthalten.
- Die Fixtures sind vollständig synthetisch.

## Testbewertung
`check_fixtures.py` besteht im Core-Worktree, belegt aber nicht die Lauffähigkeit aus dem Commit (F1) und erkennt den CRLF-Verlust nicht (F2). Nach der Korrektur sollte der Lauf in einem sauberen Checkout wiederholt werden.

## Restrisiken
- Ein sauberer Checkout wurde nicht erzeugt (nicht erlaubt); F1 ist statisch belegt.
- Datenschutzprüfung per Mustersuche und Stichprobe, keine vollständige Lektüre aller Dokumente.
- Querverweise als Pfade geprüft; Abschnittsnummern, Anker und inhaltliche Widersprüche nur stichprobenhaft bzw. nicht geprüft.

## Abschluss
**C3 nicht mergen**, bis F1 und F2 in einem Folgecommit behoben sind (braucht eine neue Git-Freigabe des PV). Danach erneute Prüfung von C3: sauberer Lauf von `check_fixtures.py`, CR-Zählung im Blob, Umfang und Prüfsummen D22–D26.

---

## Nachprüfung der Folgecommits (2026-12-08, task_209a3a2a3d0f)

Dieser Abschnitt ersetzt die Urteile oben für C3–C5. C1 und C2 sind bereits gemergt (`7f079a4`, `42d9472`).

| Branch-Stand | Urteil |
|---|---|
| C3 + C3b (`329b05f`, Parent `4541e8a`) | **FREIGABE MIT AUFLAGEN**: Merge nicht blockiert, Auflagen dürfen danach folgen |
| C4 (`42a6a42`, unverändert) | **FREIGABE** (Umfang und Prüfsumme; eigener Commit) |
| C5 + C5b (`52c0429`, Parent `1489f5c`) | **FREIGABE MIT AUFLAGEN**: Merge nicht blockiert (F6) |

### Nachweise
- **Umfang:** C3b ändert genau 4 Dateien (S3-Bericht, neue `.gitattributes`, `check_fixtures.py`, 1033), C5b genau 2 (Index, Plan). Kein Pfad der drei Branch-Stände kollidiert mit master.
- **F1 erledigt:** `parse_vdf` ist textgleich mit dem Original eingebaut. Lauf aus einem `git archive`-Export in ein leeres Verzeichnis (68 Dateien, ohne `analyze_local_steam.py`): 11/11 PASS, `ANONYMIZATION PASS`, Exit 0.
- **F2 erledigt:** 1033 hat im rohen Blob 21 CR, 295 Byte, BOM erhalten; keine andere Fixture enthält CR. Alle Fixtures im Export sind trotz `core.autocrlf=true` bytegleich mit den Blobs.
- **F3 erledigt:** Die falsche CRLF-Aussage ist korrigiert (siehe aber F6).
- **F5 weitgehend erledigt:** S3-Bericht nennt die tatsächlichen APIs, „nicht freigegeben und nicht abgesichert“ und kennzeichnet nicht übernommene Dateien.
- **Integrität:** D01–D27 gegen den Index aus `52c0429`, über rohe Blobs: 27/27 identisch, Zeilenzahlen passen.
- **Datenschutz:** keine Treffer in den neu hinzugefügten Zeilen.

### S4-steam-fixtures.md:24, :37, :196
**Kein Merge-Blocker; als Auflage F4 nach dem Merge.** Die Stellen beschreiben, womit der Spike gearbeitet hat. Nichts Ausführbares hängt mehr daran, und der Aufruf in :92–93 funktioniert jetzt. Nachzuholen: ein Satz, dass `crate-eval/` und `analyze_local_steam.py` nicht nach master übernommen sind. Danach D23 im Index aktualisieren.

### F6 · Minor · C5b: Erklärung der Fehlerursache ist nicht zutreffend
- **Stelle:** `docs/review/2026-12-08-uebernahmeplan.md:90`: „`git show` wendet die Zeilenende-Umwandlung an.“
- **Evidenz:** In diesem Repository liefern `git show <commit>:<pfad>` und `git cat-file blob` für 1033 dasselbe: bei `4541e8a` je 0 CR/274 Byte, bei `329b05f` je 21 CR/295 Byte.
- **Auswirkung:** Falsche Ursache dokumentiert; eine künftige Prüfung könnte denselben Messfehler wiederholen. Die Korrektur der Sachaussage selbst ist richtig.
- **Empfehlung:** Satz streichen oder die Ursache als ungeklärt bezeichnen. Möglich ist ein Messartefakt: In Git Bash traf `grep $'\r$'` in meiner ersten Prüfung jede Zeile; verlässlich war `tr -cd '\r' | wc -c`.

### Weitere Hinweise (nicht blockierend)
- `S3-toolchain.md:99` sagt weiterhin nur „bricht ab, solange … nicht im Vordergrund“. Dass vorher eine Alt-Taste gesendet wird (Sicherheitsprüfung F2), fehlt dort.
- Der Übernahmeplan verweist auf diesen Bericht. Er ist untracked und fehlt auf master, solange er nicht committet wird (braucht Freigabe des PV).
- Nach dem Core-Merge auf master prüfen: 1033 in der Arbeitskopie mit 21 CR, übrige Fixtures ohne CR.

### Nicht geprüft
Kein Probe-Merge und kein echter Checkout; `git archive` dient als Ersatz.
