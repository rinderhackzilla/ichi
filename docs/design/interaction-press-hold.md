# Interaktionsspezifikation: kurzer Druck gegen Halten

**Rolle:** Creative Director · **Stand:** 2026-12-08 · **Status:** Spezifikation, nicht implementiert
**Bezug:** Creative-Konzept §6.2, §6.4, §5.6 · Architect-Nachtrag §1 (Input-Vertrag) · Entscheidungen E2, E3, E4, E6 und E8 vom 2026-12-08
**Ersetzt:** im Creative-Konzept §6.2 die Zeilen `confirm` (Auslösung bei *down*) und `quickLaunch`. Alle anderen Teile von §6.2 bleiben gültig.

---

## 0. Kurzfassung und Empfehlung

> **Regel:** Ein Element, das eine Halte-Aktion *hat*, löst seine primäre Aktion beim **Loslassen** aus, sofern vorher kein `hold` kam. Alle anderen Elemente lösen beim **Drücken** aus. Kommt `hold`, wird **sofort** die Halte-Aktion ausgeführt, und das folgende Loslassen bleibt wirkungslos.

- Das ist der Vorschlag des Architekten, ergänzt um sieben Präzisierungen (§2): Ursprungsbindung, Abbruchregeln, Phase `cancel`, Gerätebindung, Zeitpunkt der Prüfung, Typ- statt Zustandsbindung und Entprellung.
- **Schwelle:** 600 ms (einstellbar: 400 / 600 / 900 / 1200 ms oder aus).
- **Feedback:** Ab 200 ms füllt sich die 一-Fortschrittslinie am Coverfuß bis zur Schwelle und geht nahtlos in die „Startet …“-Linie über.
- **Halte-Aktionen im MVP:** genau **zwei**:
  1. `confirm` halten auf einem **GameCard im Fullscreen** → Schnellstart
  2. `menu` halten **im Desktop-Modus** → Fullscreen öffnen
- **Keine Funktion ist nur per Halten erreichbar.**

### Geprüfte Alternativen

| Alternative | Bewertung |
|---|---|
| **A – Loslassen nur auf Hold-Elementen** (empfohlen) | Eindeutig. Verzögerung nur dort, wo sie nötig ist (≈ Dauer eines Tipps, 80–150 ms). Das sofortige Gedrückt-Feedback beim Drücken überdeckt sie. Kosten: Der Fokusmanager braucht eine kleine Zustandsmaschine (§3). |
| B – `confirm` überall beim Loslassen | Ein einheitliches Modell, aber jede Bestätigung im Produkt fühlt sich träger an, auch in Dialogen, im Menü und am „Spielen“-Button, wo es nie einen Hold gibt. Abgelehnt. |
| C – Kein Halten, Schnellstart über eine eigene Taste (z. B. `view` oder `context` → „Spielen“) | Am barrierefreiesten und ohne Latenz. Widerspricht aber E8 (Haltegesten gelten produktweit). Bleibt als **verpflichtender Ersatzweg** erhalten (§6) und wird zum Verhalten, wenn Gesten ausgeschaltet sind. |
| D – Doppeltipp für den Schnellstart | Braucht ein Warte-Fenster nach jedem Tipp (≈ 250 ms Latenz für *jeden* Druck) und ist motorisch schwerer. Abgelehnt. |
| E – Beim Drücken auslösen und Hold zusätzlich | Widersprüchlich, weil der Druck bereits aktiviert hat (Ausgangsproblem). Abgelehnt. |

---

## 1. Begriffe

| Begriff | Bedeutung |
|---|---|
| **Tipp** | Drücken und Loslassen vor der Halteschwelle |
| **Halten** | Gedrückt bis zur Halteschwelle (`hold`-Ereignis) |
| **Hold-Element** | Elementtyp, der eine Halte-Aktion *definiert*. Im MVP: GameCard (Fullscreen) und die globale `menu`-Geste (Desktop) |
| **Primäraktion** | Was ein Tipp auslöst |
| **Halte-Aktion** | Was Halten auslöst |
| **Ausstehender Druck** | Zustand zwischen dem *down* auf einem Hold-Element und *up*, `hold` oder Abbruch |
| **Schwelle** | `holdMs`, Standard 600 ms |
| **Feedback-Verzögerung** | `holdFeedbackDelayMs`, Standard 200 ms (Grenze, unter der ein Druck noch als Tipp gilt und *kein* Halte-Feedback zeigt) |

---

## 2. Auslöseregeln

### 2.1 Regeln nach Elementtyp

