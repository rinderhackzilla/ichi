# Spike S2 – Bericht: Launch, Session-Zuordnung, LastPlayed, Fokus

- Stand: 2026-12-09 (**abgeschlossen**; PO-Entscheidungen W1–W3 und 7, E1-Abschlusskorrektur, PO-Abschlussentscheidung und ADR-0007-Freigabe eingearbeitet) · Rolle: Core Developer · Grundlage: Session 0, Session 1 (S2), E1 erster Lauf und E1-Wiederholungslauf mit Fokus-Aufzeichnungen, Plan `docs/spikes/S2-plan.md`
- Stichprobe nur als Kürzel; die Zuordnung zu Titeln, AppIDs und Pfaden bleibt beim PV. Rohdaten liegen nur lokal in `spikes/s2-launch/out/` (git-ignoriert).
- **Status:** Steam-Aussagen an **einem** Spiel (S2, n=1) bestätigt. Epic-Zuordnung, Fenstererkennung und Sitzungsende an **einem** Spiel (E1, n=1) in einer regulär abgeschlossenen Sitzung bestätigt; **ohne Startmarker** und mit sehr kurzer Laufzeit (siehe „E1, Wiederholungslauf“). Der Fokus-Test lief außerhalb der gemessenen Sitzung und mehrfach; er ist nur ein eingeschränkter Hinweis. **S2 ist mit dokumentierten Einschränkungen abgeschlossen (PO-Entscheidung vom 2026-12-09).** Der S2-Nachtrag in ADR-0007 ist fachlich freigegeben (siehe „ADR-0007-Nachtrag“ und „Abschlusskriterien“).

## Reduzierter Testumfang (S2 + E1) – Begründung
- Geplant waren 5 Steam-, 3 Epic- und 2 lokale Spiele. Durchgeführt wurden nur **S2** (Steam) und **E1** (Epic; erster Lauf unvollständig, Wiederholungslauf regulär abgeschlossen).
- Grund: Der PO will keine Testschleifen, deren Ergebnis keine offene Akzeptanzfrage mehr beantwortet. Messung und Auswertung sind automatisiert (`session`, `analyze`), die Logik ist mit Unit-Tests abgesichert.
- Folge: Alle Steam-Aussagen gelten als **an S2 (n=1) bestätigt**, nicht als Quote über mehrere Spiele. Spiele mit anderer Launcher-Kette, exklusivem Vollbild, Exe außerhalb des Installationsordners oder Anti-Cheat sind nicht abgedeckt; ADR-0007 nennt diese Grenzen bereits. Die verbindliche Absicherung des späteren ICHI-Verhaltens erfolgt in den E2E-Tests der Launch-Aufgabe.

## Genehmigte Planabweichung (PO-Entscheidung 7, 2026-12-09)
- Laut Plan läuft der Fokus-Test als letzter Test in einer eigenen Sitzung. **Abweichend** dürfen die E1-Messung und der Fokus-Test in **einer** Sitzung kombiniert werden. Das ist eine ausdrückliche Entscheidung des Product Owners.
- Unverändert gelten: Fokus-Test nur mit dem getrennten `target-focus`-Build, nur nach eigenem Enter des PV, genau ein Aufruf ohne Wiederholung, unkritisches Spiel, keine Eingabesimulation. Die Messung von E1 läuft im Standard-Build.
- Das Fokus-Ergebnis ist ein **Hinweis mit n=1**: keine Erfolgsquote und kein Nachweis für das spätere Verhalten von ICHI (PO-Entscheidung W2).

