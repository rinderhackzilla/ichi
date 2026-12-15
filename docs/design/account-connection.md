# Kontoanbindung je Plattform (Desktop)

**Rolle:** Creative Director · **Stand:** 2026-12-10 · **Status:** Entwurf, nicht implementiert. Gebraucht ab Schritt 6/7 (Steam-Konto); Quellen, manuelle Spiele und SteamGridDB kommen vorher (PO O-SM4).
**Bezug:** ADR-0015 (Connector, Status, Login, Widerruf, Sync) · ADR-0016 (Quellen, A4: lokal und Konto unabhängig) · ADR-0011 (Geheimnisse, `open_external_link`) · E5, E7 neu · [sources-and-manual-games.md](sources-and-manual-games.md) · [empty-states.md](empty-states.md) §4 (Spielzeit)

**Umfang:** verbinden, Status und Sync, Fehler, Konto trennen. Nur Desktop, Einstellungen › Quellen. Der Fullscreen zeigt nur die Daten.
**Nicht hier:** Darstellung von Erfolgen und Metadaten (eigener Auftrag).

---

## 1. Grundsätze

1. **Optional und unabhängig:** Eine Plattform kann nur lokal, nur mit Konto oder mit beidem hinzugefügt sein (A4). Ohne Konto gibt es keinen Hinweis, kein „Jetzt verbinden“-Banner, keinen Badge.
2. **Eigene Zugangsdaten, nur Richtung Core:** Keys und Anmeldungen gehen in den Core und werden nie wieder angezeigt, auch nicht teilweise. Die UI zeigt nur „Key gespeichert“.
3. **Nichts geht verloren:** Abgelaufene Anmeldung, Fehler und Trennen löschen keine Daten. Synchronisierte Daten entfernt nur eine eigene, bestätigte Aktion; Sessions nie.
4. **Ruhiger Sync:** beim Start höchstens einmal je 24 h, sonst nur manuell. Kein Toast beim automatischen Sync, außer bei Fehlern, die eine Nutzeraktion brauchen.

## 2. Kontozeile in Einstellungen › Quellen

Jede hinzugefügte Plattform hat unter „Installierte Spiele erkennen“ eine Kontozeile. Für „Nur mit Konto“ hinzugefügte Plattformen steht sie oben.

| Status | Zeile | Aktionen |
|---|---|---|
| `disconnected` | „Konto: nicht verbunden“, `caption`: „Ergänzt nicht installierte Spiele, Spielzeit und Erfolge.“ | [Verbinden …] |
| `connected` | „Konto: verbunden als {Kontoname}“ (`account_label`, nur lokal angezeigt; ohne Namen „Konto: verbunden“) · „zuletzt synchronisiert vor 3 h“ | Schalter „Konto verwenden“ (`account_enabled`) · [Jetzt synchronisieren] · `⋯` › Konto trennen … |
| `connecting` | „Warte auf die Anmeldung …“ (nur im Speicher, ADR-0015) | [Abbrechen] (`account_connect_cancel`) |
| `syncing` | „Konto: wird synchronisiert …“ mit ProgressLine | [Jetzt synchronisieren] deaktiviert |
| `auth_expired` | `warning`: „Die Anmeldung bei {Plattform} ist abgelaufen. Die zuletzt synchronisierten Daten bleiben sichtbar.“ | [Erneut anmelden …] |
| `error{code}` | `warning`: Text aus §5 · „zuletzt synchronisiert vor 2 Tagen“ | je Code (§5) |

- **Schalter „Konto verwenden“ aus:** kein Sync; Spiele, die nur das Konto trägt, werden ausgeblendet. Toast „Kontodaten von {Plattform} werden ausgeblendet. Es wurde nichts gelöscht.“ [Rückgängig].
- **Badge `⚠` an „Quellen“** nur bei `auth_expired` und `error` einer verbundenen Plattform. Kein Bibliotheksbanner: Die Bibliothek bleibt mit dem letzten Stand vollständig nutzbar.
- „Jetzt synchronisieren“ gibt es zusätzlich als „Alle Konten synchronisieren“ im Kopf von Einstellungen › Quellen, nur bei ≥ 2 verbundenen Konten.
- Nach einem manuellen Sync: Toast „{Plattform} synchronisiert · {n} Spiele“. Automatischer Sync: kein Toast.

## 3. Verbinden

### 3.1 Steam (Stufe 1): eigener Web-API-Key + Konto

```
Steam-Konto verbinden
ICHI liest damit deine Spiele, Spielzeiten und Erfolge. Es wird nichts
an Steam geschrieben. Die Daten bleiben auf diesem PC.

1  Web-API-Key      [••••••••••••••••••••]   Key bei Steam erstellen ↗
2  Konto            [Bei Steam anmelden …]   öffnet deinen Browser
                    oder SteamID64 [                    ]

                                   [Abbrechen]  [Verbinden]
```

