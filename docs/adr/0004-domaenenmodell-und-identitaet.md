# ADR-0004: Domänenmodell und Identität

- Status: **Accepted** (2026-12-08). Bedingung (Nachweis `LastPlayed` in S4): **erfüllt 2026-12-08**, `platform_last_played_at` wird aufgenommen (siehe unten). Offen bleibt die semantische Gegenprobe in S2.
- Bezug: E1, E2, E3, E5, E6 (präzisiert), D1; ADR-0006, ADR-0010, ADR-0013, ADR-0014
- Präzisiert 2026-12-08 (Spike S4, `docs/spikes/S4-steam-fixtures.md`): `platform_last_played_at`; `removed`-Regel bei unvollständigem Scan.
- Präzisiert 2026-12-08 (Entscheidung C des Projektverantwortlichen): Klassifizierung technischer Komponenten, Standard ausgeblendet.
- Präzisiert 2026-12-08 (CD RQ-TC1–TC3, `creative-foundation.md` §4.7, `empty-states.md` ES-3): Filterort in die UI verlegt (ein gemeinsamer Selektor), Zähler je Quelle, offene Produktfragen O-TC1–O-TC3.
- Präzisiert 2026-12-08 (Entscheidungen des PV zu O-TC1–O-TC4): Fullscreen ohne technische Einträge, kein Start und keine Sessions für technische Einträge, manuelle Klassifizierung durch den Nutzer, automatische Klassifizierung nur nach expliziten Merkmalen.
- Präzisiert 2026-12-08 (CD RQ-TC4/RQ-TC5, `creative-foundation.md` §4.7.1): DTO-Felder und Command der Korrektur, Erhalt von Sessions, Spielzeit und Favorit; offene Produktfrage O-TC5.
- Präzisiert 2026-12-09 (PO-Entscheidung E3 = O-TC5a „ja“): Umklassifizierung gesperrt, solange ein Spiel startet oder eine aktive Session hat. O-TC5b bleibt offen.
- Geändert 2026-12-10 (PO-Vorgabe hybrides Modell und P1–P6, ADR-0015 Accepted): Konto-Daten als zusätzliche Quelle eines Listings, Plattform-Spielzeit (Konto und Steam `localconfig.vdf`), Erfolge, Metadaten, weitere Plattformen. E1 bleibt. E2 neu: nicht installierte Spiele werden angezeigt (P1). Abschnitt „Konto-Daten (ADR-0015)“ unten.
- Geändert 2026-12-10 (A1–A8 und Q0–Q6, ADR-0016 **Accepted**): Plattformquellen nur nach Hinzufügen durch den Nutzer; manuelle Spiele mit bearbeitbarem Startziel, Parametern, Arbeitsordner und Installationspfad; keine Duplikate innerhalb einer Quelle; Entfernen bzw. Deaktivieren einer Plattform ändert keine Daten.

## Kontext
- Das Modell soll kanonisch sein, sodass Merge und Split später ohne Umbau möglich sind. Im MVP gilt 1 Listing = 1 Game (E1).
- Die UI braucht eine stabile `gameId` über Re-Importe hinweg (Fokuswiederherstellung).
- Sessions müssen ein entferntes Spiel überleben.
- ~~`localconfig.vdf` ist zurückgestellt.~~ Seit 2026-12-10 (P4) liest der Steam-Adapter daraus nur `Playtime` und `LastPlayed` (ADR-0013 #4). Weitere Plattform-Spielzeit kommt aus Konto-Connectors (ADR-0015).

## Optionen
1. **Kanonisches Modell mit 1:1-Zuordnung im MVP**: Game → Edition → PlatformListing → Installation.
2. Flaches Modell „Listing = Spiel“. Für späteres Merge wäre eine Migration aller Referenzen nötig. Widerspricht E1 („ohne Umbau“).
3. Kanonisches Modell mit Titel-Auto-Merge. Durch E1 ausgeschlossen.

Löschsemantik (Befund B1):
- a) **Soft-Delete über `removed` für alle Quellen**
- b) `session.installation_id` nullable mit `ON DELETE SET NULL` und hartem Löschen lokaler Spiele

## Entscheidung
Option 1, Löschsemantik a).

| Entität | Felder (MVP) | Regeln |
|---|---|---|
| `game` | `id` (UUID v4), `display_title`, `sort_title`, `favorite`, `hidden`, `added_at` | Wird beim ersten Sehen des Listings erzeugt und nie neu erzeugt. `sort_title`: ohne führende Artikel, Sonderzeichen und ™®©, kleingeschrieben. |
| `edition` | `id`, `game_id`, `name`, `is_default` | Im MVP genau eine Default-Edition pro Game; ermöglicht späteres Merge. |
| `platform_listing` | `id`, `edition_id`, `platform` (`steam`/`epic`/`local`), `external_id`, `title_raw`, `classification` (`game`/`technical`, automatisch), `classification_override?` (`game`/`technical`, manuell), `platform_last_played_at?`, `first_seen_at`, `last_seen_at` | `UNIQUE(platform, external_id)` ist der Scan-Anker. Steam: appid. Epic: `namespace:catalogItemId:appName` [A]. Local: UUID. |
| `installation` | `id`, `listing_id`, `install_path`, `launch_exe?`, `launch_args?`, `working_dir?` (neu, ADR-0016, nur manuelle Spiele), `state` (`installed`/`missing`/`removed`), `last_verified_at` | siehe Zustandsregeln |
| `session` | `id`, `game_id`, `installation_id` (NOT NULL), `started_at`, `ended_at?`, `last_seen_at`, `origin` (`ichi_launch`/`detected`), `end_reason?` (`process_exit`/`ichi_closed`/`recovered_crash`), `pid`, `process_start_time` | ADR-0007. Nur lokal (E5). |
| `artwork` | siehe ADR-0010 (inklusive Overrides nach D1) | |

