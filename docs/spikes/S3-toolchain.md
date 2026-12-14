# Spike S3 – Toolchain (Tauri 2)

- Datum: 2026-12-08 · Rolle: Core Developer · Code: `spikes/s3-toolchain/` (Wegwerfcode, kein T1; **nicht nach master übernommen**, liegt nur im Worktree `core-developer`)
- Bezug: ADR-0001 (Single Instance), ADR-0003 (Generator), ADR-0009 (Titelleiste), ADR-0011 (CSP/IPC-Origins)

## Fragestellung
1. Typ-Generator `ts-rs` gegen `tauri-specta` nach den Kriterien aus ADR-0003.
2. `tauri-plugin-single-instance` unter Windows 11: Fokussiert ein zweiter Start die erste Instanz, und beendet er sich?
3. Eigene Titelleiste mit `decorations:false`: Snap Layouts, Aero Snap, Win+Pfeil, Doppelklick, 150 % DPI.
4. CSP aus ADR-0011 mit eigenem Schema `ichi-img://` und einem Command/Event-Roundtrip.

## Vorgehen
Minimales Tauri-2-Projekt ohne Bundler: statisches `dist/` mit `index.html`, `main.js` und `style.css`, `withGlobalTauri`, keine Remote-Quellen. Gebaut wird per `cargo build --release --features custom-protocol`, also mit eingebetteten Assets wie im Produktions-Build. Die WebView führt die Prüfungen selbst aus (`dist/main.js`) und meldet das Ergebnis per Command `spike_report` als `SPIKE_REPORT {json}` auf stdout. Mit `SPIKE_AUTOEXIT=1` beendet sich die App danach.

Dieselben DTOs leiten beide Generatoren ab (`#[derive(specta::Type, ts_rs::TS)]`), sodass der Vergleich am identischen Typ stattfindet. Die erzeugten Typen werden per `tsc` gegen Vertragsassertions geprüft (`typecheck/contract.ts`).

### Versionen (tatsächlich verwendet)
| Komponente | Version |
|---|---|
| Windows | 11 Pro 10.0.26200, 1 Monitor 3440×1440, Systemskalierung 100 % (96 DPI) |
| WebView2 Runtime | 158.0.4370.61 |
| Rust / Cargo / rustup | rustc 1.97.0 (2026-07-07), cargo 1.97.0, rustup 1.29.0, Toolchain `stable-x86_64-pc-windows-msvc` |
| Node / npm / pnpm | Node v25.8.0, npm 11.18.0, pnpm 12.18.0 (installiert, im Spike nicht genutzt) |
| tauri / tauri-build | 2.13.0 / 2.8.0 (wry 0.58.2, tao 0.38.0, webview2-com 0.39.1) |
| tauri-plugin-single-instance | 2.5.5 |
| tauri-specta / specta / specta-typescript / specta-serde | 2.0.0-rc.29 / 2.0.0-rc.28 / 0.0.15 / 0.0.15 |
| ts-rs | 12.0.1 |
| npm: @tauri-apps/api / typescript | 2.13.0 / 7.0.2 |

**Hinweis:** Die neueste Version auf crates.io ist **Tauri 3.0.0-alpha.6**, ebenso `tauri-plugin-single-instance` 3.0.0-alpha.3. Ein `cargo add tauri` ohne Versionsangabe zieht aktuell trotzdem 2.x, weil Vorabversionen ausgeschlossen sind. T1 muss `tauri = "2"` aber ausdrücklich festlegen.

## Ergebnis

### 1. Typ-Generator

