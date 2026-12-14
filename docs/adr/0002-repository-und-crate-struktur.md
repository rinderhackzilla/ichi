# ADR-0002: Repository- und Crate-Struktur

- Status: **Accepted** (2026-12-08)
- Bezug: ADR-0001, ADR-0006, ADR-0009, ADR-0014
- Präzisiert 2026-12-08 (Prüfbefund F2, ohne Änderung der Entscheidung): Modul `providers/` ergänzt.

## Kontext
Der Core muss ohne Tauri und ohne WebView testbar sein. Zwei UI-Kompositionen (Desktop, Fullscreen) teilen sich Daten-, Input- und Designschicht, dürfen aber nicht ineinander greifen. Das Repo ist leer, es gibt keinen Bestand.

## Optionen
1. **Workspace mit zwei Crates** (`ichi-core` als Bibliothek ohne Tauri, `ichi-app` als Tauri-Shell) und **eine** Frontend-App mit `shared/`, `desktop/` und `fullscreen/`.
2. Ein einziges Crate. Einfacher, aber die Grenze Core/Tauri wird nicht erzwungen.
3. Ein Crate pro Modul bzw. Adapter. Überabstraktion bei drei Adaptern.
4. Zwei getrennte Frontend-Builds. Bringt Zustandssynchronisation und doppelten Build (siehe ADR-0009).

## Entscheidung
Option 1.
```
ICHI/
├─ Cargo.toml                  # Workspace
├─ crates/ichi-core/src/       # domain/ store/ library/ adapters/{steam,epic,local}/ providers/{steamgriddb}/ launch/ sessions/ artwork/ input/
├─ src-tauri/                  # ichi-app: commands, events, windows, lifecycle, capabilities
├─ frontend/src/
│  ├─ shared/                  # ipc/ (generated + api.ts), stores, focus/, tokens, ui-primitives, i18n
│  ├─ desktop/                 # Kompositionswurzel Desktop
│  ├─ fullscreen/              # Kompositionswurzel Fullscreen
│  └─ main.tsx
└─ docs/ (ARCHITECTURE.md, TERMINOLOGY.md, adr/)
```

**Regeln**
- `ichi-core` hängt nicht von `tauri` ab. Prüfung über `cargo tree -p ichi-core`.
- Abhängigkeitsrichtung im Core: `library | launch | sessions | artwork | input` → `store | adapters | providers` → `domain`.
  - `adapters` und `providers` kennen `store` nicht.
  - `providers` (Online-Provider nach ADR-0014, das einzige Modul mit Netzwerkzugriff) wird **nur von `artwork`** aufgerufen, angestoßen durch Commands aus `ichi-app`.
  - `adapters` hängen nie von `providers` ab und bleiben offline und nur lesend (ADR-0006).
- `desktop/` und `fullscreen/` importieren nur aus `shared/`, nie voneinander. Durchgesetzt per ESLint-Import-Boundary.
- Generierte IPC-Typen liegen ausschließlich in `frontend/src/shared/ipc/generated/` (ADR-0003).
- Schreibbereiche für parallele Agenten: Core Developer `crates/` und `src-tauri/`, Frontend Developer `frontend/`, Architect `docs/`.

## Konsequenzen
- Der Core ist mit `cargo test` ohne GUI testbar, die Adapter mit Fixture-Ordnern.
- Module lassen sich später ohne API-Bruch in eigene Crates herauslösen.
- Die Werkzeuge (Paketmanager, Node-Version, Lint-Regeln) werden in T1 festgelegt. Das ist kein ADR-Thema.

## Offene Punkte
Keine. Die Detailwahl der Toolchain (pnpm oder npm, Vite-Plugins) trifft der Frontend Developer in T1b.
