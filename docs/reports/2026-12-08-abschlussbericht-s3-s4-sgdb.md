# ICHI: Abschlussbericht S3/S4, SteamGridDB-MVP, Design (aktualisiert)

Stand: 2026-12-08, Runde 2 nach den PV-Entscheidungen · Project Coordinator · keine Commits, keine Merges, T1 gesperrt

Zugehörige Dokumente:
- `docs/review/2026-12-08-abnahmepaket-index.md`: alle Dokumente D01–D27 mit vollständiger SHA-256, Zeilenzahl, Änderungsvermerk und Ziel-Branch.
- `docs/review/2026-12-08-uebernahmeplan.md`: Übernahmeplan nach master.

## 1. Entscheidungen des PV (2026-12-08) und ihre Umsetzung

| Entscheidung | Umgesetzt in | Stand |
|---|---|---|
| **tauri-specta** freigegeben, RC-Risiko akzeptiert, mit Auflagen | ADR-0003 „Freigabe und Auflagen“, S3-Nachtrag | Alle Auflagen sind dokumentiert. |
| · exakte getestete Version, fest gepinnt | ADR-0003 | `tauri-specta =2.0.0-rc.29`, `specta =2.0.0-rc.28`, `specta-typescript =0.0.15`, `tauri =2.13.0`, Rust 1.97.0 (`rust-toolchain.toml`). Belegt aus Cargo.lock und package-lock.json. |
| · neuere RC geprüft | S3-Nachtrag, ADR-0003 | Kein neueres RC auf crates.io (crates.io- und GitHub-API, 2026-12-08). Die 126 unveröffentlichten Korrekturen auf main betreffen keinen genutzten Pfad. Neu bewerten, sobald rc.30 erscheint. Keine Git-Revisionen. |
| · reproduzierbare Generierung | S3-Nachtrag | Ohne GUI nachgewiesen: `cargo test --release --locked` 7/7, Bindings byte-gleich, `npm ci` und `tsc` ohne Fehler. |
| · CI erkennt Abweichungen | ADR-0003 | Pflicht-Job: Export als `#[test]`, `git diff --exit-code`, `tsc --noEmit`. Bei Abweichung schlägt der Job fehl. |
| · `ts-rs` als Rückfall, keine Auto-Updates | ADR-0003 | `ts-rs =12.0.1` dokumentiert. Kein Dependabot- oder Renovate-Automerge. |
| · neue Regeln für T1 | ADR-0003 | Keine Eventnamen mit `tauri://`, keine DTO-Namen Record/Exclude/Promise/ReturnType, kein `serde flatten` mit `Option`, keine 64-Bit-Integer. |
| **Native Titelleiste** im MVP | ADR-0009, ADR-0011, `titlebar.md`, `creative-foundation.md` | `decorations: true`, Fenster-Theme fest dunkel (`set_theme(Dark)`), keine eigenen Farben. Die Skizzen sind auf native Leiste mit Logo-Zeile umgestellt. Die eigene Titelleiste gibt es erst nach dem MVP mit eigener Freigabe. M2–M6 entfallen. |
| **Technische Komponenten** (228980 u. ä.) standardmäßig ausblenden | ADR-0004/0005/0006, `creative-foundation.md` §4.7, `empty-states.md` ES-3 | Feld `classification` (`game`/`technical`), das eine ID-Liste im Adapter setzt. Kein Löschen, kein Ausschluss. Ein Selektor in der UI filtert. Einstellung `show_technical_components` (Standard aus) unter Einstellungen › Darstellung, Badge „Technisch“, Zähler „Derzeit ausgeblendet: n“. |
| **Keine automatisierten GUI-Tests** bis zur Prüfung durch den Reviewer | Auftrag an den Core Developer, README | Eingehalten. Der Core Developer hat das Prüfskript weder ausgeführt noch geändert. |
| **M1** führt der PV selbst durch | ADR-0001, README | offen |
| **S2 und S4-Epic** getrennt planen | `S2-plan.md`, `S4-epic-plan.md` | Die Pläne liegen vor und sind nicht ausgeführt. Sie sind von T1 getrennt. |

## 2. Sicherheitsvorfall Titelleisten-Test: Prüfung durch den Code Reviewer

**Ergebnis: KEINE FREIGABE** für die Ausführung auf dem Arbeitsdesktop. Bericht: `Code-Reviewer/docs/reviews/2026-12-08-titlebar-probe-security.md` (D27). Der Reviewer hat nur gelesen und nichts ausgeführt.

