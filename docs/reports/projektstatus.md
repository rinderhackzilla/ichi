# ICHI – Projektstatus

Stand: 2026-12-15 (Ausbau auf Branch `claude/complete-hub`; übriger Inhalt Stand 2026-12-09) · master `cf63ee3` · gepflegt vom Project Coordinator. Verweist auf ADRs und Berichte, kopiert sie nicht.

## Kurzlage
T1 ist abgenommen, S2 mit dokumentierten Einschränkungen abgeschlossen. Laufende Phase: Spezifikation und Vorbereitung von T2 „Launch und Session-Tracking“. Die Entscheidungen des PO zur T2-Vorbereitung sind getroffen; Rollen-Commits laufen, danach Prüfung und Übernahme nach master. **T2a ist noch nicht freigegeben.** Kein Remote, kein Push.

## Ausbau zum Gaming-Hub (Branch `claude/complete-hub`, 2026-12-15)
Auftrag des PO vom 2026-12-14: Design stark überarbeiten, weitere Plattformen, Marktdaten, kombinierte Freundesliste, alles für ein vollständiges System; ohne Rückfragen, Abnahme am Morgen. Noch nicht nach master übernommen.

| Bereich | Stand | Verweis |
|---|---|---|
| Lokale Quellen Ubisoft Connect, EA app, Battle.net | umgesetzt, Unit-Tests | ADR-0018, `docs/licenses/THIRD_PARTY.md` |
| Marktdaten (Spieler gerade, bester Preis, Tiefstpreis) | umgesetzt, Parser-Tests | ADR-0019 |
| Kombinierte Freundesliste | umgesetzt für Steam; andere Plattformen gesperrt bzw. ohne Konto | ADR-0020 |
| Design: Desktop-Modus, Vollbild im Big-Picture-Stil, Themes, Akzentfarben, Glas abschaltbar | umgesetzt, zweite Design-Runde nach den Zusatzfunktionen | ADR-0017 |
| Zusatzfunktionen: Statistik, Schnellsuche (Strg+K), Zufallsspiel, Hinweise bei Freunde-Aktivität, Angebote auf der Startseite | umgesetzt, Tests | – |
| Einstellungen in sieben Bereichen mit Gruppen; Schriftgröße, Bewegung reduzieren, erste Seite, Freunde-Hinweise, Store an/aus; Tastenkürzel-Übersicht (`?`) | umgesetzt, Tests | ADR-0017 |
| Spiele auf ihrer Seite ausblenden (mit Rückgängig), Spielverlauf je Spiel, Aktivität der letzten 28 Tage in der Statistik | umgesetzt, Tests | ADR-0017 |
| Module nach Decky-/CSS-Loader-Vorbild: Gratis-Spiele (GamerPower), Sammlungen (Spielseite, Bibliotheksfilter, Regale), Spielvorschläge, Klänge im Vollbild, Themes Catppuccin und Rosé Pine, Ecken, leuchtender Fokus; Einstellungen → Module | umgesetzt, Tests; GamerPower live ungeprüft | ADR-0021 |
| Soundpakete mit Menümusik im Vollbild, Seiten aus schaltbaren und sortierbaren Abschnitten, Plattform-Logos mit „Auch in deiner Bibliothek“ | umgesetzt, Tests; Sound nur unter Windows prüfbar; HowLongToBeat am 2026-12-15 entfernt | ADR-0022 |
| Direkter Exe-Start je Plattform | geprüft; Empfehlung „Launcher behalten“ (Option 1), nicht vom Nutzer bestätigt; bestehende Launcher-Regel gilt | `docs/reports/2026-12-15-direktstart-exe.md` |

**Gewählte Standards (PO-Freigabe 2026-12-14, 23:39):** Theme `graphite`, Akzent `blue`, Glas an (abschaltbar über „Transparenz reduzieren“), Marktdaten aus (Integration 2026-12-15), Preise in US-Dollar (CheapShark), Freunde-Hinweise höchstens drei je Aktualisierung, Zufallsspiel nur aus installierten, startbereiten Spielen (lange nicht gespielte werden bevorzugt), Statistik: „Lange nicht gespielt“ ab 90 Tagen, „Neu“ bis 30 Tage; Schriftgröße normal, Bewegung reduzieren aus, erste Seite im Desktop-Modus „Start“, Freunde-Hinweise aus (Integration 2026-12-15), Store an, Spielverlauf zeigt die letzten sechs Sitzungen des letzten Jahres. Module (ADR-0021): Gratis-Spiele aus (Integration 2026-12-15), Sammlungs-Regale an, Vorschlagsart „Gemischt“, Klänge aus, Ecken Standard, leuchtender Fokus aus. ADR-0022: Soundpaket „ICHI“, Klänge 60 %, Menümusik aus (40 %), Plattform-Logo auf Covern an, Seiten in Standardreihenfolge.