**Zustandsregeln und Löschen**
- `installed`: Die Quelle meldet die Installation, und das Verzeichnis bzw. die Exe existiert.
- `missing`: Die Quelle meldet sie, aber Verzeichnis oder Exe fehlen, **oder** sie liegt in einer gelisteten, aber nicht erreichbaren Bibliothek (Präzisierung 2026-12-08, siehe „Abwesenheit belegt“). Die UI zeigt den Status `missing`.
- `removed`:
  - Für Steam und Epic: Das Listing fehlt in einem **erfolgreichen** Scan **und** seine Abwesenheit ist belegt (Präzisierung 2026-12-08, siehe „Abwesenheit belegt“).
  - Für lokale Spiele: Der Nutzer hat das Spiel entfernt.
  - Das Spiel wird nicht angezeigt (E2 alt; seit P1 Ausnahme für Konto-Einträge, siehe „Konto-Daten“), Game, Listing, Installation, Sessions und Artwork bleiben erhalten.
- **Es wird nie hart gelöscht.** Fremdschlüssel stehen auf `ON DELETE RESTRICT`. Damit bleibt `session.installation_id` immer gültig, und die Zusage „Sessions bleiben am Game“ gilt.
- **Einzige Ausnahme (PO M2, 2026-12-10):** „Synchronisierte Daten entfernen“ beim Trennen eines Kontos (ausdrücklich bestätigt, Standard aus, O-AC1) löscht ausschließlich die Konto-Daten dieser Plattform: `account_entitlement`, `platform_playtime` mit `source = account`, `achievement`, `listing_metadata` mit Konto-Quelle. Nicht gelöscht werden `game`, `edition`, `platform_listing`, `installation`, `session` (ICHI-Spielzeit), Favoriten, `classification_override`, manuelle Spiele, manuelles Artwork (`is_override = 1`), `provider_game_link`, `manual_platform_overlap` und Einstellungen. Ein Listing, das nur aus dem Sync stammte, bleibt erhalten und wird ausgeblendet (keine aktive Seite). Die vier Tabellen hängen nur am Listing und haben keine abhängigen Zeilen; die Löschung braucht daher keine Kaskade.
- Steam und Epic: Bei einer Neuinstallation kommt dieselbe `gameId` zurück.
- ~~Lokal: Fügt der Nutzer dieselbe Exe erneut hinzu, entsteht ein neues Listing mit neuer UUID.~~ Geändert 2026-12-10 (ADR-0016, A7): Eine Exe kommt unter den nicht entfernten manuellen Spielen höchstens einmal vor (`LOCAL_DUPLICATE`). Die Exe eines entfernten manuellen Spiels reaktiviert den bestehenden Eintrag mit derselben `gameId` und ICHI-Spielzeit (Q5). Eine Exe, die bereits Startziel eines Plattformspiels ist, wird nicht als manuelles Spiel angenommen (Q6, `LOCAL_TARGET_PLATFORM_OWNED`).
- **Quelle nicht aktiv** (ADR-0016): Für eine nicht hinzugefügte, entfernte oder deaktivierte Plattform läuft kein Scan und kein Sync. Das gilt je Seite: Ist die lokale Erkennung aus, ändert sich `installation.state` nicht; ist das Konto aus oder getrennt, ändert sich `account_entitlement` nicht. Die jeweils aktive Seite arbeitet normal weiter. Angezeigt wird ein Listing nur, wenn eine aktive Seite (lokal oder Konto) es trägt; manuelle Spiele sind immer aktiv.
- Ein fehlgeschlagener Scan ändert keinen Zustand (ADR-0006). Dasselbe gilt, wenn `detect` `NotInstalled` oder `Error` meldet (Präzisierung 2026-12-08): Es findet kein Scan statt, und kein Listing wird `missing` oder `removed`. Der Adapter-Status zeigt den Grund.