## Werkzeug und Reproduktion
- **Der Prober ist ein lokales Spike-Werkzeug.** Er wird nicht in den regulären Produktcode übernommen und kommt nicht nach master. Die hier beschriebenen Modi und die Reproduktion setzen den entsprechenden Spike-Code in `spikes/s2-launch/` voraus (Stand dieses Berichts, 15 Unit-Tests); mit einem älteren Stand fehlen `session`, `analyze` und die Sitzungsmarkierungen.
- Prober `spikes/s2-launch/` (Wegwerf, nicht im Workspace); nur lesend, `PROCESS_QUERY_LIMITED_INFORMATION`, keine Eingaben, kein Fokuswechsel außer im getrennten `focus-test`-Build.
- Automatisiert:
  - `session --code <K> [--interval 3] [--max-minutes 30]`: Manifest vorher → Poll → Ende nach 2 leeren Polls (ADR-0007) oder `end` + Enter → Manifest nachher und nach 60 s → anonymisierter `report.md` in einem neuen Ordner `out/session-<K>-<zeit>/`. Enter allein markiert den Startklick (für die 90-s-Grenze). Start und Beenden des Spiels macht weiterhin der PV.
    - Beim Anlegen schreibt `session` sofort die Markierung `session_start`, am Ende eine Endmarkierung (`end_detected`, `manual_end` oder `max_duration`). Fehlt die Endmarkierung (Strg+C, Fenster geschlossen, Fehler), weist der Bericht die Sitzung als **unvollständig / abgebrochen** aus. Das gilt auch für ältere Logs in einem `session-*`-Ordner ohne `session_start`.
    - Nach dem ersten leeren Poll im laufenden Spiel meldet die Konsole: „Spiel beendet? Sitzung endet automatisch nach dem nächsten leeren Poll (ca. 3 Sekunden). Fenster nicht schließen und kein Strg+C drücken.“
    - Die Markierung `start_click` wird beim nächsten Poll geschrieben (≤ 1 Intervall nach dem Enter). „Startklick → erster Treffer“ ist daher eine obere Schranke.
  - `analyze --code <K> [--resample n] <CSVs oder Session-Ordner>`: nur lesende Auswertung, Bericht auf der Konsole.
  - `focus <K>` (nur `target-focus`-Build): ruft `SetForegroundWindow` **nur**, wenn genau **ein** Kandidatenfenster existiert (sichtbar, ohne Owner, gehört zu einem Prozess der Sitzung). Bei keinem Kandidaten protokolliert er `window_found=false`, bei mehreren `window_found=ambiguous` mit der Anzahl, jeweils **ohne** Fokus-Aufruf (PO-Entscheidung W1).
- Session 1 reproduzierbar ausgewertet mit (aus `spikes/s2-launch`, Daten unverändert, Prüfsummen vorher/nachher gleich):
  `.\target\debug\s2-launch-prober.exe analyze --code S2 --resample 3 out\poll-1796808566.csv out\poll-1796808642.csv out\poll-1796808756.csv out\manifest-1796808151.csv out\manifest-1796808562.csv out\manifest-1796808834.csv out\manifest-1796808922.csv`

## Ergebnisse

### Session 0 (Manifest, ohne Spielstart)
- S1–S5: Manifest lesbar, `StateFlags = 4` bei allen fünf; `LastPlayed` ≠ 0 bei S1, S4, S5; `0` bei S2, S3 (nie gestartet).
- `StateFlags & 4` wird in ICHI als „vollständig installiert“ gewertet (`crates/ichi-core/src/adapters/steam/mod.rs:15`, `:200-202`); die Bitbedeutung ist nur aus öffentlichen Quellen bekannt [A], nicht von Valve spezifiziert.

### Session 1 (S2, n=1, zwei Läufe, Poll-Intervall 1 s)
| | Lauf 1 | Lauf 2 |
|---|---|---|
| Poll-Start → erster Treffer (obere Schranke für Klick → Treffer) | 38,5 s | 20,3 s |
| erster Treffer → Hauptfenster / Vordergrund „session S2“ | 2,0 s | 2,0 s |
| Polls mit Treffer / mit Vordergrund Session | 21 / 19 | 22 / 19 |
| max. Prozesse je Poll | 7 | 6 |
| dauerhafte Wurzelprozesse / kurzlebige direkte Kinder | 2 / 5 | 2 / 4 |
| längste beobachtete Lebensdauer eines Kindes | 2,0 s | 2,0 s |
| letzter Treffer → Ende erkannt (2 leere Polls) | 2,0 s | 2,1 s |
| Laufzeit (erster bis letzter Treffer) | ≈ 20 s | ≈ 21 s |

- Prozesskette in beiden Läufen gleich: Wurzel A (Exe direkt im Spielordner, Elternprozess außerhalb der Stichprobe) startet Wurzel B (Exe tiefer im Spielordner). Genau **ein** sichtbares Fenster ohne Owner, es gehört zu B.
- Belegt ist damit genau dies:
  - **Zwei gleichzeitig laufende Wurzelprozesse ohne Sitzungsende:** A und B laufen beide bis zum Spielende, die Sitzung bleibt durchgehend aktiv.
  - **Kein praktisch beobachteter Wurzelwechsel:** A endet nicht vor B; ein Übergang „Stub endet, Spiel läuft weiter“ kam in den Daten nicht vor.
  - **Stub-Übergang nur durch Unit-Tests abgedeckt** (Test „Stub-Übergang ohne Sitzungsende“, siehe „Testabdeckung“), nicht praktisch gemessen.
