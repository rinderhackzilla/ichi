# Titelleiste: native Variante (MVP) und eigene Variante (nach dem MVP)

**Rolle:** Creative Director · **Stand:** 2026-12-08 · **Status: Entschieden durch den Projektverantwortlichen am 2026-12-08: Variante B (native Windows-Titelleiste) für den MVP.** Variante A (eigene Titelleiste) ist nur noch eine Option nach dem MVP. Spezifikation, nicht implementiert.
**Bezug:** ADR-0009 (Bedingung S3: eigene Titelleiste nur mit akzeptablem Snap-Layouts- und Aero-Snap-Verhalten, sonst native; „die Wahl trifft der CD“; Stand S3: Flyout voraussichtlich nicht vorhanden, Optionen a/b/c) · [creative-foundation.md](creative-foundation.md) §4.1

**Gilt nur für den Desktop-Modus.** Im Fullscreen gibt es in beiden Varianten keine Titelleiste (`set_fullscreen(true)`).

---

## 1. Entscheidungsregel

**Entschieden (Projektverantwortlicher, 2026-12-08):**
- **Variante B (native Windows-Titelleiste) gilt für den MVP.** Snap Layouts und native Fensterfunktionen haben Vorrang. Das bestätigt die Empfehlung des CD nach S3 (§4.1).
- **Variante A ist nicht im MVP.** Sie bleibt als Option nach dem MVP dokumentiert (§2, §4). Sie kommt nur in Frage, wenn alle Prüfkriterien aus §4 inklusive Snap-Layouts-Flyout erfüllt sind, z. B. über Option (c).

Weitere Regeln:
- Beide Varianten sind gleichwertig gestaltet. B ist kein Notbehelf, sondern dieselbe Shell mit 8 px weniger Höhe.
- **Kein Mischbetrieb:** keine native Leiste mit zusätzlicher eigener Zeile darunter.

---

## 2. Variante A: eigene Titelleiste (frameless), Option nach dem MVP

Dieser Abschnitt gilt **nicht** für den MVP. Er bleibt als Spezifikation für eine spätere Prüfung erhalten.

```
┌───────────────────────────────────────────────────────────────────────────────┐
│ ▬ ICHI                          (Drag-Region)                  ─    ☐    ✕    │ 40 px, bg.surface
├────────────┬──────────────────────────────────────────────────────────────────┤
│ Bibliothek │  Bibliothek                         [🔍 Suchen …   Ctrl K]        │
│ Favoriten  │  …                                                               │
│ Quellen    │                                                                  │
```