| Frage des PV | Befund |
|---|---|
| Eingabewege | Nur systemweite: `keybd_event`, `mouse_event`, `SetCursorPos`, dazu `SetForegroundWindow` und `SetWindowPos`. |
| Eingaben nur ans Testfenster? | Nur teilweise. Das Fenster stammt vom selbst gestarteten Prozess, aber die Eingaben sind nicht daran gebunden. Bei Doppelklick und Ziehen gibt es Wettläufe, und eine Overlay-Ausnahme lässt fremde Ziele zu. |
| Sofortiger Abbruch bei falschem Fenster? | Nein. Ein falsches Verzeichnis oder ein fehlendes Fenster führt zum Abbruch. Aber **Alt wird an das aktive Fenster gesendet, bevor der Vordergrund geprüft wird.** Der `finally`-Block versetzt den Mauszeiger. Gegen einen veralteten Build, eine zweite Instanz oder einen Fokusverlust gibt es keinen Schutz. |
| Globale Ereignisse ausgeschlossen? | Nein. Win+Pfeil und Ziehen an den Bildschirmrand sind grundsätzlich systemweit. |
| Reproduzierbar ohne Benutzerinteraktion? | Nur isoliert, in Windows Sandbox oder einer VM mit Umgebungssperre (nicht verifiziert). Der Reviewer empfiehlt, den Eingabeteil zu entfernen und manuell zu prüfen. |

Pflichtauflagen des Reviewers:
1. Keine GUI-Eingabetests auf dem Arbeitsdesktop.
2. Vor einem isolierten Lauf die genannten Mängel beheben.
3. Kopfkommentar und S3-Bericht korrigieren.
4. Das nicht gefundene Single-Instance-Testskript vorlegen.
5. Den neuen Stand erneut prüfen lassen.

**Folge:** Die Sperre für automatisierte GUI-Tests bleibt. Für den MVP muss das Skript nicht repariert werden, weil die native Titelleiste M2–M6 überflüssig macht. Die mit [F] markierten Schritte im S2-Plan bleiben bis zu einer erneuten Freigabe gesperrt oder werden manuell ausgeführt.

## 3. Ergebnisse S3 und S4 (unverändert gegenüber Runde 1, mit Ergänzungen)

- **S3:**
  - Tauri 2.13.0, Single Instance nachgewiesen (M1 offen).
  - CSP korrigiert auf `http://ichi-img.localhost` und `http://ipc.localhost`.
  - Generator wie in Abschnitt 1.
  - Die eigene Titelleiste wurde nicht nachgewiesen. Das ist durch die PV-Entscheidung erledigt.
- **S4:**
  - Anonymisierte Fixtures, 11 Fälle. `check_fixtures.py` habe ich am 2026-12-08 erneut ausgeführt: alle Fälle PASS, ANONYMIZATION PASS.
  - `LastPlayed` 65 von 65 → `platform_last_played_at`.
  - Eigener VDF-Parser, `steamlocate` ausgeschlossen.
  - **Neu:** Die `removed`-Regel ist geschärft (ADR-0004/0006):
    - Eine nicht erreichbare Bibliothek oder eine Erkennung mit `NotInstalled`/`Error` ändert keinen Zustand.
    - Für Epic: Ein fehlender Manifest-Ordner bedeutet `NotInstalled`. Ein nicht lesbarer Ordner ist `MANIFESTS_UNREADABLE`. Nur ein vorhandener, lesbarer, leerer Ordner belegt die Abwesenheit.
  - Die bisherige Ausschlussliste ist durch die Klassifizierung ersetzt. `expected.json` (Fall `field_variants`) muss in T1 entsprechend angepasst werden.

## 4. ADR-0014 SteamGridDB (unverändert)

- Accepted mit Bedingungen.
- MVP: manuell, nur Desktop, Cache, Key im Credential Manager.
- Genau eine aktive manuelle Auswahl je Typ, über den Unique-Index `ux_artwork_manual`. Die Automatik überschreibt nie manuelle Auswahlen (T-INV-1 bis T-INV-7).
- Risiko für R2: Die Nutzungsbedingungen von SteamGridDB (OA-1, OA-2, OA-3, OA-7).

## 5. Konsistenzprüfung aller Dokumente (Coordinator, 2026-12-08)

Geprüft wurden alle 27 Dokumente. Geändert gegenüber Runde 1 sind 12 Dateien, genau die von den Rollen gemeldeten: D03–D06, D09, D11, D16, D18–D22.

| Prüfung | Ergebnis |
|---|---|
| `decorations:false` oder eigene Leiste als MVP-Soll | Kein Treffer. Die Reste in `titlebar.md` §2 und §4 sind als „nach dem MVP“ gekennzeichnet. |
| Bild-URL `ichi-img://` in Design-Dokumenten | Kein Treffer. In ADR-0010/0011 nur als bewusste Erklärung der Form, die der Handler sieht. |
| Filterort für technische Komponenten | Einheitlich: Selektor in der UI. Der frühere Text „Filter im Core“ ist in ADR-0004 und der README ausdrücklich ersetzt. |
| Ausschlussliste (Tools) | In ADR-0006 durch die Klassifizierung ersetzt. Die „Ausschlussliste“ in ADR-0007 betrifft Prozesse und ist ein anderes Thema. |
| `removed` bei nicht erreichbarer Bibliothek | Der Widerspruch in ADR-0004 ist behoben (siehe Abschnitt 3). |
| Statuszeilen ADR 0001–0014 | Alle Accepted. Erfüllte und offene Bedingungen stehen datiert in der jeweiligen Statuszeile. |
| E1–E8, D1–D4 gegen Design | Der CD meldet keinen Widerspruch. `interaction-press-hold.md` §9 ist als historisch markiert und durch `creative-foundation.md` §14 ersetzt. §§0–8 bleiben verbindlich. |
| „Entwurf“ als ADR-Status | Kein Treffer. |