- **Key:** Passwortfeld ohne „Anzeigen“-Auge. Nach dem Speichern steht dort „Key gespeichert“ mit [Ersetzen …]; der Key erscheint nie wieder.
- **Konto:** „Bei Steam anmelden …“ nutzt die offizielle OpenID im Systembrowser (ADR-0015). In ICHI steht währenddessen `connecting`: „Warte auf die Anmeldung im Browser …“ [Abbrechen]. Ergebnis: „Angemeldet als {Kontoname}“ (Steam `personaname`). Abbruch (`AUTH_CANCELLED`) und Zeitüberschreitung nach 5 min (`AUTH_TIMEOUT`) stellen den vorherigen Zustand her.
- **Rückfall:** SteamID64 von Hand (17 Ziffern; sonst Inline-Text „Eine SteamID64 hat 17 Ziffern.“).
- [Verbinden] ist aktiv, sobald Key und Konto vorliegen. Danach startet der erste Sync; die Zeile zeigt `syncing`.
- Privates Steam-Profil: `ACCOUNT_PROFILE_PRIVATE` (§5). Ein Konto mit 0 Spielen ist kein Fehler.

### 3.2 Epic Games, GOG, Battle.net, Ubisoft Connect, EA app (ab Stufe 2): Browser-Login

- [Verbinden …] öffnet ein **eigenes Anmeldefenster** von ICHI mit der offiziellen Login-Seite der Plattform. Der Fenstertitel lautet „Bei {Plattform} anmelden – ICHI“.
- Im Hauptfenster steht in der Zeile „Warte auf die Anmeldung …“ [Abbrechen].
- Schließt der Nutzer das Fenster, ist das ein Abbruch ohne Fehlertext; die Zeile bleibt `disconnected`.
- Erfolg: Das Fenster schließt sich, die Zeile zeigt `syncing`, danach `connected`.
- Vorab-Hinweis im Dialog vor dem Öffnen: „Du meldest dich direkt bei {Plattform} an. ICHI sieht dein Passwort nicht und speichert nur die Anmeldung für {Plattform}.“ [Abbrechen] [Weiter].

## 4. Konto trennen

```
Steam-Konto trennen?
ICHI meldet sich bei Steam ab und löscht die gespeicherten Zugangsdaten.

[ ] Synchronisierte Daten entfernen
    Entfernt nicht installierte Spiele, Spielzeiten laut Steam und Erfolge,
    die nur aus dem Konto stammen. In ICHI erfasste Spielzeit bleibt.

Was nur Steam widerrufen kann:  Web-API-Key verwalten ↗
                                        [Abbrechen]  [Trennen]
```

- Checkbox **standardmäßig aus**. Ist sie aus, bleiben synchronisierte Daten gespeichert und ausgeblendet, bis das Konto wieder verbunden ist.
- Fokus auf [Abbrechen]; Esc bricht ab.
- Die Widerruf-Links sind feste Links der Plattform (`open_external_link`, ADR-0011). Steam: Key-Verwaltung `steamcommunity.com/dev/apikey`. Die UI übergibt nie eine URL, nur die `linkId` des festen Links; die OpenID-Anmeldung braucht keinen Widerruf (ICHI speichert nur die SteamID). Andere Plattformen: aus dem jeweiligen Spike [A]; ohne Link entfällt die Zeile.
- Danach Toast „{Plattform}-Konto getrennt.“ Die Zeile zeigt `disconnected`.
- Entfernen der ganzen Plattform: Dialog in sources-and-manual-games.md §3.3 (Checkbox „Zugangsdaten löschen“, Standard an).

## 5. Fehlertexte (ohne Codes; Codes nur in [Details])

| Code | Text | Aktion |
|---|---|---|
| `AUTH_REQUIRED` | „Melde dich bei {Plattform} an, um das Konto zu verwenden.“ | [Anmelden …] |
| `AUTH_EXPIRED` | „Die Anmeldung bei {Plattform} ist abgelaufen. Die zuletzt synchronisierten Daten bleiben sichtbar.“ | [Erneut anmelden …] |
| `ACCOUNT_RATE_LIMITED{retryAfterSec}` | „{Plattform} lässt gerade keine weiteren Abfragen zu. Nächster Versuch in {n} min.“ | [Jetzt synchronisieren] deaktiviert bis dahin |
| `ACCOUNT_UNREACHABLE` | „{Plattform} ist gerade nicht erreichbar. Die zuletzt synchronisierten Daten bleiben sichtbar.“ | [Erneut versuchen] |
| `ACCOUNT_FORMAT_CHANGED` | „{Plattform} liefert Daten in einem unbekannten Format. Diese Anbindung braucht ein Update von ICHI.“ | [Details] |
| `AUTH_CANCELLED` | kein Text; vorheriger Zustand | – |
| `AUTH_TIMEOUT` | „Die Anmeldung bei {Plattform} hat zu lange gedauert. Versuche es erneut.“ | [Verbinden …] |
| `ACCOUNT_PROFILE_PRIVATE` | „Steam gibt für dein Profil keine Spiele frei. Prüfe die Privatsphäre-Einstellungen deines Steam-Profils. Bisher synchronisierte Daten bleiben erhalten.“ | fester Link „Privatsphäre-Einstellungen ↗“ (`open_external_link` mit `linkId`; Ziel `https://steamcommunity.com/my/edit/settings`, [A] ungeprüft, Spike Stufe 1) |
| `INTEGRATION_DISABLED` | „Die Kontoanbindung für {Plattform} ist ausgeschaltet.“ (nur Wettlauf) | – |