| Elementtyp | `down` | `up` | `hold` | `repeat` |
|---|---|---|---|---|
| **Ohne Halte-Aktion** (Buttons, Tabs, Menüeinträge, Dialoge, Chips, Settings, „Spielen“ im Game Center, alle Desktop-Elemente) | **löst Primäraktion aus** | ignoriert | ignoriert (es gibt kein Feedback) | – (für `confirm` nicht erzeugt) |
| **Mit Halte-Aktion** (GameCard im Fullscreen) | Gedrückt-Zustand anzeigen, ausstehenden Druck beginnen, **keine Aktion** | ist der Druck noch ausstehend → **Primäraktion** | ist der Druck noch ausstehend → **Halte-Aktion**, falls im aktuellen Zustand erlaubt; danach ist der Druck *verbraucht* | – |
| **Globale `menu`-Geste im Desktop** | Gedrückt-Hinweis anzeigen, ausstehenden Druck beginnen | ausstehend → Hinweis-Toast „☰ halten öffnet Fullscreen“ (kein Moduswechsel) | ausstehend → **Fullscreen öffnen** | – |
| **`menu` im Fullscreen** | **öffnet das Quick-Menü** (kein Hold) | ignoriert | ignoriert | – |

### 2.2 Präzisierungen (verbindlich)

1. **Ursprungsbindung:** Ein `up` oder `hold` zählt nur, wenn das zugehörige `down` *auf demselben Element* einen ausstehenden Druck gestartet hat.
   - Beispiel: `confirm` *down* auf „OK“ in einem Dialog schließt den Dialog, und der Fokus springt zurück auf ein Cover. Das anschließende `up` auf dem Cover wird **ignoriert**.
   - Dasselbe gilt für ein `down` aus einem anderen Screen.
2. **Typ- statt Zustandsbindung:** Ob ein Element beim Loslassen auslöst, hängt vom **Elementtyp** ab und nicht vom Spielzustand. Alle GameCards im Fullscreen lösen also beim Loslassen aus, damit sich jede Karte gleich anfühlt. Der Zustand bestimmt nur, ob die Halte-Aktion **erlaubt** ist (§5). Ist sie nicht erlaubt:
   - gibt es kein Halte-Feedback,
   - wirkt `hold` nicht,
   - löst `up` immer die Primäraktion aus, auch nach mehr als 600 ms.
3. **Prüfung beim Auslösen:** Ob eine Aktion erlaubt ist, wird im Moment von `up` bzw. `hold` geprüft und nicht beim `down`.
   - Wird ein Spiel während des Haltens `unavailable` oder `running`, wird die Halte-Aktion nicht ausgeführt, und das Halte-Feedback verschwindet sofort.
   - Ein späteres `up` löst dann die Primäraktion aus, weil der Druck noch ausstehend ist.
4. **Gerätebindung:** Ein ausstehender Druck gehört zu `(source, deviceId)`. `up` oder `hold` eines anderen Geräts zählen nicht.
5. **Einmaligkeit:** Pro Druck gibt es höchstens **eine** Aktion, entweder die Primär- oder die Halte-Aktion. `hold` wird pro Druck höchstens einmal erzeugt; es gibt keine wiederholten Holds.
6. **Abbruch ist stumm:** Ein abgebrochener Druck löst **nichts** aus und zeigt keinen Fehler. Das Feedback läuft in `motion.fast` aus.
7. **Entprellung:** Doppelte Ereignisse innerhalb von `debounceMs` werden in der Input-Engine verworfen (§7.3).

### 2.3 Abbruchbedingungen

| Ereignis während eines ausstehenden Drucks | Ergebnis | Begründung |
|---|---|---|
| Loslassen vor der Schwelle | **kein Abbruch**: Primäraktion (Tipp) | Normalfall |
| **Fokuswechsel** (durch Daten, z. B. Spiel entfernt, Import ordnet neu) | Abbruch, keine Aktion | Das Ziel ist nicht mehr dasselbe |
| **Zweite Aktion** desselben oder eines anderen Geräts (`navigate.*`, `back`, `context`, `filter`, `tab.*`, `page.*`, `menu`, `view`, auch `confirm` eines anderen Geräts) | Abbruch. Die zweite Aktion wird **verbraucht** und wirkt nicht, bis alle beteiligten Tasten losgelassen sind | Eindeutig: Ein Akkord tut nie etwas Unerwartetes. `back` dient so als natürlicher „Doch nicht“-Abbruch |
| `scroll.y` (rechter Stick) über der Deadzone | **kein Abbruch** | Ist nicht als Abbruchgeste gemeint; der Stick-Drift motorisch eingeschränkter Nutzer soll nicht abbrechen |
| Linker Stick unter `stickThreshold` | **kein Abbruch** | Erzeugt kein `navigate`; Drift ist harmlos |
| **Controller getrennt** | Abbruch, keine Aktion | Die Engine meldet `cancel`, **nicht** `up` (§7.1) |
| **ICHI verliert den Fensterfokus** / Spiel kommt in den Vordergrund | Abbruch, keine Aktion | Die Engine meldet `cancel` für alle gehaltenen Tasten, und beim Wiedererlangen des Fokus kommt **kein** `up` (§7.1) |
| Ein Modal/Toast öffnet sich *von selbst* (z. B. Fehlermeldung) | Abbruch, wenn es den Fokus nimmt; ein Toast ohne Fokus bricht nicht ab | wie Fokuswechsel |
| Moduswechsel (Desktop ↔ Fullscreen) | Abbruch | Der Screen wird ausgetauscht |
| Gedrückt länger als `holdMs + 10 s` ohne `up` | Druck verfällt stumm | Schutz gegen hängende Tasten oder verlorene Ereignisse |