**Abwesenheit belegt** (Präzisierung 2026-12-08 nach S4; Entscheidung Architect)
- *Durch Spike nachgewiesen (S4):* Ein Scan kann erfolgreich sein und trotzdem Teile nicht sehen: Auf dem Prüfrechner war eine Bibliothek in `libraryfolders.vdf` gelistet, ihr Ordner fehlte (veralteter Eintrag, ebenso bei abgezogener externer Platte). Defekte Manifeste kommen vor (abgeschnitten, leer, ohne Pflichtfeld).
- *Regel:* Ein Listing, das im Snapshot fehlt, wird nur dann `removed`, wenn der Adapter seine Abwesenheit **belegt**. Der Snapshot (ADR-0006) meldet dafür zusätzlich `unavailable_roots` (gelistete, aber nicht erreichbare Bibliotheken bzw. Ordner) und `unreadable_ids` (IDs, deren Quelldatei vorhanden, aber nicht verwertbar ist). `library::reconcile` entscheidet je fehlendem Listing:

  | Lage des fehlenden Listings | Ergebnis |
  |---|---|
  | `external_id` in `unreadable_ids` (defektes oder nicht vollständig installiertes Manifest) | **keine Änderung** |
  | `install_path` liegt unter einem Eintrag aus `unavailable_roots` | `missing` (nicht startbar, kommt beim nächsten Scan mit erreichbarer Bibliothek zurück auf `installed`) |
  | `install_path` liegt in einer erreichbaren, gelisteten Bibliothek | `removed` |
  | `install_path` liegt in keiner gelisteten Bibliothek mehr (Bibliothek in Steam entfernt) | `removed` |
  | Der Adapter konnte einer defekten Datei **keine** ID zuordnen (z. B. Epic, Dateiname ≠ ID), oder das Auflisten einer Bibliothek schlug mit einem I/O-Fehler fehl (`unattributed_errors`, ADR-0006) | in diesem Scan wird **kein** Listing dieser Quelle `removed`; `missing` nach Pfadprüfung bleibt möglich |
  | Epic: Manifest-Ordner existiert, ist lesbar und enthält kein Manifest für das Listing (auch: Ordner leer) | `removed` (Abwesenheit belegt) |
  | Epic: Manifest-Ordner fehlt oder ist nicht lesbar | kein Scan bzw. Scan-Fehler (ADR-0006), **keine Änderung**; ein leerer Ordner ist nur dann ein Beleg, wenn er selbst existiert und lesbar ist |

