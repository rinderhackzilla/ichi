# ADR-0003: IPC-Vertrag und Typ-Sharing

- Status: **Accepted** (2026-12-08). Bedingung (Generatorwahl nach S3): **erfüllt 2026-12-08**, siehe „Generator“. RC-Risiko vom Projektverantwortlichen **akzeptiert 2026-12-08** mit Auflagen (siehe „Freigabe und Auflagen“). Bedingung „Prüfung neuerer RC-Versionen vor T1“: **erfüllt 2026-12-08** (S3-Nachtrag, siehe Auflage 2).
- Bezug: ADR-0001, ADR-0002, ADR-0006, ADR-0007, ADR-0008, ADR-0014
- Präzisiert 2026-12-08 (Prüfbefund F3, ohne Änderung der Entscheidung): `params` nullbar, `provider_status_changed`, DTO-Pfad, Fehlercodes.
- Präzisiert 2026-12-08 (Spike S3, `docs/spikes/S3-toolchain.md`): Generator, Versions-Pinning Tauri, Regel „keine 64-Bit-Integer in DTOs“.
- Präzisiert 2026-12-08 (Entscheidung A des Projektverantwortlichen): Freigabe `tauri-specta` mit Auflagen.
- Präzisiert 2026-12-08 (PV-Entscheidungen O-TC2/O-TC3, ADR-0004): `LAUNCH_NOT_SUPPORTED` festgelegt; Command `game_set_classification`.
- Präzisiert 2026-12-08 (Anfrage Coordinator, gemeinsamer Maßstab für QA, Code Reviewer und Entwickler): Command-Liste T1 mit `adapter_status_list` und `app_status`.

## Kontext
Die WebView spricht nur über Tauri-IPC mit dem Core. Rust- und TS-Typen dürfen nicht auseinanderdriften. Die UI braucht explizite Nullbarkeit (`null` statt `""` oder `0`) und gepushte Zustände ohne Polling.

## Optionen
- Mechanismen: Commands (Request/Response), Events (Push an alle), Channels (Streaming an einen Aufrufer).
- Typ-Generierung:
  - **A `ts-rs`**: nur Typen; die `invoke`-Wrapper werden von Hand geschrieben.
  - **B `tauri-specta`**: Typen, Command-Wrapper und Event-Typen.
  - C handgeschriebene TS-Typen: abgelehnt, sie driften.
  - D OpenAPI/JSON-Schema: überdimensioniert.

## Entscheidung
**Vertragsregeln**

| Mechanismus | Verwendung |
|---|---|
| Command | Abfragen und Befehle, `Result<T, IpcError>` |
| Event | Zustandsänderung. Standard: nur IDs (`library_changed{gameIds}`, `adapter_status_changed{platform}`, `provider_status_changed{provider}` (ADR-0014), `artwork_changed{gameId, kind}` (ADR-0010)), die UI holt per Command nach. **Ausnahmen** mit vollständigem, kleinem Payload: `game_status_changed` (ADR-0007), `session_ended` (ADR-0007), `input_action`/`input_axis`/`input_device` (ADR-0008) |
| Channel | erst bei Bedarf (z. B. Fortschritt langer Operationen) |