| Element | Spezifikation |
|---|---|
| Höhe | **40 px** |
| Fläche | `bg.surface` (#16181B), gleich wie die Navigationsleiste. Titelleiste und Navigationsleiste bilden **eine** L-förmige Rahmenfläche, und der Inhalt (`bg.canvas`) liegt darin |
| Trennung | keine Linie zur Navigationsleiste; 1 px `line.subtle` nur zur Inhaltsfläche hin (unten, ab Ende der Navigationsleiste) |
| Links | Signet 一 (16 × 2 px, `accent`) + Wortmarke „ICHI“ (`type.label`, 600, `text.primary`), Einzug 20 px, vertikal zentriert. **Das Signet steht nur hier**; die Navigationsleiste zeigt in Variante A kein eigenes Logo |
| Mitte | Drag-Region (`data-tauri-drag-region`), ohne Inhalt. Kein Seitentitel und keine Suche in der Titelleiste |
| Rechts | drei Caption-Buttons, je **46 × 40 px**, bündig an der Fensterkante |
| Glyphen | **Segoe Fluent Icons** (Windows-11-Systemschrift, wird nicht gebündelt): Minimieren U+E921, Maximieren U+E922, Wiederherstellen U+E923, Schließen U+E8BB; 10 px |
| Glyphfarbe | aktiv `text.primary` (14,81:1 auf `bg.surface`), inaktives Fenster `text.tertiary` (4,70:1) |
| Hover Min/Max | `state.hover` (Weiß 6 %), `motion.fast` |
| Pressed Min/Max | Weiß 4 % |
| Hover Schließen | Fläche **#C42B1C** (Windows-Standard), Glyphe Weiß (5,66:1) |
| Pressed Schließen | #C42B1C mit 90 % Deckkraft |
| Maximiert | gleiche Höhe. Die Buttons liegen ohne Rand an der Bildschirmkante, damit sie mit der Maus in die Ecke treffbar sind (Fitts) |
| Doppelklick Drag-Region | maximieren bzw. wiederherstellen (System) |
| Rechtsklick Drag-Region | System-Fenstermenü (Wiederherstellen, Verschieben, Größe ändern …) [A: S3] |
| Snap Layouts | Hover über Maximieren öffnet das Windows-11-Snap-Flyout (Bedingung S3) |
| Tastatur | Caption-Buttons sind **nicht** in der Tab-Reihenfolge (wie nativ). Alt+Leertaste öffnet das Systemmenü, Alt+F4 schließt |
| Hoher Kontrast | `@media (forced-colors: active)`: Fläche `Canvas`, Glyphen `CanvasText`, Hover `Highlight`/`HighlightText`; die Wortmarke bleibt Text |
| Fensterrand | 1 px Rand und Schatten vom System (DWM), zu prüfen in S3; kein eigener Rahmen |

**Wirkung auf die Shell:**
- Die Navigationsleiste beginnt **unter** der Titelleiste und ohne Logo-Zeile. Ihr erstes Element ist „Bibliothek“.
- Inhaltsbereich: Fensterhöhe − 40 px.

---

## 3. Variante B: native Titelleiste (MVP)

```
┌───────────────────────────────────────────────────────────────────────────────┐
│ [ico] ICHI                                                     ─    ☐    ✕    │ 32 px, Windows, Theme dunkel
├────────────┬──────────────────────────────────────────────────────────────────┤
│ ▬ ICHI     │  Bibliothek                         [🔍 Suchen …   Ctrl K]        │
│            │                                                                  │
│ Bibliothek │  …                                                               │
```

| Element | Spezifikation |
|---|---|
| Höhe | Systemstandard (32 px bei 100 %) |
| Theme | **Fest dunkel:** Fenster-Theme `Dark` (Tauri `Window::set_theme(Some(Theme::Dark))` bzw. Fensterkonfiguration), immer, unabhängig vom Windows-App-Modus. Begründung: ICHI hat im MVP nur ein dunkles Theme (§5.1 Grundkonzept); eine helle Systemleiste über einer dunklen App wäre ein Bruch. Ein Systemtheme kommt erst mit einem Light Theme (O-9) in Frage |
| Leisten-, Text- und Rahmenfarbe | **Systemstandard des dunklen Themes.** Eine eigene Captionfarbe ist nicht vorgesehen (ADR-0009). Die Leiste ist damit ein Windows-Dunkelgrau und nicht exakt `bg.surface`; die sichtbare Kante zur Navigationsleiste wird akzeptiert |
| Fenstertitel | „ICHI“, unverändert. Es gibt keine Route im Titel |
| Icon | App-Icon (Signet auf `bg.canvas`, Konzept §2.2) |
| Mica / Akryl | **nicht** verwendet: Die Leiste bleibt opak, passend zur opaken Shell und zur Performance-Regel |
| Caption-Buttons, Snap, Systemmenü, Tastatur, Hoher Kontrast | vollständig vom System |

**Wirkung auf die Shell:**
- Die Navigationsleiste erhält oben eine **Logo-Zeile** (56 px): Signet + Wortmarke wie in Variante A. Die native Leiste zeigt nur ein kleines Icon und den Text; die Marke soll im Inhalt sichtbar bleiben.
- Inhaltsbereich: Fensterhöhe − 32 px.
- Die Wireframes im Grundkonzept (creative-foundation.md §4.1) zeigen Variante B mit Logo-Zeile.

**Ältere Systeme [A]:** Auf Windows 10 zeigt das dunkle Fenster-Theme ebenfalls eine dunkle Systemleiste. Ob Windows 10 überhaupt Zielplattform ist, bleibt ein offener Punkt.

---

## 4. Prüfkriterien für Variante A (nach dem MVP)

1. Hover über Maximieren öffnet das Snap-Layouts-Flyout. Klick auf eine Zone ordnet das Fenster an.
2. Aero Snap per Ziehen an den Bildschirmrand oder die Ecke sowie Win+Pfeiltasten funktionieren.
3. Ziehen, Doppelklick zum Maximieren und Rechtsklick-Systemmenü auf der Drag-Region funktionieren.
4. Maximiert und bei 125–200 % DPI sind die Caption-Buttons pixelgenau und ohne Lücke zur Bildschirmkante.
5. Fensterrand und Schatten wie bei einem nativen Fenster; die Größenänderung an allen Kanten funktioniert.
6. Bei hohem Kontrast sind Titelleiste und Buttons bedienbar und sichtbar.
7. Screenreader (Narrator) erkennt die Caption-Buttons als „Minimieren“, „Maximieren“, „Schließen“.

Fällt einer dieser Punkte durch und lässt er sich in S3 nicht beheben, gilt **Variante B**.

### 4.1 Bewertung der Optionen aus ADR-0009 (Stand S3)

| Option | Bewertung | Ergebnis |
|---|---|---|
| **(a) frameless ohne Snap-Flyout** | Kriterium 1 fehlt. Das Flyout ist ein Windows-11-Standard, den Mausnutzer an jedem Fenster erwarten; ohne es fühlt sich ICHI an dieser Stelle defekt an und nicht eigen. Aero Snap per Ziehen und Win+Pfeil (Kriterium 2) mildern das, ersetzen das Flyout aber nicht. **[A]** Ob Win+Z bei einer eigenen Maximieren-Schaltfläche ohne `HTMAXBUTTON` das Layout-Menü zeigt, ist ungeprüft. Der Gewinn von A (Marke in der Leiste, 8 px durchgehende Fläche) ist rein gestalterisch und wiegt einen Verlust an Systemverhalten nicht auf (Grundsatz: keine Dekoration auf Kosten der Bedienbarkeit) | **nicht akzeptabel**, auch wenn M2–M6 bestanden werden |
| **(b) nativ** | erfüllt alle Kriterien durch das System; sichtbarer Unterschied gering (§5) | **gilt für den MVP** |
| **(c) `tauri-plugin-decorum`** | Ungeprüft. Kommt nur in Frage, wenn der Architect es freigibt (Lizenz, Reife, Abhängigkeiten) **und** ein Laufzeittest alle Kriterien aus §4 inklusive Flyout erfüllt | **nach dem MVP** prüfbar; dann ist der Wechsel auf A eine reine Frontend-Änderung (Logo-Zeile → Titelleiste) |

**Folgen für das Grundkonzept:**
- Die Wireframes in creative-foundation.md §4.1 zeigen Variante B mit Logo-Zeile oben in der Navigationsleiste (§3).
- Die Tokens bleiben unverändert.

---

## 5. Gegenüberstellung

| Kriterium | A: eigene Titelleiste | B: native Titelleiste |
|---|---|---|
| Erscheinungsbild | durchgehende Rahmenfläche mit Marke in der Leiste; am stärksten „ICHI“ | dunkle Systemleiste in Windows-Grau mit sichtbarer Kante zur Navigationsleiste; Marke steht in der Navigationsleiste |
| Höhe | 40 px | 32 px (8 px mehr Inhalt) |
| Snap Layouts, Aero Snap, Systemmenü | eigenes Nachbauen und Prüfen nötig (S3) | vollständig, ohne Aufwand |
| Barrierefreiheit (Narrator, hoher Kontrast) | eigene Umsetzung und Prüfung nötig | vom System |
| Risiko | mittel (Edge Cases bei DPI und Maximieren) | gering |
| Aufwand Frontend | M | S |
| Erweiterbarkeit (z. B. Inhalte in der Leiste) | möglich, aber im MVP bewusst nicht genutzt | nicht möglich |

**Empfehlung:**
- A, wenn S3 alle Punkte aus §4 erfüllt. Der Gewinn liegt in der geschlosseneren Form und darin, dass die Marke in der Leiste steht.
- Fällt S3 auch nur teilweise negativ aus, B ohne Bedauern: Der sichtbare Unterschied ist gering, und Systemverhalten ist wichtiger als 8 px Markenfläche.

**Entschieden (Projektverantwortlicher, 2026-12-08):** B für den MVP; A nur als Option nach dem MVP (§1, §4.1).

---

## 6. Akzeptanzkriterien

| # | Kriterium |
|---|---|
| **AK-TB1** | (B) Die Titelleiste zeigt immer das dunkle Windows-Theme, auch bei hellem Windows-App-Modus. (A, nach dem MVP) Fläche `#16181B` |
| **AK-TB2** | (A und B) Das Signet erscheint genau einmal in der Desktop-Shell: in A in der Titelleiste, in B in der Logo-Zeile der Navigationsleiste |
| **AK-TB3** | (A, nach dem MVP) Alle Prüfkriterien aus §4 sind erfüllt |
| **AK-TB4** | (A, nach dem MVP) Der Schließen-Button wird bei Hover #C42B1C mit weißer Glyphe; Min/Max zeigen `state.hover`; in einem inaktiven Fenster werden die Glyphen `text.tertiary` |
| **AK-TB5** | (A und B) Im Fullscreen ist keine Titelleiste sichtbar. Beim Zurückwechseln erscheint die Titelleiste der gewählten Variante unverändert |
| **AK-TB6** | (B) Der Fenstertitel lautet „ICHI“, das Icon ist das App-Icon, und die Leiste nutzt die Systemfarben des dunklen Themes (keine eigene Caption-, Text- oder Rahmenfarbe) |