Befehle:
```
cargo test --release --features custom-protocol      # ts-rs export + specta export (headless test)
npx tsc -p tsconfig.json                             # Vertragsassertions
```
Ausgabe (Auszug):
```
test export_bindings_gamedto ... ok        (… 6 ts-rs-Exporte)
test tests::export_specta_bindings ... ok
test result: ok. 7 passed; 0 failed
tsc exit=0   (alle 4 @ts-expect-error-Fälle wirklich Fehler, sonst wäre tsc rot)
```
Erzeugt (Auszug, vollständige Dateien unter `spikes/s3-toolchain/bindings/`, nicht nach master übernommen):
```ts
// ts-rs
export type GameDto = { gameId: string, displayTitle: string, lastPlayedAt: string | null, playtimeMinutes: number | null, status: GameStatus, };
export type GameStatus = { "kind": "idle" } | { "kind": "launching", startedAt: string, } | { "kind": "running", sessionId: string, pid: number, };
export type U64Probe = { sizeBytes: bigint, };
// tauri-specta (ErrorHandlingMode::Result, event_name umbenannt)
gameGet: (gameId: string, options?: InvokeOptions) => typedError<GameDto_Serialize, IpcError_Serialize>(__TAURI_INVOKE("game_get", { gameId }, options)),
gameStatusChanged: makeEvent<GameStatusChanged, GameStatusChanged>("game_status_changed"),
export type GameDto_Serialize   = { …, lastPlayedAt: string | null, playtimeMinutes: number | null, … };
export type GameDto_Deserialize = { …, lastPlayedAt?: string | null, playtimeMinutes?: number | null, … };
```

| Kriterium (ADR-0003) | `ts-rs` 12.0.1 | `tauri-specta` 2.0.0-rc.29 |
|---|---|---|
| Release-Status | stabil (12.x), 49 Releases, sehr verbreitet | **Release Candidate** (29. RC, erstes 2.0-RC vor über 2 Jahren); stabil ist nur 1.0.2 (Tauri 1). Zwischen den RCs gab es Breaking Changes: Standard-Eventnamen, Fehlermodus, Serialize/Deserialize-Aufspaltung. |
| Event-Typisierung | nur Payload-Typ; Eventname und `listen` von Hand | ✔ typisierte `events.x.listen()`. Der Name ist standardmäßig kebab-case (`game-status-changed`), mit `#[tauri_specta(event_name = "game_status_changed")]` wird er snake_case nach ADR-0003. |
| Commands | keine; `shared/ipc/api.ts` von Hand, Argumentnamen und -typen driften unbemerkt | ✔ typisierte Wrapper. Mit `ErrorHandlingMode::Result` ist der Fehlertyp `IpcError` typisiert (`{status:"ok",data}` bzw. `{status:"error",error}`). Standard (`Throw`) verliert den Fehlertyp. |
| `Option<T>` → `T \| null` | ✔ Pflichtschlüssel `T \| null` | ✔ für Rust→TS (`_Serialize`). Zusätzlich gibt es einen `_Deserialize`-Typ mit `?: T \| null` für TS→Rust, und der Alias `GameDto` ist die Vereinigung beider. Die UI muss `*_Serialize` verwenden; eine Lint- oder Namenskonvention ist nötig. |
| Enum als Tagged Union | ✔ (`serde(tag="kind")`) | ✔ |
| camelCase | ✔ über `serde(rename_all…)`, auch `rename_all_fields` | ✔ |
| 64-Bit-Integer | ⚠ `u64` wird zu `bigint`: zur Laufzeit falsch, weil JSON eine `number` liefert. Kein Fehler, still. | ✔ verweigert den Export (`BigInt-style types forbidden`): laut, sicher |
| `serde_json::Value` | – | ⚠ ohne Feature-Flag nicht abbildbar (Compile-Fehler) |
| Build-Integration | `cargo test` exportiert | `Builder::export()` in einem `#[test]`, headless, ohne Fenster (nachgewiesen) |
| CI-Check „generiert aktuell“ | ✔ | ✔. Beide deterministisch: zweimal erzeugt, `diff -r` leer (Exit 0); nach Manipulation Exit 1. |

### 2. Single Instance
Automatisierter Test (PowerShell, `Start-Process`): erste Instanz starten, per `ShowWindow(SW_MINIMIZE)` minimieren, zweite Instanz mit Argumenten starten.
```
first minimized before 2nd start: True
second exit code=0 runtime_ms=112
foreground is first instance: False ; first still minimized: False ; first alive: True
instances running: 1
SPIKE_SINGLE_INSTANCE second start argv=["…\s3-spike.exe", "--second", "arg with space"] cwd_present=true
SPIKE_SINGLE_INSTANCE set_focus=Ok(())
```
Gleichzeitiger Doppelstart (zwei `Start-Process` direkt hintereinander): `running=1 a_exited=False b_exited=True`.