- Eine dritte Poll-Datei (`…566`, 28 s) enthält keinen Treffer: abgebrochener Lauf vor dem Spielstart.
- **Steam-Cold-Start nicht gemessen:** Steam lief bei beiden Läufen bereits. Wie lange Klick → Treffer dauert, wenn Steam erst starten muss, ist offen.

| Manifest S2 | `unix_now` | `LastPlayed` | `StateFlags` |
|---|---|---|---|
| Session 0 | 1796808151 | 0 | 4 |
| T1 vorher | 1796808562 | 0 | 4 |
| T2 nachher | 1796808834 | 1796808799 | 4 |
| T3 nachher + 88 s | 1796808922 | 1796808799 | 4 |

- `LastPlayed`: 0 → Zeitstempel, stabil bei T3, kein verzögertes Schreiben zwischen T2 und T3, `StateFlags` unverändert. Der Wert liegt ≈ 1–2 s nach dem letzten Treffer von Lauf 2 und ≈ 23 s nach dessen Start („nahe Laufende“, Toleranz ± 6 s).
- Einschränkung: zwei Läufe ohne Manifest-Messung dazwischen; der Wert ist nur Lauf 2 sicher zuzuordnen. Ob Steam zusätzlich beim Start schreibt, ist nicht bestimmbar. Ein Spiel, ein Rechner, eine Steam-Version.

### Auswertung als 3-s-Poll (aus den 1-s-Daten nachgerechnet, `--resample 3`)
- Erster Treffer ≤ 1 Intervall später (+1,0 s in beiden Läufen); Hauptfenster/Vordergrund weiterhin erkannt.
- Kurzlebige Kinder werden teils nicht gesehen (Lauf 2: 2 statt 4) – für Sitzungsbeginn und -ende unerheblich, weil diese an den Wurzeln hängen.
- Ende in Lauf 2 nach ≈ 6 s erkannt (2 × 3 s); in Lauf 1 endet der Log zu früh für 2 leere 3-s-Polls (Messartefakt, kein Erkennungsfehler).

### E1, erster Lauf (unvollständig, zählt nicht als Nachweis)
- Ordner `out/session-E1-1796811913/` (Rohdaten unverändert). `manifest.csv` enthält erwartungsgemäß nur die Kopfzeile (Epic hat kein Manifest).
- Beobachtet (Poll-Intervall 3 s): erster Treffer nach 6,0 s (Poll-Start, kein Startmarker), 1 Prozess ohne Kinder, Hauptfenster und Vordergrund „session E1“ ab 9,1 s, 9 Polls mit Treffer, davon 5 mit Vordergrund Session; dazwischen ein anderes Vordergrundfenster (laut PO ein Bestätigungsdialog des Epic-Launchers). Letzter Treffer 30,2 s.
- Der Prober endete **nach dem ersten leeren Poll** und vor dem zweiten: keine Endmarkierung, kein Nachher-Schritt, kein `report.md`. Ursache vermutlich Strg+C oder geschlossenes Fenster A; aus den Daten nicht beweisbar. Es gibt auch keine Markierung `start_click`. Der Fokus-Test fand nicht statt.
- Folge: Die Prozess- und Fenstererkennung bei Epic wurde gesehen (n=1). Die 90-s-Grenze ist ohne Startmarker nur bedingt belegt; das Ende nach 2 leeren Polls, `report.md` und der Fokus-Hinweis fehlen. Korrektur im Prober: Markierung `session_start`, Abbruchkennzeichnung im Bericht, Konsolenhinweis nach dem ersten leeren Poll (siehe „Werkzeug“). Prozess- und Fenstererkennung blieben unverändert, weil kein Fehler darin nachgewiesen ist.
- `analyze --code E1 out\session-E1-1796811913` meldet den Lauf als „Sitzung unvollständig / abgebrochen“ und „Ende erkannt: nein (Log endet vorher)“.