- `{n}` = `retryAfterSec` aufgerundet auf Minuten, unter 1 min „gleich“.
- Kein Fehler erscheint als Modal. Offline ist kein eigener Zustand; die Zeile zeigt `ACCOUNT_UNREACHABLE` erst nach einem Sync-Versuch.

## 6. Wirkung in der Bibliothek

- Nicht installierte Spiele aus dem Konto erscheinen nach E2 neu (creative-foundation.md §4.2, §7.1).
- Spielzeit laut Plattform: empty-states.md §4 (Plattformwert vor ICHI-Spielzeit, nie addiert, Quelle immer genannt).
- Kein Sync-Indikator in der Bibliothek außer der ProgressLine unter der Toolbar während eines manuellen Syncs.

## 7. Tastatur und Barrierefreiheit

- Alle Dialoge: Tab-Reihenfolge von oben nach unten, Enter löst den Primärbutton aus, Esc bricht ab.
- Statuswechsel der Kontozeile in einer `status`-Region („{Plattform} synchronisiert“, „Anmeldung abgelaufen“).
- Das Passwortfeld hat ein sichtbares Label und `autocomplete="off"`.

## 8. Akzeptanzkriterien

| # | Kriterium |
|---|---|
| **AK-AC1** | Plattform ohne Konto: keine Warnung, kein Badge, nur „Konto: nicht verbunden“ mit [Verbinden …] |
| **AK-AC2** | Steam verbinden mit Key und OpenID: Zeile wechselt über `syncing` zu „verbunden als {Name}“; der Key ist danach nirgends sichtbar, nur „Key gespeichert“ |
| **AK-AC3** | OpenID scheitert: SteamID64 von Hand führt ebenfalls zu `connected`; eine falsche Länge zeigt den Inline-Text |
| **AK-AC4** | Sync beim Start nur, wenn der letzte > 24 h zurückliegt; kein Toast beim automatischen Sync |
| **AK-AC5** | `auth_expired`: Badge an „Quellen“, Zeile mit [Erneut anmelden …]; Bibliothek unverändert, kein Banner, keine Daten verloren |
| **AK-AC6** | Jeder Code aus §5 zeigt seinen Text ohne Code; `ACCOUNT_RATE_LIMITED` nennt die Wartezeit und sperrt [Jetzt synchronisieren] so lange |
| **AK-AC7** | Trennen mit Checkbox aus: synchronisierte Daten bleiben gespeichert und ausgeblendet; mit Checkbox an: entfernt, aber die in ICHI erfasste Spielzeit bleibt |
| **AK-AC8** | Browser-Login (ab Stufe 2): Schließen des Anmeldefensters bricht ohne Fehlertext ab |
| **AK-AC9** | Alles per Tastatur bedienbar; Statuswechsel werden angesagt |

## 9. Anforderungen an Architect und Core (beantwortet 2026-12-10, ADR-0015)

| # | Anforderung | Antwort |
|---|---|---|
| RQ-AC1 | Kontoname | `account_link.account_label`, nur lokal, nie im Log; Steam `personaname`; andere Plattformen per Spike, sonst ohne Namen |
| RQ-AC2 | Widerrufsseiten | Steam `steamcommunity.com/dev/apikey`; andere per Spike [A] |
| RQ-AC3 | OpenID-Fortschritt | Status `connecting` (Speicher), `AUTH_CANCELLED`, `AUTH_TIMEOUT` (5 min [A]), `account_connect_cancel` |
| RQ-AC4 | privates Profil | `ACCOUNT_PROFILE_PRIVATE` [A, Spike Stufe 1]; Sync unvollständig, nichts geht verloren |
| RQ-AC5 | URL der Steam-Privatsphäre-Einstellungen | `https://steamcommunity.com/my/edit/settings` [A], fester Link in der Allowlist (ADR-0015); die UI übergibt nur die `linkId` |

## 10. Offene Punkte

| # | Frage | Empfehlung | Wer |
|---|---|---|---|
| O-AC1 | „Synchronisierte Daten entfernen“ standardmäßig aus? | ja (nichts geht unbeabsichtigt verloren, A8; entspricht ADR-0015) | PO |