- Dieselbe appid in zwei Steam-Bibliotheken ergibt **ein** Listing (`UNIQUE(platform, external_id)`); maßgeblich ist der Eintrag mit vorhandenem Installationsordner, sonst der aus der ersten Bibliothek in `libraryfolders.vdf` (ADR-0006).
- Pfadvergleiche sind normalisiert (`/` → `\`, ohne abschließenden Trenner) und ignorieren Groß-/Kleinschreibung.
- Damit entfernt das Abziehen einer externen Platte keine Spiele aus der Bibliothek (E2), und ein einzelnes defektes Manifest lässt kein Spiel verschwinden.
- Klarstellung 2026-12-08 (Frage des Core Developers): Eine **unerreichbare Steam-Bibliothek** führt nie zu `removed`, sondern zu `missing`. Die Formulierung „fehlt in einem erfolgreichen Scan“ gilt nur zusammen mit dieser Tabelle.
- Ein endgültiges Löschen aus Datenschutzgründen (etwa „Verlauf löschen“) ist eine spätere Produktfunktion mit eigener Regel.

**Technische Komponenten** (Entscheidung C des Projektverantwortlichen, 2026-12-08)
- *Entscheidung PV:* Steamworks Common Redistributables (`228980`) und vergleichbare technische Komponenten und Werkzeuge werden **standardmäßig ausgeblendet**. Es wird **nichts gelöscht** und **nichts beim Scan oder aus der Datenbank ausgeschlossen**. Eine Einstellung zum Einblenden ist vorgesehen.
- *Technische Umsetzung (Entscheidung Architect):*
  - **Kennzeichnung am Listing:** `platform_listing.classification TEXT NOT NULL DEFAULT 'game' CHECK (classification IN ('game','technical'))`, Teil der T1-Migration (ADR-0005). Das ist die **automatische** Klassifizierung.
  - **Herkunft:** Der Adapter liefert die automatische Klassifizierung im Snapshot (ADR-0006). Im MVP stammt sie ausschließlich aus einer **Liste bekannter IDs je Plattform** im Adapter, für Steam beginnend mit `228980` (Regel O-TC4 unten). `library::reconcile` schreibt den Wert bei jedem Scan; eine erweiterte Liste wirkt also beim nächsten Scan auch auf bestehende Listings, **außer** dort, wo der Nutzer manuell klassifiziert hat.
  - **Manuelle Klassifizierung** (O-TC3, siehe unten): `platform_listing.classification_override TEXT NULL CHECK (classification_override IN ('game','technical'))`; `NULL` bedeutet „automatisch“.
  - **Effektive Klassifizierung** = `classification_override ?? classification`. Alle Regeln dieses und anderer ADRs, die von „technisch“ sprechen (Selektor, `isTechnical`, Start, Session-Tracking), meinen die effektive Klassifizierung. Sie wird an genau einer Stelle im Core berechnet (Domänenfunktion), nicht in SQL-Abfragen verstreut.
  - Technische Listings durchlaufen dieselben Zustandsregeln (`installed`/`missing`/`removed`) und Identitätsregeln wie Spiele; sie erhalten ein `game` und eine `gameId`.
  - Die Klassifizierung ist unabhängig von `game.hidden` (Nutzer blendet ein Spiel aus). Beide Filter wirken zusammen.
  - Ein Game gilt als technisch, wenn die effektive Klassifizierung seines Listings `technical` ist (E1: 1 Listing = 1 Game).
  - **Abfrage- und Filterregel** (geändert 2026-12-08 nach CD RQ-TC1; ersetzt „Filter im Core“):
    - *Entscheidung Architect:* `library_list` liefert **alle** nicht entfernten Einträge, auch technische und vom Nutzer ausgeblendete, jeweils mit `isTechnical` und `hidden`. Der Sichtbarkeitsfilter liegt **in der UI, an genau einer Stelle**: ein reiner Selektor in `frontend/src/shared/library/` (z. B. `selectVisibleGames(games, settings, mode)`), den Desktop und Fullscreen verwenden. Keine Komponente filtert selbst nach `isTechnical` oder `hidden`. Der Selektor ist mit Tests abgedeckt (AK-TC1–TC8).
    - Begründung: Die Suche läuft ohnehin im Frontend über `library_list` (README, RQ-F1). Der Suchhinweis „ausgeblendete Treffer“ (ES-5, AK-TC4) und der Zähler „Derzeit ausgeblendet: n“ brauchen daher die Einträge selbst; ein Core-Filter bräuchte pro Suchbegriff eine Zusatzanfrage oder würde die Suche in den Core verlegen. Technische Einträge sind wenige; Datenmenge und Leistung sind unkritisch. Der Filter ist Darstellung, keine Zugriffskontrolle; Sicherheit hängt nicht daran.
    - Der Selektor wirkt auf Raster, Liste, Suche, Zähler, Quellenchips, Favoriten und „Weiterspielen“ (dort technische Einträge immer aus, §4.7). Die Einstellung wirkt ohne neuen Scan und ohne neue Abfrage (AK-TC3).
    - Der Selektor erhält den Modus (`desktop`/`fullscreen`). Im **Fullscreen** sind technische Einträge **immer** ausgeblendet, unabhängig von `show_technical_components` (O-TC1, entschieden). Die Einstellung wirkt nur im Desktop.
    - `game_get` liefert technische Einträge wie bisher, mit Kennzeichen.
  - **Zähler je Quelle (RQ-TC2):** ergeben sich ohne eigenen Command aus `library_list`: Anzahl der Einträge mit `isTechnical = true` je `platform`, nur aktive Quellen (~~`sources_available`~~ `source_list`, ADR-0016). Dieselbe Ableitung liefert „Derzeit ausgeblendet: n“ und „+ n technische Komponenten“ in Einstellungen › Quellen. Die Ableitung gehört in denselben Modulordner wie der Selektor.
  - **Einstellung:** `show_technical_components`, Standard `false` (ausgeblendet), gespeichert in `setting` (ADR-0005) und von der UI gelesen. Solange die Tabelle `setting` noch nicht existiert (T1), gilt der Standard.
  - **DTO:** `GameDto` enthält `isTechnical: boolean` (effektive Klassifizierung) und `hidden: boolean`. Für die Korrektur-UI (nicht T1, CD RQ-TC4) kommen dazu: `classificationSource: 'auto' | 'manual'` (Herkunft der wirksamen Einstufung) und `autoClassification: 'game' | 'technical'` (die automatische Einstufung, für „Zurück zur automatischen Einstufung ({Ergebnis})“).
- **Entscheidungen des PV vom 2026-12-08 zu O-TC1–O-TC4** (ersetzen die bisherige Tabelle offener Produktfragen) und ihre technische Umsetzung (Entscheidung Architect):

  | Nr. | Entscheidung PV | Technische Festlegung |
  |---|---|---|
  | **O-TC1** | Technische Komponenten werden im Fullscreen grundsätzlich ausgeblendet, auch bei eingeschalteter Einstellung. | Selektor mit `mode`; im Fullscreen ist `isTechnical` immer ausgeblendet (Raster, Suche, Zähler, „Weiterspielen“). Fullscreen braucht kein Badge „Technisch“ und keine Detailansicht für technische Einträge. |
  | **O-TC2 / RQ-TC3** | Technische Komponenten können nicht über ICHI gestartet werden. Für sie werden keine Spielsitzungen und keine Spielzeit erfasst. | **Start:** Für technische Einträge wird kein `launch_spec` gebildet. `game_launch` lehnt sie **im Core** ab (nicht nur in der UI) mit `LAUNCH_NOT_SUPPORTED` (ADR-0003, ADR-0007). Die UI zeigt keinen Spielen-Button, sondern den CD-Hinweis. **Sessions:** Der Pfad-Index des Session-Trackers enthält keine Installationen technischer Listings (ADR-0007). Daraus folgen: keine Session, kein Status `launching`/`running`, kein `game_status_changed` aus dem Tracker, keine ICHI-Spielzeit. |
  | **O-TC3** | Der Nutzer kann die Klassifizierung manuell korrigieren, in beide Richtungen. Manuelle Klassifizierungen werden dauerhaft gespeichert und von späteren Bibliotheksimporten (Scan/Reconcile) nie überschrieben. | Feld `classification_override` (siehe oben). `library::reconcile` schreibt **nur** `classification`, nie `classification_override`. Command `game_set_classification(gameId, target: 'game' \| 'technical' \| 'auto')` (CD RQ-TC4): `game`/`technical` setzt `classification_override`, `auto` setzt es auf `NULL`; danach `library_changed{gameIds}`; der Session-Tracker behandelt seinen Pfad-Index wie in ADR-0007 („Erkennung“): als veraltet markiert und vor dem nächsten Abgleich unter dem Tracker-Lock neu aufgebaut. Die manuelle Klassifizierung bleibt bei `missing`, `removed` und Neuinstallation erhalten, weil das Listing erhalten bleibt (Identitätsregeln oben). |
  | **O-TC4** | Automatische Klassifizierung im MVP nur anhand expliziter, bekannter Merkmale und IDs; keine automatische Einstufung allein anhand von Namensmustern. | Im MVP nur die ID-Liste im Adapter (Steam: `228980`). Ein weiteres Merkmal ist nur zulässig, wenn die Quelle es als eigenes Feld liefert (z. B. ein Typfeld im Epic-Manifest, falls der Epic-Teil von S4 eines nachweist), und es wird per Review in dieses ADR und ADR-0006 aufgenommen. Namensmuster („Redistributable“, „SDK“, „Dedicated Server“) sind **ausgeschlossen**. „Kein startbares Ziel“ ist kein Klassifizierungskriterium. |

- **Folgeregeln (Entscheidung Architect):**
  - ~~**Umklassifizierung mit laufender Session** (Spiel → technisch, während der Tracker eine offene Session dazu hält): Die offene Session wird regulär bis zum Prozessende geführt und geschlossen; erst danach entstehen keine Sessions mehr. Kein vorzeitiges Schließen mit falschem `end_reason`.~~ → **gegenstandslos** seit der PO-Entscheidung O-TC5a (2026-12-09): Bei offener Session ist die Umklassifizierung gesperrt, der Fall tritt nicht ein. Unverändert gilt: Eine Session wird nie wegen einer Klassifizierung vorzeitig oder mit falschem `end_reason` geschlossen.
  - **Technisch → Spiel:** Ab dem nächsten Poll werden Sessions erfasst und `game_launch` ist möglich. Es gibt keine nachträglichen Sessions für die Zeit davor.
  - **Erhalt bei Umstufung (CD RQ-TC5):** Sessions, Spielzeit und `game.favorite` bleiben bei jeder Umstufung unverändert gespeichert (nie hart löschen); die Umstufung ändert nur `classification_override`. Was davon angezeigt wird, folgt aus der wirksamen Einstufung (Selektor, `creative-foundation.md` §4.7.1). Sessions entstehen nur, solange die wirksame Einstufung `game` ist.
  - Die Regel „offene Session läuft bis zum Prozessende“ oben galt nur bis zur Entscheidung über O-TC5a; mit „ja“ (2026-12-09) kann der Fall nicht mehr eintreten.
- **O-TC5a entschieden (PO-Entscheidung E3, 2026-12-09): ja.** Die Umklassifizierung ist gesperrt, solange das Spiel startet (`launching`) oder eine aktive Session hat (offene Session, Status `running`). Nach dem Session-Ende ist sie wieder möglich.
  - **Prüfung im Core** (maßgeblich, nicht nur in der UI): `game_set_classification` liest den Tracker-Zustand des Games (`launching` oder offene Session, dieselbe Quelle wie `library::status`, ADR-0007) und lehnt dann mit dem neuen Fehlercode **`GAME_BUSY`** ab (`params = null`; ADR-0003; Text im Sprachkatalog). `classification_override` bleibt unverändert, es gibt kein `library_changed`.
  - Status `error` nach `LAUNCH_TIMEOUT` ohne Session ist **nicht** gesperrt (Wortlaut von E3; bestätigt durch PO-Entscheidung O-LS3 = nein, 2026-12-09). Taucht der Prozess danach auf, gelten die normalen Regeln der wirksamen Klassifizierung (technisch → keine Session).
  - **Atomarität (Entscheidung Architect, Review T2 2026-12-09):** Die Prüfung des Tracker-Zustands und das Schreiben von `classification_override` geschehen unter **demselben Lock** wie das Öffnen einer Session durch den Tracker (Lock des Tracker-Zustands; Reihenfolge immer erst Tracker-Lock, dann Store, nie umgekehrt). Unter diesem Lock wird nach dem Schreiben auch der Pfad-Index als veraltet markiert und vor dem nächsten Abgleich unter demselben Lock neu aufgebaut (Wortlaut wie ADR-0007, „Erkennung“). Damit gilt: Öffnet der Tracker zuerst eine Session, antwortet der Command mit `GAME_BUSY`; schreibt der Command zuerst, entsteht für einen jetzt technischen Eintrag keine Session. Begründung: Nur so ist die Sperre eine echte Invariante; die alte Regel als Rückfall stehen zu lassen hieße, zwei Regelwerke für denselben Fall zu implementieren und zu testen. `game_launch` setzt `launching` unter demselben Lock.
  - **UI:** deaktiviert die Einstufungs-Einträge (Beschriftungen nach CD, `creative-foundation.md` §4.7.1; PO-Entscheidung B1, 2026-12-09) bei Status `launching`/`running` (aus `GameDto` bzw. `game_status_changed`). Die Core-Prüfung fängt Wettläufe ab; die UI zeigt dann den Text zu `GAME_BUSY`. Gestaltung und Text: CD.
  - **Test:** Command bei `launching` und bei offener Session → `GAME_BUSY`, Feld unverändert, kein Event; nach dem Session-Ende → Erfolg.
  - **Auswirkung auf T2:** T2 liefert den Tracker-Zustand und `library::status`, auf denen die Sperre beruht, und den Code `GAME_BUSY` im Enum. Der Command `game_set_classification` samt Korrektur-UI ist **nicht** Teil von T2 (PO-Entscheidung O-T2-3, 2026-12-09). Die Aufgabe, die die Umklassifizierung einführt, enthält die Sperre samt Atomarität; ohne Sperre darf der Command nicht ausgeliefert werden.
- **Offen, Produktfrage O-TC5b für den PV** (Vorschlag des CD, §4.7.1). Bis zur Entscheidung gilt die Spalte „nein“. Die Zeile O-TC5a ist nur noch als Herleitung der Entscheidung oben stehen geblieben.

  | Frage | Antwort „ja“ (CD-Vorschlag) | Antwort „nein“ (gilt bis zur Entscheidung) |
  |---|---|---|
  | **O-TC5a:** Umstufung während `launching` oder `running` sperren? | `game_set_classification` prüft im Core den Status aus `library::status` und lehnt mit neuem Fehlercode (Vorschlag `GAME_BUSY`, ADR-0003) ab; die UI deaktiviert die Menüeinträge zusätzlich. Die Folgeregel „offene Session läuft weiter“ wird gegenstandslos. Test: Command bei `running` → Fehler, Feld unverändert. | Keine Statusprüfung. Spiel → technisch bei `running`: offene Session läuft bis zum Prozessende (Folgeregel oben), danach keine neuen. Technisch → Spiel: `launching`/`running` kommen bei technischen Einträgen nicht vor, also kein Sonderfall. |
  | **O-TC5b:** Manuelle Wahl automatisch aufheben, wenn sie der automatischen gleicht? | Nur **beim Setzen** im Command: Ist `target` gleich der automatischen Einstufung, wird `classification_override = NULL` gespeichert (nie ein Override gleich der Automatik). **Nicht beim Scan:** Ein Scan, nach dem die Automatik der manuellen Wahl entspricht, ändert `classification_override` nicht, sonst überschriebe er die manuelle Wahl entgegen O-TC3; die UI zeigt dann „Zurück zur automatischen Einstufung (unverändert)“ (§4.7.1). Test: Setzen von `game` bei automatisch `game` → `NULL`. | Der Command speichert `target` wörtlich; ein Override gleich der Automatik ist zulässig und wirkt erst, wenn sich die Automatik später ändert (z. B. neue ID-Liste). |
  - `platform_last_played_at` wird auch für technische Listings gelesen (Scan-Daten, keine ICHI-Spielzeit). „Weiterspielen“ zeigt technische Einträge ohnehin nicht.
- **Abgrenzung T1:** Die Spalte `classification_override` liegt bereits in **Migration 0001** (ADR-0005), damit `library::reconcile` in T1 von Anfang an nur `classification` schreibt und die Invariante „Scan überschreibt nie die manuelle Klassifizierung“ in T1 getestet wird; eine spätere additive Migration und eine Änderung an `reconcile` entfallen. **Nicht Teil von T1** sind der Command `game_set_classification`, die DTO-Felder `classificationSource` und `autoClassification`, die Korrektur-UI, `LAUNCH_NOT_SUPPORTED` und die Session-Regel (T1 hat weder Start noch Sessions). Der T1-Scope bleibt sonst unverändert.
- *Anforderungen an den CD:* Wirkung auf Zähler, Leerzustände und Suche gestalten, insbesondere: Zähler zählen nur sichtbare Einträge; Leerzustand, wenn nur technische Komponenten installiert sind (z. B. Hinweis auf die Einstellung); Suche findet technische Einträge nur bei aktiver Einstellung; Kennzeichnung eingeblendeter technischer Einträge; Ort und Text der Einstellung. Nach den PV-Entscheidungen zusätzlich: Detailansicht eines technischen Eintrags im Desktop ohne Spielen-Button mit Hinweistext; Ort und Texte der Korrektur inklusive Kennzeichnung einer manuellen Einstufung (geliefert: `creative-foundation.md` §4.7.1; die CD-Beschriftungen gelten, PO-Entscheidung B1, 2026-12-09); Anzeige bereits vorhandener Spielzeit bzw. Sessions bei einem Eintrag, der nachträglich technisch wurde; Text für `LAUNCH_NOT_SUPPORTED` im Sprachkatalog.

**Identität unter E1**
- Die Reconciliation sucht ein Listing über `(platform, external_id)`. Gibt es keins: neues Game + Default-Edition + Listing.
- Kein Titelvergleich, keine Merge-Tabelle im MVP. Merge und Split kommen später als additive Migration; die IDs bleiben gültig.
- Die Provider-Zuordnung zu SteamGridDB hängt am `game` (ADR-0014). Sie ist keine Identitätsauflösung zwischen Plattformen.

**Spielzeit und „zuletzt gespielt“ (Befund B2)**
- `platform_playtime_min` wird **nicht** ins MVP-Schema aufgenommen: Ohne `localconfig.vdf` gibt es dafür keine Quelle (YAGNI). Falls später eine Quelle freigegeben wird, kommt das Feld per additiver Migration.
- `playtimeMinutes = SUM(session.duration)` je Game. Ohne Sessions ist der Wert `null`, nicht 0. *Seit 2026-12-10 nur noch, wenn kein verwertbarer Plattformwert vorliegt (Spielzeit-Grundsatz, Abschnitt „Konto-Daten“).*
- `platform_last_played_at` (aufgenommen 2026-12-08 nach S4):
  - *Durch Spike nachgewiesen (S4):* `LastPlayed` steht in **65 von 65** echten `appmanifest_*.acf` als Unix-Sekunden; `0` bei 27 Manifesten (nie gespielt bzw. Tool), die übrigen Werte plausibel in 2025/2026.
  - *Nicht nachgewiesen:* die Semantik „letzter Start über Steam“ (keine zweite Quelle, `localconfig.vdf` gesperrt). Die Gegenprobe liefert S2 (Wert vor und nach einem Spielstart vergleichen).
  - *Entscheidung Architect:* Die Spalte `platform_listing.platform_last_played_at` (ISO-8601 UTC, nullable) kommt in die **T1-Migration**; der Steam-Adapter liest `LastPlayed`.
  - Abbildung: fehlend, `0` oder nicht plausibel (nicht numerisch, mehr als 24 h in der Zukunft) → `null`; sonst Unix-Sekunden → UTC.
  - Jeder Scan, der das Listing liefert, überschreibt den Wert, auch mit `null`.
  - Fällt die Gegenprobe in S2 negativ aus, wird der Wert nicht mehr für `lastPlayedAt` verwendet; die Spalte bleibt (additiv, kein Rückbau).
- `lastPlayedAt = max(platform_last_played_at, max(session.started_at))`, sonst `null`.
  - Wirkung: Steam-Spiele haben ab dem ersten Scan einen Wert für „zuletzt gespielt“ und „Weiterspielen“, auch ohne ICHI-Sessions. Ein Spielstart über ICHI erzeugt beide Werte; `max` verhindert eine Doppelzählung, denn gezählt wird nur ein Zeitpunkt, keine Spielzeit.
- Epic und lokale Spiele: nur Werte aus den ICHI-Sessions.

**Metadaten:** Im MVP gibt es nur Titel. Eine feldweise Metadaten-Tabelle kommt erst bei Bedarf, als additive Migration.

**Konto-Daten (ADR-0015, ab 2026-12-10, Accepted; Migration erst mit dem Umsetzungsauftrag)**
- `platform` wird um `gog`, `ubisoft`, `battlenet`, `ea` erweitert. Der Anker bleibt `UNIQUE(platform, external_id)`; die ID je Plattform legt der jeweilige Spike fest (ADR-0013).
- Ein Listing kann aus dem lokalen Scan, aus dem Konto-Sync oder aus beiden stammen. Konto-Zugehörigkeit steht in `account_entitlement` (`owned`/`gone`), nicht in `installation`. Ein Listing ohne Installation ist nicht installiert (`notInstalled`).
- **Zustandsregeln:** `reconcile` (lokal) und `reconcile_account` (Konto) schreiben getrennte Felder. Ein Konto-Sync ändert nie `installation.state`; ein Scan ändert nie `account_entitlement`. `gone` nur nach einem vollständigen Sync. Nie hart löschen.
- **Spielzeit:** neue Tabelle `platform_playtime` (ersetzt den Verzicht auf `platform_playtime_min` oben). Anzeige `playtimeMinutes` = Plattformwert, falls vorhanden, sonst `SUM(session.duration)`. **Nie addieren**, weil die Plattform Starts über ICHI bereits mitzählt. Die ICHI-Sessions bleiben unverändert gespeichert.
- **Spielzeit-Grundsatz (PO 2026-12-10, verbindlich):** ICHI übernimmt die Spielzeit der Plattform, sofern diese eine verwertbare liefert, und ist kein paralleler Spielzeit-Tracker. Je Listing gilt: Liegt ein verwertbarer Plattformwert vor (Zeile in `platform_playtime`), wird nur er ausgewiesen; ICHI weist für dieses Listing **keine** eigene Spielzeit aus. Nur wenn die Plattform keine Spielzeit unterstützt (heute Epic, Battle.net, manuelle Spiele) oder für das Listing keinen verwertbaren Wert liefert (kein Konto, keine lokale Datei, kein Eintrag), ist die ICHI-Spielzeit aus den Sessions der angezeigte Wert. Beide Werte bleiben ihrer Quelle zugeordnet und werden nie addiert oder vermischt. Sessions werden weiter aufgezeichnet, weil Status, „zuletzt gespielt“, Recovery und externe Starts (ADR-0007, E5) sie brauchen; sie sind dann nur kein ausgewiesener Spielzeitwert. Entfällt der Plattformwert (z. B. durch die bestätigte Datenlöschung beim Trennen), ist wieder die ICHI-Spielzeit wirksam.
- **Explizite 0 Minuten** gelten als verwertbarer Plattformwert. ICHI weist dann 0 Minuten als Plattform-Spielzeit aus. Die ICHI-Spielzeit dient nur bei fehlenden oder nicht verfügbaren Plattformdaten als Ersatz. ICHI zeichnet Sessions unabhängig vom Plattformwert weiter auf.
- **DTO:** `playtimeMinutes?` (der eine ausgewiesene Wert, auch für Sortierung), `playtimeSource` (`platform`/`ichi`/`null`), `playtimePlatform?`. Ein zweiter Spielzeitwert wird nicht ausgeliefert (ersetzt das zuvor geplante `ichiPlaytimeMinutes`). Die Quelle wird in der UI immer genannt.
- **Zuletzt gespielt:** `lastPlayedAt = max(platform_last_played_at, platform_playtime.last_played_at, max(session.started_at))`.
- **Erfolge** (`achievement`) und **Metadaten** (`listing_metadata`, JSON je Quelle) hängen am Listing, nicht am Game. Das hält E1 offen.
- **Überschneidung manuell/Plattform (O-16-1, O-SM2):** Tabelle `manual_platform_overlap` mit dauerhafter Entscheidung `keep_both` (ADR-0016). Sie verknüpft nur zur Anzeige eines Hinweises und führt nichts zusammen.
- **E1 bleibt:** kein Zusammenführen über Plattformen. Dasselbe Spiel bei Steam und GOG ergibt zwei Games.
- **Anzeige nicht installierter Spiele (PO 2026-12-10):** nicht in „Weiterspielen“ (O-NI2) und im Fullscreen nicht in der Home-Leiste „Alle Spiele“ (O-NI1); beides nur im UI-Selektor.
- **Nicht installierte Spiele (P1, E2 neu):** Listings mit `account_entitlement.state = owned` ohne Installation im Zustand `installed`/`missing` erscheinen in der Bibliothek mit Status `notInstalled`. Das gilt auch für ein Listing, dessen Installation `removed` ist, solange es im Konto `owned` ist. Ohne Konto-Eintrag gilt weiter: `removed` wird nicht angezeigt.
- **Plattform-Spielzeit (P4):** `platform_playtime`, Schlüssel `(listing_id, source)`, mit `source = local_file` (Steam `localconfig.vdf`, GOG Galaxy-DB) bzw. `account`; liegen beide vor, gilt `account`. `localconfig.vdf`-`LastPlayed` fließt in `platform_playtime.last_played_at` und damit in die `max`-Regel.

## Konsequenzen
- E1 wird ohne Umbau erfüllt; Merge ist später nur das Umhängen von `edition_id` bzw. `game_id`.
- Duplikate über Plattformen sind im MVP sichtbar und gewollt (Badge mit der Quelle).
- Beim Erststart ist die Spielzeit leer. „Zuletzt gespielt“ und „Weiterspielen“ sind für Steam-Spiele aus `LastPlayed` belegt (S4), für Epic und lokale Spiele leer.
- Die Tests müssen zeigen:
  - Ein Re-Scan ist idempotent.
  - Der Ablauf `removed` → Neuinstallation ergibt dieselbe `gameId`.
  - Nach dem Entfernen eines lokalen Spiels bleiben seine Sessions gültig.
  - Ein fehlgeschlagener Scan ändert nichts.
  - Spielzeit ohne Sessions ist `null`.
  - `LastPlayed = 0` ergibt `platform_last_played_at = null`.
  - Unerreichbare Bibliothek → `missing`, nicht `removed`; defektes Manifest → keine Änderung; erreichbare Bibliothek ohne Manifest → `removed` (S4-Fixtures `stale_library`, `broken_acf`).
  - `228980` wird als Listing mit `classification = 'technical'` gespeichert und von `library_list` mit `isTechnical = true` geliefert. Der UI-Selektor blendet es bei Standardeinstellung in Liste, Zähler und Suche aus, mit aktiver Einstellung nicht (Selektor-Tests, AK-TC1–TC8).
  - Epic: leerer, lesbarer Manifest-Ordner → `removed`; fehlender oder nicht lesbarer Ordner → keine Änderung.
  - **Invariante „Scan überschreibt nie die manuelle Klassifizierung“ (T1):** Testfall: Listing `228980` nach erstem Scan mit `classification = 'technical'`; im Test direkt `classification_override = 'game'` setzen (der Command gehört nicht zu T1); erneuter Scan mit unverändertem Fixture → `classification_override` ist weiterhin `'game'`, `classification` weiterhin `'technical'`, effektive Klassifizierung `game`, `isTechnical = false`. Gegenrichtung: ein `game`-Listing mit Override `'technical'` bleibt nach Re-Scan technisch. Ein dritter Fall prüft, dass Override `NULL` nach Re-Scan `NULL` bleibt.
  - Nach Einführung von Start und Sessions: `game_launch` für einen technischen Eintrag → `LAUNCH_NOT_SUPPORTED`, kein Aufruf des Launchers; simulierter Prozess unter dem Installationspfad eines technischen Eintrags → keine Session; Umklassifizierung bei `launching` oder offener Session → `GAME_BUSY`, Feld unverändert (O-TC5a); nach dem Session-Ende → Erfolg.
  - Selektor: im Fullscreen ist ein technischer Eintrag auch mit `show_technical_components = true` ausgeblendet.

## Offene Nachweise
- ~~S4: `LastPlayed` in `appmanifest`~~ → nachgewiesen 2026-12-08 (Vorkommen und Format).
- S2: semantische Gegenprobe von `LastPlayed`.
- S4 (Epic-Teil, offen): Format der Epic-`external_id`.