### E1, Wiederholungslauf (regulär abgeschlossen, n=1)
- Ordner `out/session-E1-1796825239/` mit `manifest.csv` (erwartungsgemäß nur Kopfzeile), `poll-1796825239.csv` und `report.md`; Rohdaten unverändert.
- Markierungen: `session_start` bei 0,0 s, `end_detected` bei 24,1 s. **Kein `start_click`**: Die Poll-Datei enthält keine Startmarkierung; `report.md` hat daher keinen Wert „Startklick → erster Treffer“. Die Ursache (Enter nicht gedrückt oder in einem anderen Fenster) ist aus den Daten nicht bestimmbar; ein Fehler im Prober ist nicht nachgewiesen.

| Messwert (Poll-Intervall 3 s, 9 Polls) | E1 |
|---|---|
| Sitzungsstart → erster Treffer | 9,0 s (Polls bei 0, 3 und 6 s ohne Treffer) |
| erster Treffer → sichtbares Hauptfenster / Vordergrund „session E1“ | 3,1 s (ab 12,1 s) |
| Polls mit Treffer / mit Vordergrund Session | 4 / 3 (beim ersten Treffer: Fenster noch unsichtbar, Vordergrund „anderes“) |
| Prozesse je Poll / Wurzeln / Kinder | 1 / 1 / 0; dieselbe Prozessidentität (PID und Startzeit) in allen 4 Treffer-Polls |
| Fenster des Prozesses | genau 1 sichtbares Fenster ohne Owner je Poll ab 12,1 s; daneben unsichtbare bzw. besessene Fenster |
| letzter Treffer | 18,1 s; Prozess bei 21,1 s als beendet erkannt |
| Ende erkannt (2 leere Polls) | 24,1 s, also 6,0 s nach dem letzten Treffer |
| Laufzeit (erster bis letzter Treffer) | ≈ 9 s |

- Zuordnung: Die Wurzel liegt unter der `InstallLocation`, der Elternprozess außerhalb der Stichprobe (Epic-Launcher-Kette, ohne Namen). Kein Stub-Übergang, keine Kinder.
- **Mindestlaufzeit nicht eingehalten:** Die Anleitung verlangte mindestens 2 min. Gemessen sind ≈ 9 s Prozesslaufzeit und ≈ 6 s mit sichtbarem Fenster. Aussagen über längere Spielphasen (spätere Kindprozesse, Prozesswechsel im Spiel) sind mit E1 nicht belegt; auch die S2-Läufe dauerten nur ≈ 20 s.
- **90-s-Grenze bei Epic nur bedingt belegt:** Ohne Startmarker ist der Klickzeitpunkt nicht gemessen. Unter der Annahme, dass E1 wie angeleitet erst nach dem Sitzungsstart gestartet wurde, lag Klick → erster Treffer bei höchstens 9,0 s. Ob der Epic-Launcher dabei kalt startete, ist nicht erfasst.

### Fokus-Test (E1, eingeschränkter Hinweis)
Schema `unix_now,code,window_found,candidates,restored,set_foreground_ok,foreground_after`. Der Fokus-Build nimmt beim Enter einen **eigenen** Prozess-Snapshot. Er ruft `SetForegroundWindow` nur bei genau einem Kandidatenfenster (sichtbar, ohne Owner, Prozess unter dem E1-Ordner). `foreground_after` prüft 0,5 s nach dem Aufruf, ob das Vordergrundfenster zu einem solchen Prozess gehört.

| Datei | Enter (unix) | Abstand zu `end_detected` | `window_found` / Kandidaten | `restored` | `set_foreground_ok` | `foreground_after` |
|---|---|---|---|---|---|---|
| `focus-1796825300.csv` | 1796825313 | +50 s | false / 0 (kein Aufruf) | false | false | other |
| `focus-1796825319.csv` (vom PO benannt) | 1796825325 | +62 s | true / 1 | false | true | session |
| `focus-1796825374.csv` | 1796825379 | +116 s | true / 1 | false | true | session |

