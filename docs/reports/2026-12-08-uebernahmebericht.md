# ICHI: Bericht zur Dokumentationsübernahme nach master

Stand: 2026-12-08 · Project Coordinator · Freigaben F1–F3 des PV; F4 (Push) nicht freigegeben, kein Remote.

## Commits auf den Rollen-Branches

| Nr | Branch | Commit | Inhalt | Review (Code Reviewer) |
|---|---|---|---|---|
| C1 | Joe/architect | `57b31eaa648f291ef0d7e0ab34c397b7a108af94` | 16 ADR-Dateien | FREIGABE MIT AUFLAGEN (F4) |
| C2 | Joe/creative-director | `59eb0d67b2a348936cf65e08d9503df308f9699f` | 5 Design-Dokumente | FREIGABE MIT AUFLAGEN (F4) |
| C3 | Joe/core-developer | `4541e8a690dd6fadbef1785159da44c4d922921b` | 4 Spike-Dokumente, Fixtures, Skripte | zunächst KEINE FREIGABE (F1, F2, F5) |
| C3b | Joe/core-developer | `329b05f00328a50f62b552452632319bafcd61ee` | Korrektur F1/F2/F5 (PV-Freigabe 2026-12-08) | C3+C3b: FREIGABE MIT AUFLAGEN |
| C4 | Joe/Code-Reviewer | `42a6a429f9d65c9b92b698f3e80624ea5702ac4d` | Sicherheitsprüfung titlebar-probe | FREIGABE (eigener Commit; Umfang und Prüfsumme zusätzlich vom Coordinator geprüft) |
| C5 | Joe/Project-Coordinator | `1489f5ce1df792e4893400ea46743c659b2b3053` | Berichte, Index, Übernahmeplan | FREIGABE MIT AUFLAGEN (F3) |
| C5b | Joe/Project-Coordinator | `52c0429890f331b5d23cc678a3836e0482e78a90` | Korrektur F3, Index D22 | C5+C5b: FREIGABE MIT AUFLAGEN (F6) |

Review-Bericht: `Code-Reviewer/docs/reviews/2026-12-08-doku-uebernahme.md`. Er ist noch untracked; der Commit braucht eine eigene Freigabe.

## Merges nach master (Reihenfolge wie vorgegeben, jeweils `--no-ff`)

| # | Merge-Commit | Quelle | Git-Status danach |
|---|---|---|---|
| 1 | `7f079a4eed416f6d1a5a401247fe23084aea8641` | Joe/architect | sauber |
| 2 | `42d9472a702d6d513f2bc197e7b4c4d3d9d0da4b` | Joe/creative-director | sauber |
| 3 | `9cd08d972ff28aea329ae2e4c163766293062780` | Joe/core-developer | sauber |
| 4 | `06914c7f081684366790f2feeeb38245e744ad6e` | Joe/Code-Reviewer | sauber |
| 5 | `1f3d7c84b1a6c21ec749a663cb22bbb3da97247c` | Joe/Project-Coordinator | sauber |

## Verifikation auf master (`1f3d7c8`)

- **27/27 Dokumente** des Index (D01–D27) liegen auf master. Die SHA-256 der rohen Blobs stimmt bei allen.
- **102 versionierte Dateien:**
  - `docs/adr` (16), `docs/design` (5), `docs/spikes` (4), `docs/reviews` (1), `docs/reports` (6), `docs/review` (2)
  - `spikes/s4-steam-fixtures` (68: 64 Fixture-Dateien, `expected.json`, `check_fixtures.py`, `make_fixtures.py`, `.gitattributes`)
- **Nicht übernommen (bestätigt):** `spikes/s3-toolchain/` (inklusive `titlebar-probe.ps1`), `crate-eval/`, `analyze_local_steam.py`, `__pycache__`/`.pyc`, `node_modules`, `target`, Lockfiles, ausführbare Dateien. Die Fixture-Bilder haben alle 0 Byte.
- **Keine personenbezogenen Daten im Inhalt:** kein Benutzername, keine E-Mail-Adresse, keine SteamID. Die Autoren-E-Mail steht nur in den Commit-Metadaten.
- **CRLF-Testfall** `appmanifest_1033.acf`: 21 CR im Blob und in der Arbeitskopie von master.
- **Anonymisierung:** Der Reviewer bestätigt sie; `check_fixtures.py` aus einem `git archive`-Export ergibt 11/11 PASS und ANONYMIZATION PASS.
- **Zustand von master:** Arbeitsstand sauber (`git status` leer), kein Remote, kein Stash.

## Auflagen, die nach dem Merge folgen (nicht blockierend)

- **F4:** Verweise mit Worktree-Präfix (z. B. `core-developer/docs/...`) in ADRs und Design auf die Pfade in master umstellen. `S4-steam-fixtures.md` Zeilen 24/37/196 betrifft das ebenfalls (danach D23 im Index aktualisieren).
- **F6:**
  - `uebernahmeplan.md:90` nennt die Ursache meines Prüffehlers falsch. Laut Reviewer liefern `git show` und `git cat-file blob` hier dieselben Bytes; die Ursache ist ungeklärt.
  - `S3-toolchain.md:99` erwähnt die vorab gesendete Alt-Taste nicht.

## Danach

Die Branches `Joe/core-developer`, `Joe/frontend-dev`, `Joe/QA-Engineer` und `Joe/Project-Coordinator` sind per Fast-Forward auf `1f3d7c8` gebracht. Damit ist T1 nach der Freigabe des PV wirksam.