**Hinweis, nicht blockierend:** Der Wortlaut der Einstellung („Nur im Desktop-Modus“) und AK-TC6/AK-TC7 setzen die Vorschläge O-TC1 und O-TC2 voraus. Sie sind ausdrücklich als „gilt, solange nicht anders entschieden“ gekennzeichnet. Bis zu deiner Entscheidung behandeln die ADRs technische Einträge beim Start und bei Sessions wie Spiele. UI und ADR weichen hier bewusst bis zur Entscheidung voneinander ab.

**Nicht geprüft:** Jede Zeile aller 27 Dokumente erneut von Hand. Geprüft habe ich gezielt die geänderten Stellen und die Querverweise. Die ADRs 0001, 0002, 0007 und 0008 sind seit meiner Vollprüfung in Runde 1 unverändert, belegt durch die Prüfsummen.

## 6. Offene Punkte für den PV

**Produktentscheidungen:**
1. **O-TC1:** Technische Komponenten im Fullscreen nie anzeigen? Vorschlag des CD: ja.
2. **O-TC2 / RQ-TC3:** Kein Start für technische Komponenten? Bei ja lehnt der Core den Start mit `LAUNCH_NOT_SUPPORTED` ab. Werden für sie Sessions erfasst? Vorschlag des CD: kein Start.
3. **O-TC3:** Kann der Nutzer eine Fehlklassifizierung korrigieren? Vorschlag: nicht im MVP.
4. **O-TC4:** Klassifizierungskriterien über die ID-Liste hinaus, etwa Namensmuster?
5. Behandlung von DLC und Epic-Tools, zusammen mit S4-Epic.
6. Weiterhin offen: Kollisionsprüfung `com.ichi.gaminghub` und Mutex (D3), „Spielzeit-Verlauf löschen“, die CD-Fragen O-5, O-9, O-12, O-14, O-15, O-ES1 bis O-ES3, O-AW3, O-AW4.

**Rechtliches und Freigaben:**

7. R1-Vermerk für ADR-0013 #15 (SteamGridDB).
8. R2 je Quelle; Epic-Auslieferung gesperrt.
9. Klärung mit SteamGridDB (OA-1, OA-2, OA-3, OA-7).

**Manuell:**

10. **M1** (Start aus dem Explorer, Vordergrund). Ist eine blinkende Taskleiste allein akzeptabel?

**Git (Übernahmeplan):**

11. F1 Commits C1–C5.
12. F2 Fixtures jetzt oder mit T1 nach master.
13. F3 Merges.
14. F4 Push.

**Technisch offen (blockiert T1 nicht):**
- S2 nach Plan, mit [F]-Schritten erst nach erneuter Freigabe durch den Reviewer.
- S4-Epic nach Plan.
- S1.
- Grenzwerte des Parsers [A].
- `set_fullscreen` bei Multi-DPI.
- Beobachtung von tauri-specta rc.30.
- Die Mängel am Prüfskript, falls es je wieder laufen soll.

## 7. Auswirkungen auf T1

- Alle technischen T1-Voraussetzungen 1–6 laut README sind erfüllt. Darunter Generator, Pin und RC-Prüfung.
- **T1 bleibt gesperrt** bis Voraussetzung 7: deine ausdrückliche Freigabe.
- Für T1 ist neu:
  - die Spalte `classification` in Migration 0001
  - `isTechnical` und `hidden` in `GameDto` / `library_list`
  - Selektortests
  - die angepasste `expected.json`
  - die neuen `removed`-Regeln und Fehlercodes
  - die Pins und der CI-Job „generierte Typen aktuell“
  - die Regeln für DTO- und Eventnamen
- O-TC1 bis O-TC3 betreffen T1 nicht, solange T1 keinen Start und keine Sessions umsetzt.
- Die LastPlayed-Gegenprobe aus S2 sollte laufen, bevor T1 abgeschlossen wird. Den Start von T1 blockiert sie nicht.

## 8. Nächste Schritte

1. **PV:** Entscheidungen 1–4 aus Abschnitt 6, die übrigen nach Bedarf.
2. **PV:** M1 durchführen.
3. **PV:** F1 bis F3 aus dem Übernahmeplan. Danach Commits je Rolle, Prüfung durch den Reviewer und Merges in der Reihenfolge Architect → CD → Core → Reviewer → Coordinator.
4. **Core, nach Freigabe:** S4-Epic und die manuellen Teile von S2, getrennt von T1.
5. **PV:** Gesonderte Freigabe von T1.