**Prüfstand unter Linux:** Frontend 184/184 Tests, `tsc` und `vite build` sauber; `ichi-core` 140 bestanden, 40 Fehlschläge wie vor dem Ausbau (Windows-spezifisch); `ichi-app` 27 bestanden, 4 Fehlschläge wie vor dem Ausbau; Windows-Cross-Check (`x86_64-pc-windows-gnu`) sauber.

**Nur auf Windows prüfbar:** Registry-Leser und Starts der neuen Launcher, Launch-URIs, WebView2-Darstellung inklusive Glas, Live-Abrufe (Steam, CheapShark, Freunde), Controller mit echter Hardware.

**Entschieden 2026-12-15:** ADR-0017 bis ADR-0020 angenommen; Marktdaten, Gratis-Spiele und Freunde-Hinweise sind standardmäßig aus (Integration 2026-12-15); GOG- und Epic-Freunde bleiben auch nach der Freigabe draußen (eingebettete Client-Secrets gehören Epic/GOG, siehe ADR-0020). Sammlungen sind mit ADR-0021 umgesetzt. Nicht begonnen: weitere Quellen (Amazon Games, itch.io).

## Meilensteine
| Meilenstein | Stand | Quelle |
|---|---|---|
| T1 Walking Skeleton Steam | abgeschlossen und abgenommen (2026-12-08) | `docs/reports/T1-fortschritt.md`, `docs/qa/T1-pruefbericht.md` |
| S1 Controller-Input | offen, nicht begonnen; übernimmt den Controller-Teil der Launch-Abnahme (C1) | ADR-0008 |
| S2 Launch und Sessions | abgeschlossen mit dokumentierten Einschränkungen (2026-12-09; Steam und Epic je n=1) | `docs/spikes/S2-launch.md`, ADR-0007 |
| S3 Toolchain | abgeschlossen; offen nur M1 (manuell, PO) | `docs/spikes/S3-toolchain.md` |
| S4 Steam-Fixtures | abgeschlossen; Epic-Teil offen | `docs/spikes/S4-steam-fixtures.md`, `docs/spikes/S4-epic-plan.md` |
| R-05 Forbidden-API-Check | lokal vorhanden; CI-Teil offen | `scripts/check-forbidden-apis.ps1` |
| T2 Launch und Session-Tracking | Spezifikation und Vorbereitung | ADR-0007, ADR-README Abschnitt T2 |

## Aktuelle Phase: T2-Vorbereitung
| Paket | Verantwortlich | Stand | hängt ab von |
|---|---|---|---|
| ADR-0003/0004/0007/0008 und T2-Spezifikation | Architect | committet; Review-Auflagen (nur Text) als Folgecommit | – |
| Zustände und Texte (`docs/design/launch-states.md`) | Creative Director | committet, Review freigegeben | Spezifikation |
| R-03 (`installdir` einzelner Ordnername) | Core Developer | committet, Review freigegeben | – |
| R-04 (Backup-Rotation ohne falschen Nur-Lese-Modus) | Core Developer | committet, Review freigegeben | – |
| T2-Prüfplan (`docs/qa/T2-pruefplan.md`) | QA | committet; Review-Auflagen (nur Text) als Folgecommit | Spezifikation |
| Übernahme nach master | Project Coordinator | nach Diff-Prüfung und PO-Freigabe | alle oben |
| T2a Core | Core Developer | **nicht freigegeben** | R-03, R-04, Spezifikation auf master |
| T2b Frontend | Frontend Developer | nicht freigegeben | T2a (generierte Typen) |

## PO-Entscheidungen T2 (2026-12-09)
Die Kürzel T2-E1 bis T2-E4 gelten nur für diese Runde; sie sind nicht die Produktentscheidungen E1–E8 vom Kickoff.
- T2-E1: T2 wird mit Maus und Tastatur abgenommen; Controller-Auslösung (C1) gehört zu S1/Folgeaufgabe.
- T2-E2: minimales strukturiertes Logging für Start, Prozesserkennung, Session-Lifecycle, Timeout, Fokuswechsel, Recovery als Teil von T2a; nicht ganz B-04.
- T2-E3: Umklassifizierung während „startet“ oder aktiver Session gesperrt (`GAME_BUSY`).
- T2-E4: zentrale Projektübersicht `docs/reports/projektstatus.md` (dieses Dokument); kein PRD vorerst.
- O-T2-1 bis O-T2-5, A1/A2, O-LS1 bis O-LS6, B1: Empfehlungen angenommen. Kurzfassung: Epic-Startweg in T2, Abnahme von Kriterium 2 mit dem Epic-Adapter; keine lokalen Spiele, keine Umklassifizierungs-UI und keine Vordergrund-Einstellung in T2; Schnellstart per Doppelklick/Ctrl+Enter; Doppelstart mit `GAME_BUSY`; Start auch bei Nur-Lese-DB ohne Session; Beschriftungen nach `creative-foundation.md` §4.7.1.

## Abnahmekriterien T2
Verbindlich in ADR-0007 „Konsequenzen“ (Kriterien 1–7, Controller-Kriterium C1 separat). Prüfung manuell durch den PO nach `docs/qa/T2-pruefplan.md`, keine GUI-Automatisierung.