- ✔ Die zweite Instanz beendet sich (Exit 0, 112 ms) und übergibt argv mit Leerzeichen korrekt. Die erste Instanz wird wiederhergestellt (`unminimize`), `set_focus` liefert Ok, es läuft genau eine Instanz, auch beim Doppelstart.
- ⚠ **Vordergrund nicht nachgewiesen.** Im Test bekam die erste Instanz nicht den Vordergrund. Ursache ist die Windows-Vordergrundsperre: Die zweite Instanz wurde aus einer Hintergrund-Shell gestartet und hatte selbst kein Vordergrundrecht, das sie per `AllowSetForegroundWindow` weitergeben könnte. Das Plugin macht das laut Quelltext (`platform_impl/windows.rs`). Beim echten Start aus Explorer oder Startmenü hat der zweite Prozess dieses Recht; das muss manuell geprüft werden (siehe unten).
- Mutex und Fenstername leiten sich aus dem `identifier` ab (`{id}-sim`, sitzungslokal, ohne `Global\`). Dieselbe Kennung in einer anderen App würde ICHI blockieren; das betrifft die Kollisionsprüfung zu D3.

### 3. Titelleiste (`decorations:false`)
Automatisch geprüft wurden nur die Fensterstile:
```
style=0x14CF0000 THICKFRAME=True MAXIMIZEBOX=True MINIMIZEBOX=True CAPTION=True SYSMENU=True dpi=96
rect=26,26,1042,675   (1000×640 Client + unsichtbare Resize-Ränder)
```
- ✔ tao behält `WS_THICKFRAME`, `WS_CAPTION` und `WS_MAXIMIZEBOX`. Das sind die Voraussetzungen für Aero Snap, Win+Pfeil und Größenänderung am Rand.
- ✔ Doppelklick (laut Quelltext): Tauris `drag.js` ruft bei `mousedown` mit `detail===2` auf einem `data-tauri-drag-region`-Element unter Windows `internal_toggle_maximize` auf. Dafür braucht es die Capability `core:window:allow-internal-toggle-maximize` (im Spike gesetzt). Das Attribut wirkt nur auf das Element selbst; Kindelemente brauchen ein eigenes Attribut oder `data-tauri-drag-region="deep"`.
- ✘ **Snap Layouts beim Hover über die eigene Maximieren-Schaltfläche: voraussichtlich nicht vorhanden.** Windows zeigt das Flyout nur, wenn `WM_NCHITTEST` `HTMAXBUTTON` liefert. In tao 0.38.0, wry 0.58.2 und tauri 2.13.0 gibt es keine Fundstelle für `HTMAXBUTTON` (`grep` im Quelltext); die HTML-Schaltfläche liegt in der WebView2-Kindfläche. Ein Laufzeit-Nachweis steht aus (manuelle Prüfung).
- ⚠ **Eingabesimulation abgebrochen.** Doppelklick, Win+Pfeil und Ziehen an den Rand sollten mit dem Prüfskript `titlebar-probe.ps1` (nicht nach master übernommen) geprüft werden. Es verwendet `keybd_event`, `mouse_event` und `SetCursorPos`, nicht `SendInput`. Das Skript bricht ab, solange das Spike-Fenster nicht im Vordergrund ist. Das ließ sich aus der Agenten-Shell nicht herstellen (Vordergrundsperre; außerdem liegt ein randloses, bildschirmfüllendes Overlay `LumoTray` über allem). Ergebnis: `spike window not foreground - aborting keyboard input`. **Alle Eingabeverhalten sind offen.**
- **Vorfall:** Ein erster, fehlerhafter Lauf des Skripts (falsches Arbeitsverzeichnis, die App startete nicht) hat ohne diese Prüfung einige Klicks oben links (ca. x=200, y=16), zwei Doppelklicks, Win+↑, Win+↓, Win+←, Win+↓ und einen Ziehvorgang an das gerade aktive Fenster gesendet. Falls ein Fenster des Projektverantwortlichen dadurch verschoben, maximiert oder minimiert wurde, ist das die Ursache. Das Skript wurde danach um Vorab-Prüfungen ergänzt, ist laut Code Reviewer (2026-12-08) aber **nicht freigegeben und nicht abgesichert**; es darf ohne Freigabe nicht ausgeführt werden.
- 150 % DPI: Das System läuft mit 100 %; die Umstellung erfordert Nutzeraktion bzw. Abmeldung. **Offen.**

### 4. CSP und IPC-Origins
Befehle: `SPIKE_AUTOEXIT=1 target/release/s3-spike.exe`, CSP-Varianten per `TAURI_CONFIG`-Override zur Build-Zeit.

| Variante | CSP | Command | Event-Roundtrip | `http://ichi-img.localhost/ok.png` | `ichi-img://localhost/ok.png` | Remote-Bild / -fetch / `eval` | CSP-Verletzungen |
|---|---|---|---|---|---|---|---|
| A (ADR-0011 wörtlich) | `default-src 'self'; img-src 'self' ichi-img:; connect-src ipc: http://ipc.localhost` | ✔ | ✔ | **✘ blockiert** | ✘ (WebView2 kennt das Schema nicht, keine Anfrage am Handler) | blockiert | `img-src http://ichi-img.localhost/ok.png`, Remote, eval |
| **B (empfohlen)** | `default-src 'self'; img-src 'self' ichi-img: http://ichi-img.localhost; connect-src ipc: http://ipc.localhost` | ✔ | ✔ | **✔ geladen** | ✘ | blockiert | nur Remote und eval (erwartet) |
| C | wie B, aber `connect-src ipc:` ohne `http://ipc.localhost` | ✔ (Fallback auf postMessage) | ✔ | ✔ | ✘ | blockiert | **zusätzlich `connect-src http://ipc.localhost/game_get`** |

Auszug Variante B:
```
SPIKE_ICHI_IMG uri=ichi-img://localhost/ok.png origin=None
SPIKE_REPORT {"origin":"http://tauri.localhost", "cmdOk":{…"lastPlayedAt":null…}, "cmdErr":{"code":"INVALID_INPUT","params":null},
 "eventRoundtrip":{"gameId":"g1","status":{"kind":"running","sessionId":"s1","pid":42}}, "imgHttp":"loaded","imgScheme":"error",
 "imgRemote":"error","fetchRemote":"blocked: TypeError","evalAllowed":false,
 "violations":[{"directive":"img-src","blocked":"https://example.invalid/x.png"},{"directive":"connect-src","blocked":"https://example.invalid/"},{"directive":"script-src","blocked":"eval"}]}
```
- Die App-Origin unter Windows ist `http://tauri.localhost` (Standard `useHttpsScheme: false`).
- Unter Windows liefert WebView2 eigene Schemata als `http://<schema>.localhost/…` aus. Der Rust-Handler (`register_asynchronous_uri_scheme_protocol`) sieht die normalisierte URI `ichi-img://localhost/ok.png`, er bleibt also plattformneutral. Die **WebView** muss aber die `http://ichi-img.localhost/…`-Form verwenden.
- `connect-src http://ipc.localhost` ist nötig. Ohne diesen Eintrag funktioniert IPC nur über einen langsameren Fallback, und jeder Aufruf erzeugt eine CSP-Verletzung.
- Remote-Bild, Remote-`fetch` und `eval` werden mit der CSP blockiert (erwünscht).

## Technische Konsequenzen
- Die CSP aus ADR-0011 reicht unter Windows nicht für `ichi-img`. Nötig ist zusätzlich `http://ichi-img.localhost` in `img-src`. `ichi-img:` kann für andere Plattformen bleiben, schadet aber nicht.
- ADR-0010 sieht URLs der Form `ichi-img://<artworkId>/<variant>` vor, also mit der ID als Host. Unter Windows ist der Host immer `ichi-img.localhost`; die ID muss in den Pfad: `http://ichi-img.localhost/<artworkId>/<variant>`. Die UI sollte die URL aus einem Helfer in `shared/ipc` bilden (z. B. `convertFileSrc(…, "ichi-img")`; diese Funktion kodiert `/` als `%2F`, der Handler muss den Pfad dekodieren).
- `useHttpsScheme` nicht umstellen: Das ändert die Origin und damit CSP-Einträge und den WebView-Speicher.
- Typgenerator: In IPC-DTOs keine `u64`/`i64`/`usize`. Stattdessen `u32`/`f64` oder ISO-Strings verwenden, wie ADR-0003 für Zeitstempel ohnehin vorsieht. Bei `ts-rs` würde das sonst still zu `bigint`.
- Single Instance muss in T1 als erstes Plugin registriert werden; der Callback ruft `unminimize`, `show` und `set_focus`.
- Eine Titelleiste mit Snap-Layouts-Flyout ist mit Tauri allein voraussichtlich nicht erreichbar.

## Empfehlung
1. **Generator: B `tauri-specta`, exakt gepinnt** (`=2.0.0-rc.29`, `specta =2.0.0-rc.28`, `specta-typescript =0.0.15`), mit `ErrorHandlingMode::Result`, `event_name` in snake_case per Attribut, Export per `#[test]` und CI-Diff.
   - Begründung: Es erfüllt alle funktionalen Kriterien und als einziges die typisierten Commands, Fehler und Events. Damit verhindert es Drift auch bei Command-Argumenten, was ADR-0003 als Ziel nennt.
   - **Einschränkung:** Das ADR-Kriterium „stabil“ ist formal **nicht** erfüllt (nur RC). Ob das RC-Risiko akzeptiert wird, entscheidet der Architect. Fällt die Wahl auf A (`ts-rs`), sind die Typformen identisch; nur `api.ts` und die Eventnamen entstehen dann von Hand.
2. **CSP:** ADR-0011 anpassen auf `default-src 'self'; img-src 'self' ichi-img: http://ichi-img.localhost; connect-src ipc: http://ipc.localhost` (Architect-Entscheidung).
3. **Single Instance:** `tauri-plugin-single-instance 2.5.5` verwenden, Bedingung aus ADR-0001 erfüllt, **vorbehaltlich** der manuellen Vordergrundprüfung M1.
4. **Titelleiste:** Die Bedingung aus ADR-0009 ist **nicht nachgewiesen**. Nach den Ergebnissen von M2 bis M6 entscheidet der CD:
   - (a) frameless ohne Snap-Flyout akzeptieren, sofern Aero Snap, Win+Pfeil und Doppelklick funktionieren;
   - (b) native Titelleiste;
   - (c) Drittanbieter-Plugin `tauri-plugin-decorum` 1.1.1 (MIT), in diesem Spike **nicht geprüft**.

## Manuelle Prüfungen (Projektverantwortlicher)
Vorbereitung (Spike-Code nur im Worktree `core-developer`, nicht nach master übernommen): `cd spikes/s3-toolchain`, dann `cargo build --release --features custom-protocol` (bereits gebaut) und `target\release\s3-spike.exe` per Doppelklick im Explorer starten, nicht aus einem Terminal.

| ID | Prüfung | Schritte | Erwartung |
|---|---|---|---|
| M1 | Single Instance, Vordergrund | Spike starten, ein anderes Fenster (z. B. Explorer) darüberlegen, Spike-Exe erneut per Doppelklick im Explorer starten. Danach wiederholen mit minimiertem Spike. | Die vorhandene Instanz kommt nach vorn und hat den Tastaturfokus, keine zweite Instanz im Task-Manager. Notieren, falls nur die Taskleiste blinkt. |
| M2 | Snap Layouts (Hover) | Maus ca. 1 s über die eigene Maximieren-Schaltfläche (mittlere, oben rechts) halten. | Erwartet **kein** Flyout. Ergebnis notieren. Zum Vergleich Win+Z bei fokussiertem Spike-Fenster drücken: Erscheint das Snap-Layout-Menü? |
| M3 | Aero Snap (Ziehen) | Titelleiste greifen und an den oberen, linken und rechten Bildschirmrand sowie in eine Ecke ziehen. | Maximiert bzw. halb/viertel gesnappt, mit Snap-Vorschau. |
| M4 | Win+Pfeil | Fenster fokussieren: Win+↑, Win+↓, Win+←, Win+→. | Maximieren, Wiederherstellen/Minimieren, Snap links/rechts. |
| M5 | Doppelklick / Buttons | Doppelklick auf den Titeltext und auf die freie Titelleiste; dann die Buttons Minimieren, Maximieren, Schließen. | Maximieren ⇄ Wiederherstellen; Buttons funktionieren; Ziehen aus dem maximierten Zustand stellt wieder her. |
| M6 | 150 % DPI | Einstellungen › System › Anzeige › Skalierung 150 %, ggf. ab- und wieder anmelden; M3 bis M5 wiederholen. Falls ein zweiter Monitor mit anderer Skalierung vorhanden ist: Fenster zwischen den Monitoren verschieben. | Titelleiste 32 px × 1,5 scharf, Buttons treffen, keine Lücke bzw. kein Rand oben im maximierten Zustand, Resize-Ränder greifbar. |

## Auswirkungen auf T1
- T1-Voraussetzung 4 (Generator) kann geschlossen werden, sobald der Architect die Empfehlung in ADR-0003 einträgt. Bis dahin ist A/B offen; der Spike-Code zeigt beide Wege.
- T1 legt fest: `tauri =2.13.x` (nicht 3.0-alpha), Generator-Versionen exakt, `bindings`-Export als Test und CI-Diff, keine 64-Bit-Integer in DTOs.
- Die CSP-Anpassung betrifft T1 nur indirekt: T1 hat kein Artwork, braucht aber die `connect-src`-Zeile. Die `ichi-img`-Zeile wird mit Artwork relevant.
- Die Titelleiste ist nicht Teil von T1, blockiert T1 also nicht.

## Artefakte
Alle folgenden Dateien unter `spikes/s3-toolchain/` sind **nicht nach master übernommen** (nur im Worktree `core-developer`).
`Cargo.toml`, `tauri.conf.json` (enthält die empfohlene CSP B), `capabilities/default.json`, `src/main.rs`, `dist/*`, `bindings/{ts-rs,specta}/`, `typecheck/contract.ts`, `tsconfig.json`, `package.json`, `titlebar-probe.ps1`. `target/` (1,3 GB) und `node_modules/` sind in `.gitignore`.

---

## Nachtrag 2026-12-08: Versionsprüfung tauri-specta (Auflagen des Projektverantwortlichen)

Entscheidung PV: `tauri-specta` ist freigegeben, das RC-Risiko akzeptiert. Auflagen:
- exakte getestete Version pinnen
- vorher prüfen, ob neuere RCs relevante Fehlerkorrekturen enthalten
- reproduzierbare Generierung, CI erkennt Abweichungen
- `ts-rs` als Rückfall, keine automatische Aktualisierung

In diesem Nachtrag gab es keine GUI-Tests, keine Eingabesimulation und keine Ausführung von `titlebar-probe.ps1`.

### 1. Exakt getestete Versionen (aus den Lock-Dateien in `spikes/s3-toolchain/`, nicht nach master übernommen)
`Cargo.lock` (Auszug, Quelle jeweils `registry+https://github.com/rust-lang/crates.io-index`):
```
name = "tauri-specta"                  version = "2.0.0-rc.29"  checksum = "361ab75cf70ddfb59b734738be745f319d3b405dea55392296928f97373c56a9"
name = "tauri-specta-macros"           version = "2.0.0-rc.29"  checksum = "80ba28cf88e5e37a28ce01996b9db94325cdd228d3576bab5e0c224d2a918d9c"
name = "specta"                        version = "2.0.0-rc.28"  checksum = "3fa60a95f1bed059a9e9b1f4052dfa8fee47813c429223c8590b338f719ac12e"
name = "specta-macros"                 version = "2.0.0-rc.28"  checksum = "7eeb2926ce0ef69a996fb8ad805c39936d47b6f02b327eca79cb207645ac8686"
name = "specta-typescript"             version = "0.0.15"       checksum = "b96519dc9b060d66e50b55ab10fb550bbf56c7576b9c9cca467d580a53cd473d"
name = "specta-serde"                  version = "0.0.15"       checksum = "69fbb7f8846160cc2924352f5a3b199281742ea335b6b4328d886a44d398e417"
name = "specta-util"                   version = "0.0.15"       checksum = "ed24b868f6dec27caa846d02ea7ba6568fea4676dc7ebf27f2ca407f6b787d05"
name = "tauri"                         version = "2.13.0"       checksum = "ad570590a6620bd7a767910958cdc581308bef2ccae4a2b794f0347aa5169b75"
name = "tauri-build"                   version = "2.8.0"        checksum = "97cc0781e9d66f684d7150507d5423fc05322312ddfd12f24c30e833cf183153"
name = "tauri-macros"                  version = "2.8.0"        checksum = "564854181dbca954a49e852140be2d810c4fc3e882538e8f530bb197bd69cfec"
name = "tauri-utils"                   version = "2.11.0"       checksum = "4b3bb2217a2c5632f25a375c305f5a1f9b3beaa7b0614a21e79f297b6b3cbc92"
name = "tauri-plugin-single-instance"  version = "2.5.5"        checksum = "726b6da0dd5bd1344f84f4108a622c07d01923baacb5c803a605189672c5352f"
name = "ts-rs"                         version = "12.0.1"       checksum = "756050066659291d47a554a9f558125db17428b073c5ffce1daf5dcb0f7231d8"
name = "wry" 0.58.2 · "tao" 0.38.0 · "webview2-com" 0.39.1 · "serde" 1.0.229
```
`package-lock.json` (Auszug):
```
node_modules/@tauri-apps/api   2.13.0  https://registry.npmjs.org/@tauri-apps/api/-/api-2.13.0.tgz  (sha512 integrity im Lockfile)
node_modules/typescript        7.0.2   https://registry.npmjs.org/typescript/-/typescript-7.0.2.tgz
```
Kopplung: `tauri-specta 2.0.0-rc.29` verlangt in seinem `Cargo.toml` `specta = "=2.0.0-rc.28"` (exakt), `specta-serde`, `specta-typescript` und `specta-util` `0.0.15`, `tauri-specta-macros =2.0.0-rc.29` sowie `tauri "2"` mit Feature `specta`. Die vier Pakete lassen sich also nur gemeinsam ändern.

### 2. Gibt es neuere RCs? (Stand 2026-12-08)
Quellen:
- crates.io API `/api/v1/crates/<name>/versions`
- GitHub API `repos/specta-rs/{tauri-specta,specta}/releases`, `/tags`, `/compare/<tag>...HEAD`

| Paket | getestet | neueste auf crates.io | GitHub |
|---|---|---|---|
| tauri-specta | 2.0.0-rc.29 (2026-11-13) | **2.0.0-rc.29** (2026-11-13), davor rc.28 (2026-11-11), rc.26 (2026-10-21) | Release v2.0.0-rc.29 (2026-11-13), Notes nur „Full Changelog rc.28…rc.29“; **126 Commits auf `main` nach dem Tag, unveröffentlicht** |
| specta | 2.0.0-rc.28 (2026-11-05) | **2.0.0-rc.28** | Tag **v2.0.0-rc.29 existiert** (Commit „:tada: release 2.0.0-rc.29“, 2026-12-08), aber **nicht auf crates.io** veröffentlicht; 399 Commits seit rc.28 |
| specta-typescript / specta-serde | 0.0.15 | 0.0.15 (2026-11-05) | – |

**Ergebnis:** Auf crates.io gibt es **keine neuere RC**; die getestete Kombination ist die neueste veröffentlichte. Unveröffentlichte Korrekturen auf `main` (tauri-specta, Commits vom 2026-12-08, Auswahl):
- `fix(builder): reject commands registered after invoke_handler`
- `fix(events): reject user events in Tauri's reserved tauri:// namespace`
- `fix(events): don't report one event type listed twice as a duplicate`
- `fix(macros): accept attributes on collected commands and events`
- `fix(typescript): don't render the error type in ResultUnknown mode`
- `fix(jsdoc): let unit-payload events emit without an argument`
- `fix(commands): collect up to sixteen arguments`
- `fix(export): reserve the Record and Exclude type names`, `… shadow Promise …`
- `fix(typescript): type channel payloads by their serialized shape`
- `fix(typescript): hide Tauri v3's opaque IPC stand-in definitions`
- dazu mehrere `perf`- und `refactor`-Commits

specta `main` (Auswahl): `fix(serde): avoid the 2^n expansion of flattened optional parts`, `fix(serde): specialise a flattened generic instantiated with Option`, `fix(typescript): emit JSDoc generics as @template tags`, sonst überwiegend Swift/Kotlin/Elm/Zod-Exporter (für ICHI irrelevant).

Bewertung für den ICHI-Gebrauch (Structs, `Option`, intern getaggte Enums, `ErrorHandlingMode::Result`, Events mit `event_name`, wenige Argumente): **Keine** der Korrekturen betrifft einen im Spike genutzten und fehlerhaften Pfad. Die Spike-Tests laufen mit rc.29/rc.28 grün. Relevant für Regeln in T1:
- Keine Eventnamen mit `tauri://`.
- Commands höchstens bis zur Argumentgrenze; die alte Grenze ist nicht gemessen, ICHI-Commands haben 0–2 Argumente.
- Keine DTO-Namen `Record`, `Exclude`, `Promise`, `ReturnType`.
- `#[serde(flatten)]` mit `Option` in DTOs vermeiden.

**Empfehlung:** **Bei `tauri-specta =2.0.0-rc.29` + `specta =2.0.0-rc.28` + `specta-typescript =0.0.15` bleiben.**
- Kein Wechsel auf Git-Revisionen: unveröffentlicht und nicht mit `--locked` aus dem Registry-Index reproduzierbar.
- Sobald tauri-specta rc.30 (mit specta rc.29) auf crates.io erscheint, gezielt neu bewerten: Spike-`cargo test`, `diff` der Bindings, `tsc`, alles ohne GUI.
- Ein Nachtest einer neueren Version war nicht möglich, weil keine veröffentlicht ist. **Offen:** Beobachtung von rc.30.

### 3. Reproduzierbarkeit und CI-Abweichungserkennung (Vorschlag für T1, ohne CI-Datei)
Nachweis im Spike, ohne GUI ausgeführt:
```
cargo test --release --locked --features custom-protocol   -> test result: ok. 7 passed; 0 failed   (6 ts-rs-Exporte + tests::export_specta_bindings)
diff -r <Snapshot>/bindings bindings                       -> exit 0 ("bindings unchanged after locked regeneration")
npm ci --no-audit --no-fund                                 -> added 3 packages
npx tsc -p tsconfig.json                                    -> exit 0
cargo metadata --locked                                     -> lockfile consistent
```
Vorschlag für T1:
1. **Pinning:** In `src-tauri/Cargo.toml`:
   - `tauri-specta = { version = "=2.0.0-rc.29", features = ["derive","typescript"] }`, `specta = { version = "=2.0.0-rc.28", features = ["derive"] }`, `specta-typescript = "=0.0.15"`
   - `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`, `tauri-plugin-single-instance = "=2.5.5"`
   - `ts-rs` **nicht** als Abhängigkeit (Rückfall nur dokumentiert, siehe 5)
   - npm: `"@tauri-apps/api": "2.13.0"` ohne `^`/`~`, `.npmrc` mit `save-exact=true`
   - `Cargo.lock` und `package-lock.json` werden eingecheckt
2. **Keine automatische Aktualisierung:**
   - Dependabot/Renovate für diese Pakete deaktivieren bzw. ignorieren.
   - Updates nur per bewusstem PR mit Nachtest (Schritt 3 und 4).
   - `rust-toolchain.toml` mit fester Rust-Version (getestet: 1.97.0).
3. **Generierung als Test:**
   - Ein `#[test] fn export_bindings()` in `ichi-app` ruft `Builder::export(Typescript::default(), "<repo>/frontend/src/shared/ipc/generated/bindings.ts")` auf, wie `tests::export_specta_bindings` im Spike.
   - Headless, deterministisch, keine Laufzeit-Generierung beim App-Start (im Spike nur per `SPIKE_EXPORT_ONLY`).
   - `ErrorHandlingMode::Result`; jedes Event mit `#[tauri_specta(event_name = "snake_case")]`.
4. **CI-Job „ipc-contract“** (Reihenfolge):
   1. `cargo test -p ichi-app --locked export_bindings`
   2. `git diff --exit-code -- frontend/src/shared/ipc/generated` (Abweichung → rot, laut ADR-0003)
   3. `npm ci`
   4. `npx tsc --noEmit -p frontend` inklusive einer Vertragsdatei wie `typecheck/contract.ts` (`@ts-expect-error` für fehlende Schlüssel und `undefined` statt `null`)
   - Zusätzlich `cargo build --locked` in allen Jobs, damit ein ungewolltes Lockfile-Update rot wird.
5. **Rückfall `ts-rs` 12.0.1:**
   - Gleiche DTO-Formen (im Spike verglichen); Wechsel betrifft nur `shared/ipc`: `#[derive(TS)]` statt `specta::Type`, `api.ts` und Eventnamen von Hand.
   - Pflicht dann: keine 64-Bit-Integer, weil `ts-rs` sie still zu `bigint` macht.
   - Auslöser für den Wechsel, z. B.: tauri-specta wird für Tauri 2 eingestellt, ein blockierender Fehler ohne veröffentlichte Korrektur, oder ein Lizenzwechsel.