### 2.4 Zustandsmaschine pro Druck (Fokusmanager)

```
                    down auf Hold-Element (A: Gerät, E: Element)
       ┌──────┐   ───────────────────────────────────────────▶ ┌────────────────┐
       │ Idle │                                                 │  Ausstehend    │
       └──────┘ ◀── up(A) vor hold → Primäraktion(E) ────────── │  (t0, A, E)    │
          ▲     ◀── Abbruch (§2.3) → nichts ─────────────────── └────────────────┘
          │                                                            │ hold(A)
          │                                         Halte-Aktion erlaubt? 
          │                           ┌──── ja ────────────────────────┴──── nein ──┐
          │                           ▼                                             ▼
          │                ┌────────────────────┐                     (bleibt Ausstehend;
          │                │ Verbraucht         │                      kein Feedback;
          └── up(A) ────── │ Halte-Aktion lief  │                      up → Primäraktion)
              (wirkungslos)└────────────────────┘
```

Für Elemente ohne Halte-Aktion gilt nur `Idle` und `down` → Aktion. Es entsteht kein ausstehender Druck.

### 2.5 Zeitachse (Standardwerte)

```
t = 0 ms     down   → Gedrückt-Zustand (≤ 1 Frame)
t < 200 ms   up     → Tipp: Primäraktion (≤ 1 Frame nach up). Halte-Feedback nie sichtbar.
t = 200 ms          → Halte-Feedback beginnt (Linie + Label)
200–600 ms   up     → Tipp: Primäraktion; Feedback läuft in motion.fast aus
t = 600 ms   hold   → Halte-Aktion; Linie geht in „Startet …“ über; optional Vibration 40 ms
t > 600 ms   up     → wirkungslos
```

---

## 3. Halteschwelle und Feedback

### 3.1 Parameter

| Parameter | Standard | Einstellbar | Wirkt auf |
|---|---|---|---|
| `holdMs` | **600** | 400 · 600 · 900 · 1200 ms | `confirm` und `menu` gleichermaßen |
| `holdFeedbackDelayMs` | **200** | nicht direkt; berechnet als `min(200, holdMs / 3)` | Beginn des sichtbaren Feedbacks |
| `holdGestures` | **an** | an / aus | alle Halte-Aktionen (§6) |
| `holdRumble` | **an**, wenn unterstützt | an / aus | Vibration beim Auslösen |

**Begründung 600 ms:** Ein Tipp dauert typisch 80–150 ms und auch bei bewusst langsamem Drücken unter 300 ms. 600 ms trennt sicher und fühlt sich bei bewusster Absicht noch nicht zäh an. Die Plattformkonventionen liegen bei 500–800 ms (Long-Press auf Touch und Windows).

**Begründung 200 ms Feedback-Verzögerung:** Ein normaler Tipp darf **nie** den Halte-Fortschritt flackern lassen. Erscheint er vor 200 ms, wird jeder Tipp zu einem „hätte fast …“-Moment.

### 3.2 Feedback auf der GameCard (Fullscreen)

Das Feedback nutzt die 一-Fortschrittslinie (Konzept §2.2, Rolle 3).

```
Ruhe (Fokus)              Gedrückt (0–200 ms)       Halten (200–600 ms)          hold (600 ms)
╔══════════╗              ╔═════════╗               ╔═════════╗                  ╔═════════╗
║          ║              ║         ║  ×1,05        ║         ║                  ║         ║
║  COVER   ║  ×1,08       ║  COVER  ║  + pressed    ║  COVER  ║                  ║  COVER  ║
║          ║              ║         ║               ║▬▬▬▬▬····║ ← Linie füllt   ║▬▬▬▬▬▬▬▬▬║ → wird zur
╚══════════╝              ╚═════════╝               ╚═════════╝    sich           ╚═════════╝   „Startet …“-Linie
 Titel                     Titel                     „Halten: Schnellstart“       „Startet …“
```

| Element | Spezifikation |
|---|---|
| **Gedrückt-Zustand** (ab `down`, ≤ 1 Frame) | Cover von ×1,08 auf ×1,05 (`motion.fast`), dazu `state.pressed`-Overlay. Er ist für jeden Druck gleich, also Tipp oder Halten. Er verdeckt die Latenz des Loslassens (§4.4) |
| **Halte-Linie** | 4 px × `fs-scale`, Farbe `color.accent`, an der **Unterkante innerhalb** des Covers (über dem Artwork, unter dem Fokusring). Wächst von links nach rechts über `transform: scaleX()` von 0 auf 1. Läuft **linear** von `holdFeedbackDelayMs` bis `holdMs` und ist an `down.t` ausgerichtet (§7.2) |
| **Label** | Ab 200 ms ersetzt es den Fokustitel unter dem Cover: „Halten: Schnellstart“ (`type.fs.label`, `text.secondary`). Bei `hold`: „Startet …“ |
| **Bei `hold`** | Die Linie bleibt voll und geht **nahtlos** in die indeterminierte ProgressLine des Zustands `launching` über, an derselben Position und in derselben Farbe. Kein Aufblitzen, kein Bounce |
| **Bei Abbruch oder Tipp nach 200 ms** | Die Linie blendet über die Deckkraft aus (`motion.fast`, 120 ms), und das Label kehrt zum Titel zurück |
| **Hinweisleiste** | Auf einem Cover mit erlaubtem Schnellstart steht dauerhaft `Ⓐ Öffnen · Ⓐ halten Schnellstart`. Auf Covern ohne erlaubten Schnellstart nur `Ⓐ Öffnen` (Entdeckbarkeit) |