- Vollständigkeit: In `out/` liegen genau diese drei Fokus-Aufzeichnungen, jede mit genau einer Ergebniszeile; weitere gibt es nicht. Die Dateinamen-Zeit ist der Programmstart, `unix_now` der Zeitpunkt nach dem Enter. Keine Aufzeichnung wurde verworfen.
- Alle drei Fokus-Aufrufe liegen **nach** dem Ende der gemessenen Sitzung (`end_detected` ≈ 1796825263). Der gemessene Spielprozess war da bereits beendet.
- Beim ersten Versuch gab es keinen E1-Prozess mit Fenster; es fand kein Aufruf statt. Beim zweiten und dritten Versuch existierte wieder ein E1-Prozess mit genau einem sichtbaren Fenster. Diese Instanz wurde von keiner Sitzung protokolliert; wann und wie sie gestartet wurde und in welchem Zustand sie war (Menü, Ladebildschirm), ist nicht erfasst. `restored=false` heißt: Das Fenster war nicht minimiert. Der Fall „minimiertes Fenster“ (`SW_RESTORE`, Plan F6) wurde nicht geprüft.
- Es gab **drei** Fokus-Versuche statt genau einem; die Regel „kein zweiter Versuch“ ist nicht eingehalten. Gewertet wird der vom PO benannte Versuch (`…319`); die beiden anderen werden offen ausgewiesen, nicht verworfen.
- **Bewertung:** Für eine nicht gemessene E1-Instanz meldete `SetForegroundWindow` Erfolg, und 0,5 s später lag ein E1-Fenster im Vordergrund. Das ist ein **Hinweis (n=1)**, dass der Aufruf aus einem zuvor vorn liegenden Konsolenfenster wirken kann. Es ist **kein** Nachweis für das Fokussieren des Spiels der gemessenen Sitzung, keine Erfolgsquote und kein Nachweis für das Verhalten von ICHI (W2). Der Wiederholungsversuch mit gleichem Ergebnis ist keine zweite unabhängige Messung.

## Bewertung je Kriterium
Quelle der Kriterien: `docs/spikes/S2-plan.md` („Fragestellung“, „Kennzahlen“) und ADR-0007 „Status“ (S2 bestätigt Poll-Intervall, Entprellung, Ausschlussliste, 90-s-Grenze und misst die Vordergrund-Quote) sowie „Offene Nachweise“, jeweils im Stand vor dem S2-Nachtrag.

| # | Kriterium | Status | Nachweis / Begründung |
|---|---|---|---|
| 1 | LastPlayed ändert sich nach Start über Steam | **an S2 (n=1) bestätigt** | 0 → Zeitstempel, stabil |
| 2 | LastPlayed: Start- oder Endzeit | **für MVP nicht erforderlich, dokumentiert** | Daten passen zu „Endzeit des letzten Laufs“; ADR-0004 nutzt den Wert nur als Anzeige/Sortierung „zuletzt gespielt“, für die der Unterschied unerheblich ist |
| 3 | LastPlayed bei Start im Steam-Client (Variante B) | **für MVP nicht erforderlich, offen** | gleiches Manifestfeld; kein Einfluss auf ADR-0004/0007 |
| 4 | Zuordnung per Snapshot, Exe unter `install_path` (Steam) | **an S2 (n=1) bestätigt** | beide Wurzeln unter dem Spielordner |
| 5 | Poll-Intervall 3 s | **an S2 (n=1) bestätigt (nachgerechnet)** | Start ≤ +3 s, Ende ≈ 6 s nach letztem Prozess |
| 6 | Entprellung 2 Polls | **an S2 (n=1) bestätigt + Tests** | keine Lücke im Lauf; zwei gleichzeitige Wurzeln ohne Sitzungsende, kein praktisch beobachteter Wurzelwechsel; Stub-Übergang und PID-Wiederverwendung nur durch Unit-Tests abgedeckt; Spiele mit längerer Lücke beim Übergang bleiben möglich [A] |
| 7 | Ausschlussliste `process_hints` | **vorläufig leer (an S2, n=1)** | Kinder kurzlebig und nur während des Laufs; Wurzeln gehören zur Sitzung |
| 8 | 90-s-Grenze `launching` (Steam) | **an S2 (n=1) bestätigt, obere Schranke; Steam-Cold-Start nicht gemessen** | Poll-Start → Treffer ≤ 38,5 s; Klick lag danach; Steam lief bereits |
| 9a | Zuordnung, Fenster und Ende bei Epic (Launcher-Kette) | **an E1 (n=1) bestätigt** | Wurzel unter `InstallLocation`, 1 Prozess ohne Kinder, 1 Hauptfenster, Vordergrund erkannt, Ende 6 s nach letztem Treffer; Laufzeit nur ≈ 9 s statt ≥ 2 min |
| 9b | 90-s-Grenze bei Epic | **nur bedingt belegt** | kein Startmarker; Sitzungsstart → Treffer 9,0 s, obere Schranke nur unter der Annahme „Start nach Sitzungsbeginn“; Epic-Kaltstart nicht erfasst |
| 10 | `EnumWindows` findet das Hauptfenster | **an S2 (n=1) bestätigt** | genau 1 sichtbares Fenster ohne Owner |
| 11 | `SetForegroundWindow` („Zum Spiel wechseln“) | **eingeschränkter Hinweis (n=1)** | Aufruf meldete Erfolg, E1-Fenster danach im Vordergrund; aber außerhalb der gemessenen Sitzung, an einer nicht protokollierten Instanz, drei statt einem Versuch. Keine Erfolgsquote, kein Nachweis für ICHI (W2); verbindliche Prüfung bleibt E2E in der Launch-Aufgabe |
| 12 | Vordergrund nach Spielende (Z-Reihenfolge von ICHI) | **für S2 nicht messbar, in Launch-Aufgabe** | die Prober-Konsole ist kein Ersatz für ICHI; manueller E2E-Test der Launch-Aufgabe |
| 13 | Externer Start (E5) | **durch Logik und Tests abgedeckt, nicht praktisch gemessen** | Erkennung ist zustandslos je Snapshot; ein bereits laufendes Spiel ergibt beim ersten Poll „Running“ (Tracker-Test); kein realer externer Start durchgeführt |
| 14 | Spiel überlebt Schließen von ICHI, Recovery (früher Schritt 9) | **in Launch-Aufgabe** | Abnahmekriterium der Launch-Aufgabe (bereits so im Plan festgelegt) |
| 15 | Lokale Spiele (L1–L2) | **für MVP nicht erforderlich, offen** | gleicher Mechanismus wie Steam (Exe unter dem Ordner); kein Launcher dazwischen |
| 16 | Exklusives Vollbild, Anti-Cheat, Exe außerhalb des Installationsordners | **offen, bekannte Grenze** | ADR-0007 nennt diese Grenzen bereits; Anti-Cheat ist durch die Stichprobenregel ausgeschlossen |

