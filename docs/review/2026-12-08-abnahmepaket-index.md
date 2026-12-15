# ICHI Abnahmepaket: Dokumentenindex und Prüfsummen

Stand: 2026-12-08, Runde 3 (nach den PV-Entscheidungen O-TC1–O-TC4 und M1; D22 aktualisiert nach Folgecommit C3b `329b05f`). Algorithmus: SHA-256 über den rohen Git-Blob (`git cat-file blob <commit>:<pfad>`), der vor den Commits dem Dateiinhalt auf der Platte entsprach. Nach einem Checkout kann `core.autocrlf` die Arbeitskopie abweichend schreiben. Basis: %USERPROFILE%/orca/workspaces/ICHI/. Alle Dateien sind untracked; Ziel-Branch = Rollen-Branch des Worktrees.

"geändert" vergleicht mit Runde 2.

| Nr | Datei (relativ zur Basis) | Zeilen | SHA-256 | geändert | Ziel-Branch |
|---|---|---|---|---|---|
| | **Kernpaket (24 Dokumente)** | | | | |
| D01 | `architect/docs/adr/0001-architekturstil-und-prozessmodell.md` | 94 | `2ae5ef2c70fb92670b21d23536b4c9c70569f19b03e7c7e28592cd5b2e8a0d16` | ja | Joe/architect |
| D02 | `architect/docs/adr/0002-repository-und-crate-struktur.md` | 47 | `7a8f172aa36aa1ef13c1174ddc5cefb6a6d4b041562655e13d34e1ea70025d80` | nein | Joe/architect |
| D03 | `architect/docs/adr/0003-ipc-vertrag-und-typ-sharing.md` | 106 | `d497b81efaaf8d81a82470ec2725813d6e652087bcb5904244e49e148609b7d7` | ja | Joe/architect |
| D04 | `architect/docs/adr/0004-domaenenmodell-und-identitaet.md` | 154 | `84e1a1f3f39cc07d9222ee147a76e6687a68c56c0e77196e9e20940532901b5d` | ja | Joe/architect |
| D05 | `architect/docs/adr/0005-persistenz-und-migrationen.md` | 62 | `c22cc500bf8b117abf8cde4f95344a70e259f53f369d565498d87669a1bea285` | ja | Joe/architect |
| D06 | `architect/docs/adr/0006-plattformadapter-und-fehlerisolation.md` | 118 | `0e51ec7ff8939e32490881857f06f51fe55c931fb4ffbc5b34a357f363272031` | ja | Joe/architect |
| D07 | `architect/docs/adr/0007-launch-session-tracking-und-spielstatus.md` | 97 | `80b8fe05c5e231bb6515bdea69c9c2eb3a199d86514d7649e283112e0e1be569` | ja | Joe/architect |
| D08 | `architect/docs/adr/0008-controller-input.md` | 100 | `706aabccf72929a1ac76da4365e62318b2aa79a22bbf9eb5b9854021a98ea510` | nein | Joe/architect |
| D09 | `architect/docs/adr/0009-fenster-und-moduswechsel.md` | 69 | `be238090ec2c5eac77ceae16f4114fa385559bfe3018bfc24f44ef1c9ef74025` | nein | Joe/architect |
| D10 | `architect/docs/adr/0010-artwork.md` | 88 | `f56a491f1a7ddc29543e4d050717c179210c2d5e26ce01005d09b8ea28fa9f55` | nein | Joe/architect |
| D11 | `architect/docs/adr/0011-sicherheitsmodell.md` | 58 | `81e859813d934cbd7defbe3c28f6534d1b71dbe35ecfd219c24d01e4ed690110` | nein | Joe/architect |
| D12 | `architect/docs/adr/0012-logging-und-diagnose.md` | 29 | `085b7b59a45c1c6ea32bcf34ecb40648e1ca40d17f061193ccfa7085b67bc040` | nein | Joe/architect |
| D13 | `architect/docs/adr/0013-integrationsgrenzen.md` | 68 | `af48779c33b0fd12565ffcbb83fd89f59833bccc38f3228443568a00a354d679` | nein | Joe/architect |
| D14 | `architect/docs/adr/0014-anhang-steamgriddb-pruefung.md` | 59 | `e91068d7d9226fb61a3e6b097326929c7255be8e7b2315904d6a5a10b19e38b3` | nein | Joe/architect |
| D15 | `architect/docs/adr/0014-steamgriddb-artwork-provider.md` | 185 | `137fdf8703dcd511e22016dd112455f617a2191a9c57fe2c7ee59200ea78cd5f` | nein | Joe/architect |
| D16 | `architect/docs/adr/README.md` | 188 | `74eb525085c4afb75f9112d78650574c6a1b6ec4b9150f32667c5e4e071d2907` | ja | Joe/architect |
| D17 | `creative-director/docs/design/artwork-change.md` | 479 | `2f1db7f1f926ba76324561279eb5471e4c729a39e58716a7ef14624a6671dc04` | nein | Joe/creative-director |
| D18 | `creative-director/docs/design/creative-foundation.md` | 1278 | `ce1fbdbb2e4814742e38f5ba2b2d2557ed8bb743bcbfd820f778102bff04a403` | ja | Joe/creative-director |
| D19 | `creative-director/docs/design/empty-states.md` | 272 | `e416486db1c4fad2caaf6872b5aaf274ccd18a84af3bd3d5542edf1776905d1d` | ja | Joe/creative-director |
| D20 | `creative-director/docs/design/interaction-press-hold.md` | 374 | `719ae62ecf05aa3814d6b6f63a73e6a7fedc847b94f43f837bd60a3a107eb724` | nein | Joe/creative-director |
| D21 | `creative-director/docs/design/titlebar.md` | 148 | `b9ab8377f4f44e4d292028a52910730d2723fa34942de1bd9264711640e09ab3` | nein | Joe/creative-director |
| D22 | `core-developer/docs/spikes/S3-toolchain.md` | 273 | `b36bdc93de318c3450ea4ecfdda143fdb126007f1a4fa6b6458f4045ad777b71` | ja (C3b) | Joe/core-developer |
| D23 | `core-developer/docs/spikes/S4-steam-fixtures.md` | 196 | `c58f8e05ece887fe10a95e9ffaba566df45d86d31ac8327e89a30634c361707a` | nein | Joe/core-developer |
| D24 | `core-developer/spikes/s4-steam-fixtures/expected.json` | 68 | `387c4c1c28f64e73d511444cbf34f168179406ed971219b299cf9eee8bbe82b8` | nein | Joe/core-developer |
| | **Neu in Runde 2 (3 Dokumente)** | | | | |
| D25 | `core-developer/docs/spikes/S2-plan.md` | 84 | `06111dfc3b1fbe7939300b05a254a025bed34e4b41e21207973e0d571e54ca98` | nein | Joe/core-developer |
| D26 | `core-developer/docs/spikes/S4-epic-plan.md` | 73 | `29f5a007291a71448741b9a48d072d0017a502efa54d62946f354add98f7bd0c` | nein | Joe/core-developer |
| D27 | `Code-Reviewer/docs/reviews/2026-12-08-titlebar-probe-security.md` | 130 | `8fb945df4d3f45efa65f42965c94b47b37bce48995c1ed17d10e49926f29ca83` | nein | Joe/Code-Reviewer |