### 3.3 Feedback für „Menu halten“ (Desktop)

- Es gibt kein Element, an dem der Fortschritt hängen könnte. Deshalb erscheint ab 200 ms ein **Toast-Platzhalter unten mittig**: Label „Fullscreen öffnen“ und darunter die 一-Linie (2 px, Breite 160 px), die sich bis `holdMs` füllt.
- **Bei `hold`:** Moduswechsel (`motion.scene`).
- **Bei Tipp:** Hinweis-Toast „☰ halten öffnet Fullscreen“ (3 s), damit die Geste lernbar ist. Er erscheint höchstens 3-mal pro Sitzung, danach nicht mehr.

### 3.4 Reduzierte Bewegung

Die Halte-Linie ist eine **Fortschrittsinformation** und keine Dekoration, deshalb bleibt sie immer sichtbar. Geändert wird nur die Art der Darstellung:

| Einstellung | Gedrückt-Zustand | Halte-Linie | Übergang zu „Startet …“ |
|---|---|---|---|
| System / an | Skalierung + Overlay | kontinuierliche Füllung (`scaleX`) | nahtlos in die indeterminierte Linie |
| **Reduziert** | nur das Overlay, keine Skalierung | kontinuierliche Füllung bleibt (kleine Fläche, keine Ortsbewegung) | statische Linie mit Opacity-Puls (Konzept §5.6) |
| **Aus** | nur das Overlay | **3 Stufen** ohne Übergang: ⅓ bei 200 ms, ⅔ bei der Hälfte der Restzeit, voll bei `hold` | statische volle Linie und Text „Startet …“ |

### 3.5 Vibration (optional)

- **Ein** kurzer Impuls bei `hold`, als Bestätigung, dass die Halte-Aktion ausgelöst hat. Er kommt nicht während des Haltens und nicht beim Tipp.
- **Muster:** 40 ms, schwacher Motor (`low`) 0,0 und starker Motor (`high`) 0,35. Das ist ein kurzes, helles Ticken und kein Rumpeln.
- **Nur** wenn das Gerät Force Feedback unterstützt und `holdRumble` an ist. Ohne Unterstützung entfällt der Impuls ersatzlos; das visuelle Feedback reicht allein aus.
- **Anforderung an den Architekten:** siehe §7.1 R5. Gibt `gilrs` unter Windows kein zuverlässiges Force Feedback für XInput **[A]**, entfällt die Vibration im MVP; das ändert an dieser Spezifikation sonst nichts.

---

## 4. Geltungsbereich: Menu, Tastatur, Maus

### 4.1 `menu` halten

- Es gilt **dieselbe Regel und Schwelle**. Die Geste ist jedoch **nicht an ein Element gebunden**, sondern global im Desktop-Modus.
- Sie gilt nur für `source = gamepad`, weil das Ziel die Couch-Situation ist. Die Tastatur hat F11.
- Im Fullscreen hat `menu` keine Halte-Aktion und öffnet das Quick-Menü **beim Drücken**. Das ist gewollt, weil das Quick-Menü sofort erscheinen soll.
- Ist `holdGestures = aus`, öffnet ein **Tipp** auf `menu` im Desktop direkt den Fullscreen. Ohne Halte-Aktion ist das eindeutig, und der Weg bleibt per Controller erreichbar.

### 4.2 Tastatur

| Taste | Desktop | Fullscreen |
|---|---|---|
| Enter / Leertaste (`confirm`) | beim Drücken, **kein Halten** (Desktop hat keine Hold-Elemente) | gleiche Regel wie der Controller: Auf GameCards Loslassen bzw. **Enter halten = Schnellstart**. Halten wird mit Frontend-Timern gemessen, und die OS-Tastenwiederholung wird ignoriert (Architect §1) |
| Shift+Enter | – | **Schnellstart ohne Halten**, beim Drücken. Expliziter Ersatzweg |
| Ctrl+Enter, Doppelklick | Start aus der Bibliothek (Konzept §6.6) | – |
| F11 | Fullscreen öffnen | – |
| Menu-Ersatz (F1 / Tab) | – | Quick-Menü beim Drücken |