S3 wird **nicht** vorgeschlagen: Keine offene Akzeptanzfrage lässt sich nur mit S3 beantworten (Kriterium 2 ist für MVP nicht nötig).

## Testabdeckung (automatisiert, ohne Spielstart)
`cargo test` in `spikes/s2-launch` – 15 Tests:
- Sitzungsabschluss: `session_start` ohne Endmarkierung → „unvollständig / abgebrochen“; mit `end_detected` bzw. `manual_end` → regulär; reiner `poll`-Log → kein Urteil; älterer Log ohne Markierungen im `session-*`-Ordner → abgebrochen.
- LastPlayed 0 → Zeitstempel, Stabilität, Lage nahe Start/Ende/nicht unterscheidbar; verzögertes Schreiben; unveränderte Manifeste; `missing` vs. `unreadable` und fehlende Nachher-Messung.
- Prozessstart und -ende (Tracker: Warten, Laufen, Ende nach 2 leeren Polls, weiterer Lauf im selben Log); kurzlebige Kinder; Stub-Übergang ohne Sitzungsende; PID-Wiederverwendung (gleiche PID, neue Startzeit = neuer Prozess; Kind älter als „Elternteil“ wird verworfen); Enkelprozesse und Nachbarordner werden nicht gezählt.
- Vordergrundwechsel (erster Vordergrund, Polls mit Vordergrund), leere Poll-Ergebnisse, fremde Kürzel.
- Fokus-Ziel: genau ein Kandidat → Aufruf erlaubt; kein Kandidat → `false`; mehrere → `ambiguous`; unsichtbare, besessene und fremde Fenster zählen nicht.
- Fehlerhafte Stichproben (Platzhalter, Kürzel, Duplikate, Überlappung, Manifest-Spalte, zu breite Pfade, Nutzer-/App-Data-Wurzeln).
- Über 30 Treffer → Abbruch.
- Abbruch mitten im Poll: unvollständiger letzter Poll wird verworfen, kein Ende erfunden; Markierungen bleiben erhalten. Wiederaufnahme = neue `session` (neuer Ordner) bzw. `analyze` auf den vorhandenen Dateien.
- Anonymität: Bericht enthält keine Exe-Namen, Pfade oder Fensterklassen.
- Nicht automatisiert testbar (Windows-Aufrufe): der eigentliche `SetForegroundWindow`-Aufruf und die Fensteraufzählung; die Entscheidung davor ist getestet.