- `IpcError = { code: ErrorCode, params: Record<string,string> | null }` mit stabilen Codes.
  - Die Liste ist **nicht abschließend**. Maßgeblich ist das Enum `ErrorCode` im Code; jeder neue Code braucht einen Eintrag im Sprachkatalog.
  - Stand 2026-12-08:
    - allgemein: `NOT_FOUND`, `INVALID_INPUT`, `INTERNAL`
    - Adapter (ADR-0006): `ADAPTER_UNAVAILABLE`, `SCAN_TIMEOUT`, `LIBRARYFOLDERS_MISSING`, `LIBRARYFOLDERS_INVALID` (Steam, nach S4), `MANIFESTS_UNREADABLE` (Epic)
    - Launch (ADR-0007): `LAUNCH_TIMEOUT`, `LAUNCHER_NOT_FOUND`, `EXE_NOT_FOUND`, `URI_HANDLER_FAILED`, `SPAWN_FAILED`, `LAUNCH_NOT_SUPPORTED` (technischer Eintrag, PV-Entscheidung O-TC2, ADR-0004; nicht T1), `NOT_INSTALLED` (ab Konto-Sync, ADR-0007/0015)
    - Konto-Connectors (ADR-0015, mit Stufe 0): `AUTH_REQUIRED`, `AUTH_EXPIRED`, `ACCOUNT_RATE_LIMITED{retryAfterSec}`, `ACCOUNT_UNREACHABLE`, `ACCOUNT_FORMAT_CHANGED`, `INTEGRATION_DISABLED`, `ACCOUNT_PROFILE_PRIVATE`, `AUTH_CANCELLED`, `AUTH_TIMEOUT`; Command `account_connect_cancel(platform)`. Geheimnisse gehen nur in Richtung Core und erscheinen nie in Antworten oder Events.
    - Provider (ADR-0014): `PROVIDER_DISABLED`, `PROVIDER_NO_KEY`, `PROVIDER_INVALID_KEY`, `PROVIDER_OFFLINE`, `PROVIDER_RATE_LIMITED`, `PROVIDER_ERROR`
    - Fenster (ADR-0007): `FOCUS_WINDOW_FAILED`
    - Spielzustand (ADR-0004, ADR-0007; 2026-12-09): `GAME_BUSY` = „Aktion nicht möglich, solange das Spiel startet oder eine aktive Session hat“. Ein Code, eine Bedeutung, zwei Verwendungen: `game_set_classification` (Sperre nach PO-Entscheidung O-TC5a; Command nicht in T2) und `game_launch` (kein zweiter Start aus ICHI bei `launching`/`running`, PO-Entscheidung 2026-12-09). Ein Text im Sprachkatalog genügt für beide.
    - Artwork (ADR-0010): `ARTWORK_FORMAT_UNSUPPORTED`, `ARTWORK_TOO_LARGE`, `ARTWORK_FILE_NOT_FOUND`, `ARTWORK_DECODE_FAILED`, `ARTWORK_WRITE_FAILED`
  - **Keine Texte** aus Rust: Lesbare Meldungen erzeugt das Frontend aus seinem Sprachkatalog (DE/EN).
  - Keine Pfade oder Stacktraces in `params`, außer wenn für den Nutzer bestimmt (z. B. der Pfad bei `EXE_NOT_FOUND`).
- IPC-DTOs liegen im Crate `ichi-app`, also im Ordner `src-tauri/src/ipc/` (ADR-0002), und werden aus Domänentypen gemappt. Die Domäne kennt kein `serde` für die UI.
- **Bibliotheksabfrage** (Präzisierung 2026-12-08, CD RQ-TC1/TC2): `library_list` liefert alle nicht entfernten Einträge inklusive technischer und vom Nutzer ausgeblendeter, mit `isTechnical` und `hidden`. Sichtbarkeit, Zähler und Suchhinweise berechnet ein einziger Selektor in `frontend/src/shared/library/` (ADR-0004, „Technische Komponenten“). Es gibt keinen eigenen Zähler-Command. `isTechnical` ist die **effektive** Klassifizierung (manuell vor automatisch, ADR-0004).
- **Klassifizierung korrigieren** (PV-Entscheidung O-TC3, nicht T1): Command `game_set_classification(gameId, target: 'game' | 'technical' | 'auto')`, `auto` setzt auf „automatisch“ zurück; Antwort `Result<(), IpcError>` (`NOT_FOUND`, `INVALID_INPUT`, `GAME_BUSY` bei `launching` oder offener Session, PO-Entscheidung O-TC5a); danach Event `library_changed{gameIds}`. `GameDto` erhält dafür `classificationSource: 'auto' | 'manual'` und `autoClassification: 'game' | 'technical'` (CD RQ-TC4).
- **Command-Liste T1** (Stand 2026-12-08; die vollständige Liste ergibt sich aus den generierten Typen, ADR-0003 CI-Check):

  | Command | Antwort | Event | Bezug |
  |---|---|---|---|
  | `library_list()` | `GameDto[]` (alle nicht entfernten Einträge, mit `isTechnical`, `hidden`) | `library_changed{gameIds}` | ADR-0004 |
  | `adapter_status_list()` | `AdapterStatusDto[]` mit `{platform, state: 'ok' \| 'not_installed' \| 'error', errorCode: ErrorCode \| null, scanning: boolean, lastSuccessAt: string \| null}` (`lastSuccessAt` ISO 8601 UTC; `errorCode` nur bei `state = 'error'`, sonst `null`) | `adapter_status_changed{platform}`; die UI holt danach per `adapter_status_list()` nach | ADR-0006 (Fehlerisolation, RQ-ES1/ES4) |
  | `app_status()` | `{dbReadOnly: boolean, dbReadOnlyReason: 'BACKUP_FAILED' \| 'DB_NEWER_VERSION' \| null}` (`dbReadOnlyReason` nur bei `dbReadOnly = true`, sonst `null`) | **kein Event**; der Zustand entsteht nur beim Start (ADR-0005) und ändert sich während der Laufzeit nicht, die UI fragt einmal beim Start ab | ADR-0005 (Backup, Downgrade-Schutz) |

  - `BACKUP_FAILED`: Backup vor der Migration fehlgeschlagen, nicht migriert. `DB_NEWER_VERSION`: `user_version` größer als vom Binary unterstützt (Downgrade-Schutz). Beide sind Werte dieses Status-Felds, keine `ErrorCode`-Werte.
  - Nach T1 kommen u. a. ~~`sources_available()` (ADR-0006)~~ `source_list()` und die übrigen Quellen- und Manuell-Commands (ADR-0016), `game_get`, `game_launch`, `game_set_classification` hinzu.
  - Fehlercodes nach ADR-0016 (mit dem Umsetzungsauftrag): `SOURCE_PATH_INVALID`, `SOURCE_NOT_CONFIGURED`, `LOCAL_DUPLICATE{gameId}`, `LOCAL_TARGET_PLATFORM_OWNED{gameId}`, `LOCAL_TARGET_INVALID`.
  - Abgleich Design 2026-12-10 (ADR-0016, RQ-SM1–SM5): Dateien und Ordner kommen nur als `pickRef` aus Dialogen des Core (`local_game_pick_exe`, `local_game_pick_folder`, `source_pick_folder`); `sgdb_candidate_preview`; `manual_overlap_keep_both`; Event `manual_overlap_detected`; `GameDto` mit `playtimeSource`, `playtimePlatform?`, `overlap?` (ein ausgewiesener Spielzeitwert, kein `ichiPlaytimeMinutes`, Spielzeit-Grundsatz ADR-0004); `game_get` mit Feldern manueller Spiele.
