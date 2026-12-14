# ICHI: Plan zur Übernahme der Dokumentation nach master

Stand: 2026-12-08 · Project Coordinator · **Nur ein Plan. Es gibt keine Commit- oder Merge-Freigabe.** Jeder Schritt unten wird erst nach ausdrücklicher Zustimmung des PV ausgeführt.

## 0. Ausgangslage

- master und alle Rollen-Branches (`Joe/architect`, `Joe/creative-director`, `Joe/core-developer`, `Joe/Code-Reviewer`, `Joe/Project-Coordinator`) stehen auf `84c6443 Initial commit`, einem Commit ohne versionierte Dateien.
- Alle Dateien sind untracked in den Worktrees. Die Prüfsummen stehen in `docs/review/2026-12-08-abnahmepaket-index.md` (D01–D27).
- Kein Pfad kommt in zwei Rollen-Branches vor. Merge-Konflikte sind deshalb nicht zu erwarten.

## 1. Dateien und Commit-Inhalte je Rollen-Branch

| # | Branch | Commit-Inhalt (nur diese Pfade, einzeln mit `git add <pfad>`, nie `git add -A`) | Index | Commit-Nachricht (Vorschlag) |
|---|---|---|---|---|
| C1 | `Joe/architect` | `docs/adr/` (16 Dateien: README, 0001–0014, Anhang 0014) | D01–D16 | `docs(adr): ADR 0001-0014 accepted (2026-12-08)` |
| C2 | `Joe/creative-director` | `docs/design/` (5 Dateien) | D17–D21 | `docs(design): Grundkonzept, Leerzustaende, Artwork, Titelleiste, Druck/Halten` |
| C3 | `Joe/core-developer` | `docs/spikes/` (S2-plan, S3-toolchain, S4-epic-plan, S4-steam-fixtures) und `spikes/s4-steam-fixtures/fixtures/` (86 KB, anonymisiert), `expected.json`, `check_fixtures.py`, `make_fixtures.py` | D22–D26 | `docs(spikes): S3/S4-Berichte, S2/S4-Epic-Plaene, Steam-Fixtures` |
| C4 | `Joe/Code-Reviewer` | `docs/reviews/2026-12-08-titlebar-probe-security.md` | D27 | `docs(review): Sicherheitspruefung titlebar-probe` |
| C5 | `Joe/Project-Coordinator` | `docs/reports/` (Freigabe- und Abschlussbericht, `kickoff-archiv/`) und `docs/review/` (Index, dieser Plan) | – | `docs(coordination): Berichte, Abnahmeindex, Uebernahmeplan` |

**Nicht committen (bleibt untracked im Core-Worktree):**
- `spikes/s3-toolchain/`: Wegwerf-Code, etwa 1,3 GB mit `target/` und `node_modules/`, dazu `titlebar-probe.ps1`, das laut Code Reviewer **KEINE FREIGABE** hat.
- `spikes/s4-steam-fixtures/crate-eval/` (161 MB, Crate-Bewertung).
- `analyze_local_steam.py`: liest die echte Steam-Installation.
- `__pycache__/`.

**Abweichung von meiner Empfehlung im ersten Bericht:** Dort sollten die Fixtures nicht als Spike-Ordner nach master. ADR-0006 und die README verweisen jetzt aber auf genau den Pfad `core-developer/spikes/s4-steam-fixtures/fixtures/` und auf `check_fixtures.py::materialize`. Ich empfehle deshalb, die Fixtures unter diesem Pfad zu übernehmen. T1 verschiebt sie dann nach `crates/ichi-core/tests/fixtures/` und passt `expected.json` an, wie ADR-0006 es verlangt (Fall `field_variants`, `classification`). Die Alternative ist, die Fixtures erst mit T1 zu übernehmen. Dann zeigen die Verweise in ADR-0006 und der README bis dahin ins Leere. **Entscheidung beim PV.**

## 2. Prüfschritte vor jedem Commit (Coordinator)

1. `git status --short -uall` im Worktree: Es sind nur die Pfade aus Tabelle 1 gestaged.
2. Die SHA-256 jeder gestagten Datei stimmt mit dem Index überein. Weicht eine ab, wird nicht committet und der Index neu erstellt.
3. Auf master werden keine Commits gemacht, es gibt keinen Push ohne Freigabe, es wird kein Branch gewechselt.

## 3. Prüfung durch den Code Reviewer (je Commit C1–C5, vor dem Merge)

1. **Umfang:** Der Diff enthält nur die Pfade aus Tabelle 1. Es gibt keine Binärdateien außer den Platzhalterbildern der Fixtures, keinen Code außerhalb von `spikes/s4-steam-fixtures/*.py`, keine Lockfiles und keine Build-Ausgaben.
2. **Geheimnisse und Datenschutz:** Kein API-Key, keine SteamIDs (`7656119…`), keine Benutzerpfade (`C:\Users\<name>`), keine E-Mail-Adressen und keine Kontonamen. Eine Wiederholung von `check_fixtures.py` ist erlaubt, weil das Skript nur liest und keine GUI berührt.
3. **Integrität:** Die SHA-256 der Dateien im Commit stimmen mit dem Index D01–D27 überein.
4. **Konsistenz:** Die Querverweise zwischen ADRs, Design und Spikes zeigen auf Pfade, die nach dem Merge existieren.
5. **Grenzen:** Kein T1-Code, keine Produktionsstruktur (`crates/`, `src-tauri/`, `frontend/`) und keine CI-Dateien.
6. Ergebnis je Commit: FREIGABE, FREIGABE MIT AUFLAGEN oder KEINE FREIGABE. Ein Merge ist nur bei FREIGABE erlaubt.

## 4. Merge-Reihenfolge (nach Freigabe des PV und des Reviewers)