**Begründung für Enter halten im Fullscreen:** Tastatur und Controller sind auf dieselbe semantische Aktion abgebildet. Eine Ausnahme nur für die Tastatur wäre eine zweite Regel, die man lernen und testen müsste.

### 4.3 Maus und Touch

- Es gibt **kein Halten mit dem Zeiger**. Ein Klick ist ein Tipp und löst beim Loslassen aus, wie im Browser üblich. Der Schnellstart erfolgt im Desktop per Doppelklick oder Ctrl+Enter, im Fullscreen über `context` → „Spielen“.
- Die Begründung: Ein Long-Press mit der Maus ist unter Windows unüblich und kollidiert mit der Textauswahl und künftigem Drag & Drop.

### 4.4 Wahrgenommene Latenz beim Tipp auf Hold-Elementen

- Die Primäraktion auf einer GameCard (Game Center öffnen) kommt um die Dauer des Tipps später, typisch 80–150 ms.
- **Ausgleich:** Das Gedrückt-Feedback kommt beim Drücken nach ≤ 1 Frame (§3.2). Das Öffnen ist eine Navigation und keine zeitkritische Eingabe. Kein anderes Element im Produkt ist betroffen.
- **Messgröße:** Zwischen `up` und dem ersten Frame der Game-Center-Überblendung liegt ≤ 1 Frame (AK-PH5).

---

## 5. Hold-Elemente im MVP

**Empfehlung: so wenige wie möglich, genau zwei.**

| # | Element | Modus | Primäraktion (Tipp) | Halte-Aktion | Halte-Aktion erlaubt, wenn |
|---|---|---|---|---|---|
| H1 | **GameCard** (Shelf und Raster) | Fullscreen | Game Center öffnen | **Schnellstart** (wie „Spielen“ im Game Center, ohne den Screen zu wechseln) | Spielzustand `ready` |
| H2 | **`menu`** (global, nur Gamepad) | Desktop | Hinweis-Toast | **Fullscreen öffnen** | immer (außer während eines offenen Dialogs: dann Abbruch) |

**Ausdrücklich ohne Halte-Aktion im MVP:**

| Element | Begründung |
|---|---|
| „Spielen“ im Game Center | Ein Tipp startet bereits; ein Halten würde nichts hinzufügen |
| GameCard im Desktop | Die Maus kann nicht halten; Doppelklick und Ctrl+Enter decken das ab |
| `back` halten (z. B. „direkt zur Wurzel“) | Die Zurück-Regeln (§6.4, E8) sind bereits eindeutig; ein Halten wäre eine versteckte zweite Regel |
| Dialog-Buttons, besonders destruktive | Ein Halten zur Bestätigung wäre denkbar, aber im MVP gibt es keine destruktiven Spielaktionen |
| `context`, `filter`, `view`, Tabs | kein Bedarf |
| Weiterspielen-Kachel im Desktop | Zeiger, siehe oben |

**Nach dem Schnellstart:** Der Fokus bleibt auf dem Cover, und das Cover zeigt den Zustand `launching` bzw. `running` (Konzept §7.1). Kommt das Spiel in den Vordergrund, pausiert ICHI die Eingaben. Ein Fehler erscheint als Toast mit Aktion „Details“, der ins Game Center führt.

---

## 6. Barrierefreiheit

| Anforderung | Umsetzung |
|---|---|
| **Keine Funktion nur per Halten** | Schnellstart: Game Center → „Spielen“ (2 Tipps), `context` → „Spielen“ (erster Eintrag im Kontextmenü der Karte) oder Shift+Enter. Fullscreen öffnen: Navigationseintrag „Fullscreen“, F11 oder (bei ausgeschalteten Gesten) `menu`-Tipp |
| **Einstellbare Schwelle** | Einstellungen › Controller & Fullscreen › „Haltedauer“: Kurz 400 / **Standard 600** / Lang 900 / Sehr lang 1200 ms. Sie wirkt sofort und ohne Neustart (`input_config_set`) |
| **Abschaltbar** | „Haltegesten“ an/aus. Bei *aus*: GameCards lösen `confirm` **beim Drücken** aus (keine Latenz mehr), es gibt kein Halte-Feedback und keinen Hinweis in der Hinweisleiste, und `menu`-Tipp im Desktop öffnet den Fullscreen. Ergebnis: ein Modell ohne jede Zeitabhängigkeit |
| **Tremor / unbeabsichtigtes langes Drücken** | Lange Schwellen (900/1200 ms) oder Gesten aus. Ein unbeabsichtigter Schnellstart ist nicht destruktiv, kostet aber Zeit; darum gibt es die sichtbare Vorwarnung ab 200 ms, und `back` bricht jederzeit stumm ab |
| **Stick-Drift** | Bewegungen unter `stickThreshold` und der rechte Stick brechen nicht ab (§2.3) |
| **Entprellung** | `debounceMs` (Engine, Standard 0, einstellbar 0 / 150 / 300 / 500 ms als „Tastenverzögerung gegen Doppeleingaben“): ein zweites `down` derselben Taste innerhalb der Spanne nach dem letzten `up` wird verworfen. Gegen technisches Prellen filtert die Engine zusätzlich immer *down/up*-Paare < 15 ms (nicht einstellbar) |
| **Adaptive Controller** (Xbox Adaptive, Einhand-Layouts) | Halten funktioniert mit jeder Taste, die auf `confirm` gemappt ist, auch nach `swapConfirmBack`. Es gibt keine Akkorde und keine Doppeltipps |
| **Wahrnehmbarkeit** | Das Feedback ist dreifach redundant: Linie, Textlabel und (optional) Vibration. Die Farbe ist nie allein Träger |
| **Lernbarkeit** | Hinweisleiste mit „Ⓐ halten Schnellstart“; für `menu` der Hinweis-Toast nach einem Tipp |
| **Screenreader** (nur Desktop im MVP) | GameCard im Desktop hat keine Haltefunktion. Für H2 gilt: Der Navigationseintrag „Fullscreen“ ist der zugängliche Weg |