- Optionale Felder sind `Option<T>` und werden in TS zu `T | null`, nicht zu `undefined` oder optionalen Keys. Zeitstempel sind ISO-8601-Strings in UTC.
- Namenskonvention: Commands und Events in `snake_case`, Felder in `camelCase` (`#[serde(rename_all = "camelCase")]`).
- CI-Check: Nach der Generierung muss `git diff --exit-code frontend/src/shared/ipc/generated` leer sein.

**Generator (eingetragen 2026-12-08 nach Spike S3)**

*Durch Spike nachgewiesen (S3):*
- `tauri-specta` 2.0.0-rc.29 (mit `specta` 2.0.0-rc.28, `specta-typescript` 0.0.15) erfüllt alle funktionalen Kriterien: typisierte Commands, typisierter Fehler (`ErrorHandlingMode::Result`), typisierte Events, `Option<T>` → `T | null`, Tagged Union, camelCase, headless Export per `#[test]`, deterministische Ausgabe (CI-Diff).
- `ts-rs` 12.0.1 ist stabil, erzeugt aber nur Typen; Command-Wrapper und Eventnamen entstehen von Hand. `u64` wird **still** zu `bigint` (zur Laufzeit falsch).
- `tauri-specta` ist **nur Release Candidate** (stabil ist nur 1.0.2 für Tauri 1); zwischen den RCs gab es Breaking Changes. Das Bewertungskriterium „stabil“ ist damit **formal nicht erfüllt**.