1. `Joe/architect` → master: zuerst, weil die ADRs die Grundlage für alles Weitere sind.
2. `Joe/creative-director` → master: Das Design verweist auf die ADRs.
3. `Joe/core-developer` → master: Die Spikes verweisen auf ADRs und Design.
4. `Joe/Code-Reviewer` → master.
5. `Joe/Project-Coordinator` → master: zuletzt, weil der Index den Endstand beschreibt.

Jeder Merge läuft mit `--no-ff`, damit die Herkunft je Rolle sichtbar bleibt. Nach jedem Merge prüfe ich `git log --oneline -1` und vergleiche die Prüfsummen auf master. Kein Force-Push und kein Rebase.

## 5. Erwarteter Zustand von master danach

```
docs/
  adr/            16 Dateien (D01–D16)
  design/          5 Dateien (D17–D21)
  spikes/          4 Dateien (D22, D23, D25, D26)
  reviews/         1 Datei   (D27)
  reports/         Freigabe-, Abschlussbericht, kickoff-archiv/ (4)
  review/          Abnahmeindex, Übernahmeplan
spikes/
  s4-steam-fixtures/  fixtures/ (11 Fälle), expected.json (D24), check_fixtures.py, make_fixtures.py
```

- Kein Code, keine Produktionsstruktur. T1 bleibt gesperrt.
- master hat 1 + 5 Merge-Commits über dem Initial-Commit. Alle Rollen-Branches können danach auf master nachgezogen werden, jeweils nur mit Freigabe.
- Die Worktrees bleiben getrennt. Der nicht committete Spike-Code bleibt untracked im Core-Worktree und kann später nach Freigabe gelöscht werden.

## 6. Benötigte Freigaben des PV

- F1: Commits C1–C5 wie in Tabelle 1.
- F2: Fixtures mit nach master oder erst mit T1 (Abschnitt 1).
- F3: Merges in der Reihenfolge aus Abschnitt 4, jeweils nach FREIGABE durch den Reviewer.
- F4: Push zum Remote, falls gewünscht. Derzeit ist kein Push geplant.

## 7. Ausführung (2026-12-08, nach Freigabe F1–F3 durch den PV; F4 Push nicht freigegeben)

| Commit | Branch | Hash | Dateien | Prüfsummen |
|---|---|---|---|---|
| C1 | `Joe/architect` | `57b31eaa648f291ef0d7e0ab34c397b7a108af94` | 16 | D01–D16 identisch (Worktree und Blob) |
| C2 | `Joe/creative-director` | `59eb0d67b2a348936cf65e08d9503df308f9699f` | 5 | D17–D21 identisch |
| C3 | `Joe/core-developer` | `4541e8a690dd6fadbef1785159da44c4d922921b` | 71 (4 Berichte/Pläne, expected.json, 2 Skripte, 64 Fixture-Dateien, Bilder 0 Byte) | D22–D26 identisch |
| C4 | `Joe/Code-Reviewer` | `42a6a429f9d65c9b92b698f3e80624ea5702ac4d` | 1 | D27 identisch |
| C5 | `Joe/Project-Coordinator` | `1489f5ce1df792e4893400ea46743c659b2b3053` | 8 (`docs/reports/`, `docs/review/`) | – |

Hinweise:
- **Zeilenenden:** Die systemweite Git-Konfiguration setzt `core.autocrlf=true`. Die Blobs enthalten den geprüften Inhalt. Ein Checkout kann aber CRLF in die Arbeitskopie schreiben. Die Verifikation auf master vergleicht deshalb die SHA-256 der rohen Blobs (`git cat-file blob <commit>:<pfad>`), nicht die der Arbeitskopie. **Korrektur (Befund F3 des Code Reviewers):** Eine frühere Fassung behauptete, der CRLF-Fixture-Fall (`field_variants/appmanifest_1033.acf`) sei im Blob von C3 erhalten. Das war falsch. Meine Prüfung lief über `git show`, und `git show` wendet die Zeilenende-Umwandlung an. Im Blob von C3 steht LF (0 CR statt 21). Behoben wird das durch den Folgecommit C3b mit `spikes/s4-steam-fixtures/.gitattributes` (`fixtures/** -text`), den der PV am 2026-12-08 freigegeben hat.
- Die Commits C3 und C4 tragen zusätzlich eine `Co-Authored-By`-Zeile. Das hat keine inhaltliche Wirkung. Ein Amend ist nicht freigegeben.
- Die Commits C1–C4 entstanden parallel auf getrennten Branches. Die vorgegebene Reihenfolge gilt für die Merges.

### Review und Merges

- Review C1–C5 (Code Reviewer, Bericht `Code-Reviewer/docs/reviews/2026-12-08-doku-uebernahme.md`):
  - C1: FREIGABE MIT AUFLAGEN
  - C2: FREIGABE MIT AUFLAGEN
  - C3: KEINE FREIGABE (F1 Import einer nicht übernommenen Datei, F2 CRLF-Verlust, F5 veraltete Aussage zum Prüfskript)
  - C4: FREIGABE
  - C5: FREIGABE MIT AUFLAGEN (F3)
  - Anonymisierung der Fixtures bestätigt.
- Auflage F4 (C1/C2): Verweise mit Worktree-Präfix (z. B. `core-developer/docs/...`) passen nach dem Merge nicht mehr. Sie werden nach den Merges in eigenen Folgecommits angeglichen.
- Merges nach master:
  - `7f079a4` (C1)
  - `42d9472` (C2)
  - Git-Status nach jedem Merge sauber.
- Der PV hat am 2026-12-08 die Folgecommits C3b (Core) und C5b (diese Korrektur) freigegeben. Danach folgen erneutes Review und die Merges Core → Reviewer → Coordinator.