---

## 7. Anforderungen an die Input-Engine (Architect)

### 7.1 Ereignisse

| # | Anforderung | Grund |
|---|---|---|
| R1 | `input_action.phase` wird um **`cancel`** erweitert: `"down" \| "up" \| "repeat" \| "hold" \| "cancel"` | Ein `up` würde auf Hold-Elementen einen Tipp auslösen. Bei Abbruch darf nichts auslösen |
| R2 | Bei **Gerätetrennung** wird `cancel` für jede gehaltene Taste dieses Geräts gesendet (statt `up`) | §2.3 |
| R3 | Bei **Fokusverlust** von ICHI oder wenn ein Spiel in den Vordergrund kommt: `cancel` für alle gehaltenen Tasten, **sofort**. Beim Wiedererlangen des Fokus wird **kein** synthetisches `up` gesendet. Eine Taste, die beim Fokusgewinn noch gehalten ist, wird erst nach ihrem physischen `up` wieder ausgewertet (kein `down` mitten im Druck) | Ändert den Architect-Nachtrag §1 („beim Wiedererlangen ein `up`“) |
| R4 | Jedes `input_action` trägt einen **Zeitstempel** `t` (monoton, ms; im Frontend vergleichbar, z. B. relativ zum Start der App) | Das Halte-Feedback muss an `down.t` ausgerichtet sein, sonst läuft die Linie der Engine voraus oder hinterher |
| R5 | **Optional:** Command `input_rumble { deviceId, low: 0..1, high: 0..1, durationMs }` plus `input_device.supportsRumble: boolean`. Fire-and-forget, Fehler werden still ignoriert | §3.5 |
| R6 | `hold` wird **genau einmal** pro Druck gesendet, nach `holdMs` ab `down`, und nur für Aktionen in der Hold-Liste (MVP: `confirm`, `menu`). Danach folgt beim Loslassen ein normales `up` | Die UI wertet dieses `up` als verbraucht |
| R7 | Für Aktionen mit `hold` gibt es kein `repeat` (ist im Architect-Nachtrag bereits so) | – |

### 7.2 Konfiguration

Ergänzungen zum Architect-Nachtrag §1; alle Werte werden zur Laufzeit wirksam.

```
holdMs            600   // 400 | 600 | 900 | 1200
holdActions       ["confirm", "menu"]
holdGestures      true  // false → Engine sendet kein hold (UI behandelt alles als Tipp-Elemente)
holdRumble        true
debounceMs        0     // 0 | 150 | 300 | 500
bounceFilterMs    15    // fest
```

- Die Einstellungen **Halten** und **Feedback-Verzögerung** werden der UI über `input_config_get` bekannt gemacht. Die Frontend-Timer für die Tastatur verwenden **dieselben** Werte.
- **Gleichstand-Regel:** Maßgeblich ist das Engine-`hold`-Ereignis. Hat die Linie im Frontend ihr Ende schon erreicht, bevor `hold` eintrifft, bleibt sie voll stehen, bis `hold` kommt oder abgebrochen wird. Die UI löst **nie** aus eigenem Timer eine Halte-Aktion für Gamepad-Eingaben aus.

### 7.3 Zuständigkeiten

| Ebene | Verantwortet |
|---|---|
| Input-Engine (Rust) | Phasen inklusive `hold` und `cancel`, Zeitstempel, Entprellung, Gerätebindung, Gating bei Fokusverlust, Rumble |
| Frontend-Keymapping | dieselben Phasen für die Tastatur, mit eigenen Timern aus denselben Konfigurationswerten; `cancel` bei `blur` des Fensters |
| Fokusmanager (Frontend) | Hold-Fähigkeit pro Elementtyp, Zustandsmaschine §2.4, Ursprungsbindung, Abbruch bei Fokuswechsel und zweiter Aktion, Prüfung „erlaubt“ beim Auslösen |
| Komponente (GameCard, Shell) | Gedrückt- und Halte-Feedback, Label, Übergang zu „Startet …“ |

---

## 8. Akzeptanzkriterien