*Entscheidung Architect:* **B `tauri-specta`, exakt gepinnt.** Das RC-Risiko hat der Projektverantwortliche am 2026-12-08 akzeptiert (siehe „Freigabe und Auflagen“).
- Begründung: Nur B verhindert Drift bei Command-Namen, -Argumenten, Fehlertyp und Eventnamen; genau das ist das Ziel dieses ADR. Das RC-Risiko ist begrenzt, weil die Versionen exakt gepinnt werden (kein stilles Update) und die generierten Dateien eingecheckt und per CI-Diff geprüft sind.
- Verbindliche Einstellungen:
  - `Cargo.toml`: `tauri-specta = "=2.0.0-rc.29"`, `specta = "=2.0.0-rc.28"`, `specta-typescript = "=0.0.15"`. Ein Update ist eine bewusste Änderung mit Neugenerierung und Review.
  - `ErrorHandlingMode::Result` (Standard `Throw` verliert den Fehlertyp).
  - Eventnamen per `#[tauri_specta(event_name = "…")]` in `snake_case` (Standard wäre kebab-case).
  - Export in einem `#[test]` nach `frontend/src/shared/ipc/generated/`; CI-Check wie oben.
  - Die UI verwendet für Daten aus dem Core die Typen `*_Serialize` (nicht den Vereinigungs-Alias). `shared/ipc/` re-exportiert sie unter den fachlichen Namen (z. B. `GameDto`), damit Komponenten das Suffix nicht sehen.
  - Kein `serde_json::Value` in DTOs (ohne Feature-Flag nicht abbildbar, und untypisiert).
- **Ausweichplan (dokumentierte Rückfalloption):** Fällt B weg (Bruch bei einem Update, kritischer Fehler ohne Korrektur, Projekt eingestellt), wechselt ICHI auf A `ts-rs` (=12.0.1, exakt gepinnt) mit handgeschriebenem `shared/ipc/api.ts` und handgeschriebenen Eventnamen. Die Typformen sind laut S3 identisch. Im Frontend ist **nur `frontend/src/shared/ipc/`** betroffen, im Core nur die Derive-Attribute in `src-tauri/src/ipc/`; Komponenten bleiben unverändert. Beim Wechsel kommt der Lint gegen 64-Bit-Integer dazu (siehe Regel unten).

**Freigabe und Auflagen** (Entscheidung A des Projektverantwortlichen, 2026-12-08)
- *Entscheidung PV:* `tauri-specta` ist grundsätzlich freigegeben, das RC-Risiko ist akzeptiert.
- *Auflagen, technisch umgesetzt durch diese Regeln (Entscheidung Architect):*
  1. **Pinning:** Fest gepinnt wird genau die getestete Version. Maßgeblich ist der Stand aus S3 (`tauri-specta =2.0.0-rc.29`, `specta =2.0.0-rc.28`, `specta-typescript =0.0.15`, `specta-serde =0.0.15`, falls direkt verwendet), bzw. die nach der RC-Prüfung (Punkt 2) bestätigte Version. In `Cargo.toml` stehen nur `=`-Angaben, keine Bereiche (`^`, `~`, `*`, `>=`). `Cargo.lock` wird eingecheckt, CI baut mit `--locked`. Gleiches gilt für `@tauri-apps/api` in `package.json` (exakte Version, Lockfile, Installation per `npm ci` bzw. `pnpm install --frozen-lockfile`).
  2. **Prüfung neuerer RC-Versionen vor der Übernahme:** **erfüllt 2026-12-08** (`docs/spikes/S3-toolchain.md`, Nachtrag).
     - *Durch Prüfung nachgewiesen:* Auf crates.io gibt es kein neueres RC; die getestete Kombination ist die neueste veröffentlichte. Korrekturen existieren nur unveröffentlicht auf `main` (tauri-specta, specta); keine betrifft einen von ICHI genutzten, fehlerhaften Pfad. Die vier Pakete sind gekoppelt (`tauri-specta` verlangt `specta =2.0.0-rc.28` und `specta-*` 0.0.15) und lassen sich nur gemeinsam ändern.
     - *Entscheidung Architect:* Pin bleibt `tauri-specta =2.0.0-rc.29`, `specta =2.0.0-rc.28`, `specta-typescript =0.0.15` (transitiv `tauri-specta-macros` rc.29, `specta-macros` rc.28, `specta-serde`/`specta-util` 0.0.15, über `Cargo.lock` festgelegt). **Keine Git-Revisionen** (nicht aus dem Registry-Index reproduzierbar, nicht mit `--locked` prüfbar).
     - **Neu bewerten**, sobald `tauri-specta` rc.30 auf crates.io erscheint: Spike-`cargo test`, `diff` der Bindings, `tsc`, ohne GUI.
     - **Regeln für T1** (abgeleitet aus den unveröffentlichten Korrekturen):
       - keine Eventnamen im Namensraum `tauri://`
       - keine DTO- oder Typnamen `Record`, `Exclude`, `Promise`, `ReturnType`
       - kein `#[serde(flatten)]` mit `Option` in DTOs
       - Commands mit wenigen Argumenten (ICHI: 0–2); mehr Parameter als DTO bündeln
  3. **Reproduzierbare Generierung:** Die Bindings entstehen nur über einen `#[test]` (headless, ohne Fenster) mit fester Ausgabedatei unter `frontend/src/shared/ipc/generated/`. Die Ausgabe ist deterministisch (S3: zweimal erzeugt, `diff` leer). Die Rust-Toolchain ist per `rust-toolchain.toml` fest auf **1.97.0** (S3). Generierte Dateien werden eingecheckt und nie von Hand bearbeitet.
  4. **CI-Prüfung „generierte Typen aktuell“:** Ein Pflicht-Job führt den Export-Test aus und danach `git diff --exit-code frontend/src/shared/ipc/generated`. Jede Abweichung zwischen Rust-Schnittstelle und eingecheckten TS-Typen lässt den Job **fehlschlagen**; ein Merge ist dann nicht möglich. Zusätzlich läuft `tsc --noEmit` über das Frontend.
  5. **Rückfalloption:** `ts-rs =12.0.1` bleibt dokumentiert (Ausweichplan oben).
  6. **Keine automatische Aktualisierung:** kein Dependabot- oder Renovate-Automerge; Update-Bots dürfen höchstens Hinweise erzeugen, für `tauri*`, `specta*`, `tauri-specta` und `@tauri-apps/*` auch das nicht ohne Review. Ein Update ist eine bewusste Änderung mit Neugenerierung, CI-Lauf und Review.