## Anleitung E1-Wiederholungslauf mit Fokus-Test (durchgeführt, Abweichungen siehe „E1, Wiederholungslauf“ und „Fokus-Test“)
Voraussetzungen: Freigabe durch den PO; E1 ist ein unkritisches Spiel (kein Anti-Cheat, kein Online-Konto); E1 läuft im **Fenster- oder Borderless-Modus** (kein exklusives Vollbild), weil der PV während des Laufs selbst zu Fenster B wechseln muss. Andere Stichprobenspiele laufen nicht. Die E1-Zeile in `out\sample.tsv` bleibt wie im ersten Lauf. Fenster A und B sind zwei getrennte PowerShell-Fenster; in jedes tippt der PV nacheinander, nie gleichzeitig.

**Fenster A bleibt vom Start bis zur Zeile `report:` offen. Kein Strg+C, kein Schließen.**

| # | Wer | Fenster | Befehl bzw. Handlung |
|---|---|---|---|
| 1 | PV | A | `Set-Location <Repo>\spikes\s2-launch` |
| 2 | PV | A | `cargo build` |
| 3 | PV | A | `cargo build --features focus-test --target-dir target-focus` |
| 4 | Prober | A | `.\target\debug\s2-launch-prober.exe session --code E1 --interval 3`. A zeigt `session files in out/session-E1-<zeit>/` und die Startanleitung, danach alle 3 s eine Poll-Zeile (`0 matched process(es) for E1, Waiting`) |
| 5 | PV | A | **Enter** drücken. Innerhalb von ca. 3 s muss `… ms: marked start_click` erscheinen. **Erscheint die Bestätigung nicht, Enter erneut drücken.** Ohne diese Zeile E1 nicht starten |
| 6 | PV | – | **Erst nach der Bestätigung** E1 im **Epic Games Launcher** starten (Bibliothek → E1 → Starten). Bestätigungsdialoge des Launchers normal bestätigen |
| 7 | PV | – | warten, bis E1 im Fenster- bzw. Borderless-Modus sichtbar ist (Hauptmenü genügt). A zeigt `Running` und `foreground: session E1`. E1 **mindestens 2 min** laufen lassen |
| 8 | PV | B | ein zweites PowerShell-Fenster B öffnen; es kommt dabei selbst nach vorn. `Set-Location <Repo>\spikes\s2-launch` |
| 9 | Prober | B | `.\target-focus\debug\s2-launch-prober.exe focus E1`. B meldet „focus-test feature is compiled in“ und wartet |
| 10 | PV | B | **genau einmal Enter**. Beobachten, ob E1 nach vorn kommt. Kein zweiter Versuch, auch nicht mit anderen Mitteln. B schreibt `out\focus-<zeit>.csv` (`window_found` = `true`/`false`/`ambiguous`) und beendet sich. B darf danach offen bleiben oder geschlossen werden |
| 11 | PV | – | E1 normal über das Spielmenü beenden. Dann **nichts mehr eingeben** |
| 12 | Prober | A | Nach dem ersten leeren Poll erscheint: „Spiel beendet? Sitzung endet automatisch nach dem nächsten leeren Poll (ca. 3 Sekunden). Fenster nicht schließen und kein Strg+C drücken.“ Weiter warten |
| 13 | Prober | A | Nach dem zweiten leeren Poll: `marked end_detected`, danach der Bericht und als letzte Zeile `report: out/session-E1-<zeit>/report.md`. **Erst jetzt** ist die Sitzung abgeschlossen; A darf geschlossen werden |
| 14 | PV | – | prüfen: im Ordner liegen `manifest.csv`, `poll-<zeit>.csv` und `report.md`. `manifest.csv` enthält **erwartungsgemäß nur die Kopfzeile** (Epic hat kein Manifest und kein LastPlayed). `report.md` zeigt „Sitzung regulär abgeschlossen (`end_detected`)“ und einen Wert „Startklick → erster Treffer“ |
| 15 | PV | – | `report.md` und `out\focus-*.csv` (nur Kürzel und Zahlen) an den Core Developer melden |

Abbruch wie im Plan (UAC-Abfrage, Anti-Cheat-Warnung, Konto-/Kaufdialog, Fehler in `sample.tsv` oder mehr als 30 Treffer). Erscheint E1 nie als Treffer (Exe außerhalb von `InstallLocation`), in A `end` + Enter eingeben und Schritte 8–10 auslassen: Das ist selbst ein Befund für Kriterium 9. Meldet B `window_found=ambiguous` oder `false`, fand kein Fokus-Aufruf statt; das ist ein gültiges Ergebnis und wird nicht wiederholt.