Die Prüfung erfolgt automatisiert, mit simulierten `input_action`-Folgen samt Zeitstempeln. Visuelle Punkte werden manuell auf Referenz-Hardware geprüft.

| # | Kriterium |
|---|---|
| **AK-PH1** | GameCard im Fullscreen, Zustand `ready`: `down` bei t=0 und `up` bei t=150 öffnet das Game Center genau einmal. Es gibt **keinen** Start und **kein** sichtbares Halte-Feedback |
| **AK-PH2** | Wie PH1, aber `up` bei t=450: Das Game Center öffnet, es gibt keinen Start, und das Halte-Feedback war sichtbar und läuft danach aus |
| **AK-PH3** | `down` bei t=0 und `hold` bei t=600: Der Start wird **genau einmal** angefordert, und das Cover zeigt `launching`. Ein `up` bei t=900 bewirkt nichts (kein Game Center) |
| **AK-PH4** | GameCard im Zustand `unavailable` oder `running`: Bei `down` und `hold` erscheint kein Feedback und es gibt keinen Start. Ein `up` bei t=900 öffnet das Game Center |
| **AK-PH5** | Der Gedrückt-Zustand ist ≤ 1 Frame nach `down` sichtbar. Die Primäraktion beginnt ≤ 1 Frame nach `up`. Die Halte-Aktion beginnt ≤ 1 Frame nach `hold` (Messung per Performance-Trace) |
| **AK-PH6** | Abbruch durch `navigate.right`, `back` oder `context` zwischen `down` und `hold`: keine Aktion, die zweite Taste wirkt nicht, und der Fokus bleibt auf dem Cover |
| **AK-PH7** | `cancel` (Controller getrennt oder Fenster verliert den Fokus) zwischen `down` und `hold`: keine Aktion. Nach dem Fokusgewinn löst kein synthetisches Ereignis etwas aus |
| **AK-PH8** | Ursprungsbindung: `confirm` *down* auf einem Dialog-Button schließt den Dialog, und der Fokus landet auf einem Cover. Das folgende `up` öffnet **kein** Game Center |
| **AK-PH9** | Zwei Controller: `down` von Controller A auf einem Cover, dann `confirm` *down* + *up* von Controller B: Nichts löst aus (B gilt als zweite Aktion und bricht ab). Ein späteres `up` von A bewirkt ebenfalls nichts |
| **AK-PH10** | Spielzustand wechselt während des Haltens von `ready` auf `unavailable`: Bei `hold` gibt es keinen Start, und das Feedback verschwindet sofort |
| **AK-PH11** | Desktop, Gamepad: `menu` 600 ms halten öffnet den Fullscreen. Ein `menu`-Tipp zeigt den Hinweis-Toast (höchstens 3-mal pro Sitzung) und wechselt nicht den Modus |
| **AK-PH12** | Fullscreen: `menu` öffnet das Quick-Menü beim Drücken (`down`), ohne auf `up` zu warten |
| **AK-PH13** | Elemente ohne Halte-Aktion (Stichprobe: „Spielen“, Tabs, Dialog-Buttons, Settings-Switch) lösen beim `down` aus und reagieren nicht auf `hold` |
| **AK-PH14** | `holdMs` = 1200 wirkt ohne Neustart. Ein Druck von 900 ms ist dann ein Tipp, und das Feedback beginnt bei 200 ms |
| **AK-PH15** | Bei `holdGestures` = aus: GameCards lösen beim `down` aus, die Hinweisleiste zeigt keinen Halte-Hinweis, und `menu`-Tipp im Desktop öffnet den Fullscreen |
| **AK-PH16** | Ersatzwege: Der Schnellstart ist ohne Halten erreichbar (`context` → „Spielen“ als erster Eintrag; Shift+Enter). Der Fullscreen ist ohne Halten erreichbar (Navigationseintrag, F11) |
| **AK-PH17** | Tastatur im Fullscreen: Enter halten (600 ms) auf einem Cover startet. Die OS-Tastenwiederholung erzeugt dabei keine zusätzlichen Aktionen |
| **AK-PH18** | Bei reduzierter Bewegung „Aus“: Die Halte-Linie springt in 3 Stufen ohne Übergang, und es gibt keine Skalierung |
| **AK-PH19** | Rumble (falls unterstützt): genau ein Impuls bei `hold`, keiner beim Tipp. Ohne Unterstützung tritt kein Fehler auf |
| **AK-PH20** | `debounceMs` = 300: Zwei `confirm`-Drücke im Abstand von 200 ms auf einem Button lösen genau einmal aus |

---

## 9. Änderungen am Creative-Konzept aus den Entscheidungen E2–E8

> **Historisch (Stand 2026-12-08, vor der Präzisierung von E6).** Dieser Abschnitt ist ersetzt durch [creative-foundation.md](creative-foundation.md) §14 und die Teilspezifikationen. Maßgeblich sind diese, nicht die Liste unten. Insbesondere gilt:
> - **E6** ist präzisiert: SteamGridDB ist ein optionaler Provider (artwork-change.md), und „Artwork ändern“ ist nicht auf lokale Dateien beschränkt.
> - **Shelf-Reihenfolge und Fokus-Einstieg:** Weiterspielen → Favoriten → Alle Spiele (empty-states.md §6).
>
> Die §§0–8 dieses Dokuments bleiben verbindlich.