| Kriterium | Inhalt (Kurz) | Stand |
|---|---|---|
| 1 | Steam-Kaltstart, 90 s bis `running` | offen |
| 2 | Epic-Start über URI | verschoben auf Epic-Adapter-Aufgabe |
| 3 | Langzeitverhalten ≥ 10 min | offen |
| 4 | „Zum Spiel wechseln“ mit Maus/Tastatur, auch minimiert | offen |
| 5 | Vordergrund nach Spielende | offen |
| 6 | Externer Start erkannt | offen |
| 7 | Spiel übersteht Schließen und Absturz von ICHI, Recovery | offen |
| C1 | „Zum Spiel wechseln“ per Controller | S1/Folgeaufgabe |

## Offene Themen
- ADR-0004 `LastPlayed`: Start- oder Endzeit und Verhalten bei Start im Steam-Client offen (für MVP nicht erforderlich).
- O-TC5b (manuelle Wahl aufheben, wenn sie der automatischen gleicht): offen.
- S4 Epic-Teil und Epic-Adapter: nicht beauftragt.
- ADR-0013: R2-Freigaben je Quelle vor Release.
- ADR-0014: Nutzungsbedingungen SteamGridDB (OA-1) vor R2 klären.
- ADR-0005: Kollisionsprüfung `com.ichi.gaminghub`.
- Aus S2 offen: lokale Spiele, exklusives Vollbild, Anti-Cheat, praktischer Stub-Übergang.

## Backlog-Kurzliste
| ID | Inhalt | Priorität |
|---|---|---|
| B-03 | Store-Öffnungsfehler ohne Hinweis; beschädigte DB nie automatisch löschen oder überschreiben | behoben 2026-12-14 (Fehlerdialog, DB unverändert; Hinweistext ohne CD-Abnahme) |
| B-04 | Logging (über den T2-Umfang hinaus) | vor Beta |
| B-05 | altes `libraryfolders`-Format | Backlog |
| R-03 | `installdir` prüfen | in Arbeit (T2-Voraussetzung) |
| R-04 | Backup-Rotation | in Arbeit (vor Migration 0002) |
| R-05 | Pflichtprüfungen als CI | CI-Teil offen |

## Git-Stand
- master `cf63ee3`, sauber. Seit 2026-12-14 auf GitHub: `main` ist ein Snapshot-Commit `e6e6e18` (Stand von `Joe/ui-store`, ohne Historie), darauf der Ausbau-Branch `claude/complete-hub`.
- Nicht nach master: Spike-Code (`spikes/`), Branch `Joe/QA-Engineer` als Ganzes (ältere Commits mit Benutzerpfad), S2-Prober und Messdaten.
- Zur PO-Freigabe vorgelegt: `9bd8f43` (R-05-Paketliste) und `d0eb049` (T1-Prüfplan-Verweis), jeweils nur per Cherry-Pick.
- Bekanntes Risiko: Benutzerpfad in älteren Commits von `Joe/QA-Engineer` und in vier Orca-Checkpoint-Refs; nur lokal, nicht löschen (PO 2026-12-09). Niemals `--all`, `--mirror` oder `refs/orca/*` pushen.

## Entscheidungsprotokoll
| Datum | Entscheidung | Verweis |
|---|---|---|
| 2026-12-08 | E1–E8, D1–D4, SteamGridDB-MVP, O-TC1–O-TC4, M1 | Kickoff-Bericht, ADR-0004, ADR-0014 |
| 2026-12-08 | T1 abgenommen; B-03 Beta-Blocker | `docs/reports/T1-fortschritt.md` |
| 2026-12-09 | R-05 freigegeben; QA-Branch und Checkpoints nicht löschen | dieser Bericht |
| 2026-12-09 | S2 abgeschlossen mit Einschränkungen; ADR-0007 Kriterien 1–6 und Schließen/Absturz | `docs/spikes/S2-launch.md`, ADR-0007 |
| 2026-12-15 | Exe-Direktstart: Option 1 empfohlen (nicht vom Nutzer bestätigt); bestehende Launcher-Regel bleibt | `docs/reports/2026-12-15-direktstart-exe.md` |
| 2026-12-14 | Ausbau zum Gaming-Hub, Design-Regeln aus creative-foundation §2.4 (Glas, Freunde, Steam-Nähe) aufgehoben | ADR-0017 bis ADR-0020 |
| 2026-12-15 | Blocker aufgehoben, ADR-0017 bis ADR-0020 angenommen, Online-Module Standard aus | ADR-0019, ADR-0020 |
| 2026-12-15 | Keine Plugin-Laufzeit; Decky-/CSS-Loader-Ideen als eingebaute Module (Gratis-Spiele, Sammlungen, Vorschläge, Klänge, Stil-Patches) | ADR-0021 |
| 2026-12-09 | T2: T2-E1–T2-E4, O-T2-1–5, A1/A2, O-LS1–6, B1; T2a noch nicht freigegeben | dieser Bericht |