Wurde A doch vorzeitig beendet (kein `report:`), fehlt `report.md`. Dann nur lesend `.\target\debug\s2-launch-prober.exe analyze --code E1 out\session-E1-<zeit>` ausführen: Der Bericht weist den Lauf als „unvollständig / abgebrochen“ aus, und er zählt **nicht** als vollständiger E1-Nachweis.

## ADR-0007-Nachtrag (fachlich freigegeben, PO 2026-12-09)
Der Architekt hat den S2-Nachtrag in ADR-0007 eingearbeitet; der PO hat ihn am 2026-12-09 fachlich freigegeben, einschließlich weiterer verbindlicher Launch-Abnahmekriterien. Maßgeblich ist der Text in `docs/adr/0007-launch-session-tracking-und-spielstatus.md`. Der ursprüngliche Vorschlag aus diesem Bericht lautete:
- „Status“: Bedingungen aus S2 für Steam **an einem Spiel (n=1)** bestätigt: Intervall 3 s, Entprellung 2 Polls, **Ausschlussliste vorläufig leer**, 90-s-Grenze mit Reserve (Steam-Cold-Start nicht gemessen); zwei gleichzeitige Wurzeln ohne Sitzungsende, kein praktisch beobachteter Wurzelwechsel, Stub-Übergang nur durch Unit-Tests. Für Epic **an einem Spiel (n=1)**: Zuordnung über `InstallLocation`, Hauptfenster und Ende nach 2 Polls bestätigt; 90-s-Grenze nur bedingt (kein Startmarker, Epic-Kaltstart nicht erfasst); kurze Laufzeit.
- „Offene Nachweise“: Erfolgsquote „Zum Spiel wechseln“, Vordergrund-Quote nach Spielende und „Spiel überlebt Schließen von ICHI“ als manuelle E2E-Abnahme der Launch-Aufgabe führen; das S2-Fokus-Ergebnis ist nur ein Hinweis (n=1).
- Keine Änderung an den Entscheidungen von ADR-0007 nötig.

## Abschlusskriterien des Spikes
Abschließen, wenn: ein vollständiger E1-Wiederholungslauf vorliegt (regulär abgeschlossen mit `end_detected`, Startmarker vorhanden, `report.md` erzeugt) und ausgewertet ist, Kriterium 9 nachgetragen und Kriterium 11 als Hinweis (n=1) vermerkt, Unit-Tests grün, ADR-0007-Nachtrag durch den Architekten entschieden. Die offen dokumentierten Punkte (2, 3, 15, 16, Steam-Cold-Start, praktischer externer Start) bleiben offen.

Stand nach dem Wiederholungslauf:

| Abschlusskriterium | Stand |
|---|---|
| regulär abgeschlossen mit `end_detected` | erfüllt |
| `report.md` erzeugt und ausgewertet | erfüllt |
| Startmarker vorhanden | **nicht erfüllt** (kein `start_click`) |
| Kriterium 9 nachgetragen | erfüllt, differenziert (9a bestätigt, 9b bedingt) |
| Kriterium 11 als Hinweis (n=1) vermerkt | erfüllt, mit Einschränkungen (außerhalb der Sitzung, drei Versuche) |
| Unit-Tests grün | erfüllt (15 Tests) |
| ADR-0007-Nachtrag durch den Architekten | erfüllt (fachlich freigegeben durch den PO, 2026-12-09) |

**PO-Abschlussentscheidung (2026-12-09):** S2 ist **mit dokumentierten Einschränkungen abgeschlossen**. Der fehlende Startmarker wird akzeptiert; ein weiterer E1-Lauf findet nicht statt. Begründung (Empfehlung des Core Developers): Ein weiterer Lauf würde nur den Startmarker nachliefern, der Abstand zur 90-s-Grenze ist groß (≤ 9 s unter der Annahme oben), und Epic-Kaltstart, „Zum Spiel wechseln“ und längere Laufzeiten werden in der Abnahme der Launch-Aufgabe geprüft (ADR-0007 „Konsequenzen“). Offen bleiben die oben genannten Punkte (2, 3, 15, 16, Steam-Kaltstart, praktischer externer Start, praktischer Stub-Übergang).