Die folgenden Änderungen betreffen `creative-report.md`, Stand Kickoff. Sie werden dort nicht direkt editiert, sondern gelten ab jetzt.

**E2 – nur installierte Spiele im MVP:**
1. §7.1: Der Zustand `notInstalled` bleibt im Datenmodell, hat aber **keine UI im MVP**: kein „Installieren“-Button, keine gedimmte Karte (§4.2 „Nicht installiert“ entfällt).
2. §4.2 und §3.2: Der Filter „Status (installiert/nicht installiert)“ entfällt. Es bleiben die Filter Quelle und Favoriten.
3. §4.4 Darstellung: Die Einstellung „Nicht installierte Spiele anzeigen“ entfällt.
4. §3.3 Fullscreen-Home: Die Shelf „Installiert“ wird zu **„Alle Spiele“** (Sortierung: zuletzt hinzugefügt). Fokus-Einstieg (§6.5): Weiterspielen[0] → Alle Spiele[0] → Leerzustand.
5. O-2 ist erledigt.

**E3 – Quellen: Steam, Epic, lokal:**
1. §3.1: „Quelle“ meint nur noch Steam, Epic Games und Lokal (manuell hinzugefügte Spiele bzw. Ordner).
2. §4.1 Wireframe und Filterchips: `[Alle] [Steam] [Epic] [Lokal] [★]`.
3. §7.2 Leerzustand: „ICHI sammelt deine Spiele aus Steam, Epic Games und lokalen Ordnern.“
4. §2.3 und A-1: Plattform-Badges nur für Steam und Epic (Logo-Rechte weiter offen, Fallback ist Text). „Lokal“ erhält ein Lucide-Icon (`hard-drive`) und den Text „Lokal“.
5. §7.1 Beispiele: „Epic Games Launcher nicht gefunden“ bleibt; für `missing` sind vor allem lokale Spiele betroffen. „Ort suchen …“ bleibt die Aktion.
6. §9 AK-D2: „Steam ODER Epic“ UND „Favorit“ statt „Steam ODER GOG“ UND „Installiert“.
7. §10.2 Test-Bibliothek: Mischung Steam/Epic/Lokal, davon ≥ 30 % Epic oder Lokal (wegen E6 ohne Artwork).
8. §7.3: Doppelte Titel sind weiter möglich (Steam + Epic); O-6 bleibt offen.

**E4 – kein Tray, kein Autostart:**
1. §4.4 Allgemein: „Mit Windows starten“ entfällt. „Startmodus (Desktop/Fullscreen)“ bleibt.
2. Das Schließen des Fensters beendet ICHI; es gibt keinen Hinweis „läuft im Hintergrund weiter“.
3. Zusätzlich empfohlen (Folge aus dem Architect-Nachtrag §5): Die Option „beim Spielstart minimieren“ (A-4) entfällt. ICHI bleibt sichtbar hinter dem Spiel, damit es nach dem Spielende zuverlässig in den Vordergrund kommt.

**E6 – keine externen Artwork-Anbieter:**
1. §5.8: Artwork kommt nur aus dem lokalen Steam-Cache. **Epic und Lokal bekommen immer das Fallback-Cover** und den Hero-Fallback. Das Fallback-Cover wird damit zum **Regelfall** für einen Teil der Bibliothek, und seine Gestaltung bekommt in der Design QA dieselbe Priorität wie echtes Artwork (Test: Bibliothek zu 100 % aus Epic-Spielen muss ruhig und unterscheidbar wirken).
2. §4.3 / §12 „Artwork ändern“ (Soll): nur noch aus einer **lokalen Datei**. Ob das im MVP bleibt, ist eine Produktfrage.
3. §7.2 Offline: Weil es keine Online-Funktionen gibt, entfallen der Offline-Hinweis zum Artwork und das Offline-Symbol in der Topbar. AK-S2 wird zu „Ohne Internet funktioniert ICHI vollständig“.
4. O-3 ist erledigt.

**E8 – Zurück-Regeln und Haltegesten produktweit:**
1. O-7 und O-8 sind erledigt.
2. §6.2 wird durch dieses Dokument ersetzt: Die Zeile `confirm` lautet jetzt „beim Drücken, auf Hold-Elementen beim Loslassen“; `quickLaunch` ist keine eigene Aktion mehr, sondern `confirm` + `hold` auf GameCards im Fullscreen.
3. §6.2 Absatz „confirm bei *down*, back bei *up*“: `confirm` wie oben. `back` beim Loslassen bleibt.
4. §9 AK-F3 bleibt gültig („≤ 2 `confirm`“). Zusätzlich gilt: Der Schnellstart braucht 1 Halten.