**Regel: keine 64-Bit-Integer in IPC-DTOs** (Entscheidung Architect nach S3)
- In DTOs sind `u64`, `i64`, `usize`, `isize`, `u128`, `i128` verboten. Erlaubt: `u32`/`i32` für Zähler und IDs mit kleinem Bereich, `f64` für Größen (z. B. Bytes), ISO-8601-Strings für Zeitstempel, Strings für UUIDs.
- Durchsetzung: `tauri-specta` verweigert den Export (`BigInt-style types forbidden`); beim Ausweichplan A ist ein Grep-/Lint-Check in der CI nötig.
- Domäne und DB dürfen 64-Bit-Werte nutzen; das Mapping in `src-tauri/src/ipc/` wandelt um.

**Tauri-Version** (Entscheidung Architect nach S3)
- ICHI bleibt auf **Tauri 2.x**. Gepinnt wird exakt auf die in S3 geprüfte Linie: `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`, `tauri-plugin-single-instance = "=2.5.5"`, npm `@tauri-apps/api` `2.13.0`.
- Hintergrund: crates.io führt als neueste Version **Tauri 3.0.0-alpha** (ebenso das Single-Instance-Plugin 3.0.0-alpha). `cargo add` ohne Version zieht zwar 2.x, die Angabe muss aber explizit sein.
- Ein Wechsel auf Tauri 3 ist eine eigene Architekturentscheidung (neues ADR oder Supersede), kein Routine-Update. Patch-Updates innerhalb von 2.x sind bewusste Änderungen mit erneutem Lauf der S3-Prüfungen (CSP, Single Instance, Generator).

## Konsequenzen
- Die UI sieht nur generierte Typen. Ein Vertragsbruch fällt im Build oder in der CI auf.
- Ein Generatorwechsel (Ausweichplan A) betrifft nur `shared/ipc/` und die Derives in `src-tauri/src/ipc/`, nicht die Komponenten.
- Die exakten Pins machen Updates von Tauri und Generator zu bewussten, reviewten Änderungen.

## Offene Nachweise
- ~~S3: Generatorwahl~~ → erledigt 2026-12-08 (siehe „Generator“).
- Geheimnisse (z. B. der API-Key aus ADR-0014) werden nie in Command-Antworten oder Events übertragen. Für sie gibt es nur Commands, die schreiben, und Status-Commands.

## Offene Bedingungen
- ~~Vor T1: Prüfung neuerer `tauri-specta`-RC-Versionen~~ → erfüllt 2026-12-08, Pin unverändert (Auflage 2).
- Beobachtung: Erscheinen von `tauri-specta` rc.30 auf crates.io → gezielte Neubewertung (kein Blocker).
- ~~RC-Risiko `tauri-specta` (PV)~~ → akzeptiert 2026-12-08 mit Auflagen.
