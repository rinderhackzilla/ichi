# ADR-0021: Eingebaute Module statt Plugin-Laufzeit

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`.
- Grundlage: Auftrag des PO vom 2026-12-15, 00:08: „Schau nochmal welche Plugins Sinn machen, welche als Module eingebunden werden können. Schau mal was wir von Decky Plugins und css übernehmen können.“
- Bezug: ADR-0011 (Sicherheitsmodell), ADR-0013 (Integrationsgrenzen), ADR-0017 (Design), ADR-0019 (Marktdaten), ADR-0020 (Freunde)

## Kontext
Decky Loader lädt Python- und JavaScript-Plugins zur Laufzeit in den Steam-Client (CEF) auf SteamOS, CSS Loader spielt CSS-Themes und Patches in dieselbe Oberfläche ein. Gesichtet wurden 27 Plugins aus der Decky-Plugin-Datenbank sowie die CSS-Loader-Themes; die Lizenz jedes Repos wurde einzeln geprüft (LICENSE-Datei).

## Entscheidung
1. **Keine Plugin-Laufzeit.** ICHI lädt keinen fremden Code nach. Gründe: Ein Plugin bekäme die Tauri-Rechte der App (Dateisystem, Prozessstart, Netz) und würde das Sicherheitsmodell aus ADR-0011 aushebeln; Decky-Plugins setzen SteamOS, den Steam-Client und CEF voraus und laufen unter Windows nicht; Decky Loader (GPL-2.0), CSS Loader (GPL-3.0) und viele Plugins stehen unter GPL, ICHI hat keine Lizenz, also wird von dort nichts übernommen.
2. **Eingebaute Module.** Was sinnvoll ist, baut ICHI selbst nach. Jedes Modul ist in Einstellungen → **Module** einzeln schaltbar; die Karte nennt, was das Modul tut, welche Dienste es anfragt und welches Plugin die Idee lieferte. Die Kategorie ersetzt „Online & Hinweise“.
3. **Module und Standards:**

| Modul | Einstellung | Standard | Netz | Idee aus |
|---|---|---|---|---|
| Marktdaten | `marketData` | an | Steam, CheapShark (ADR-0019) | SteamDB, IsThereAnyDeal-Plugin (GPL-3, nur Idee) |
| Gratis-Spiele auf Start | `freeGames` | an | `www.gamerpower.com`, höchstens 1× pro Stunde | Free Loader (BSD-3) |
| Sammlungen als Regale | `collectionShelves` | an | keins, lokal in SQLite (Migration 0009) | TabMaster (GPL-3, nur Idee), Deck-Shelves (BSD-3) |
| Spielvorschläge | `suggestMode` (`mixed`, `backlog`, `forgotten`, `random`) | `mixed` | keins | SuggestMe (BSD-3) |
| Klänge im Vollbild | `uiSounds` | aus | keins, Töne per WebAudio erzeugt | Audio Loader (MIT) |
| Freunde-Hinweise | `friendAlerts` | an | Steam (ADR-0020) | — |
| Store | `showStore` | an | Steam Store | — |

4. **Gratis-Spiele:** Befehl `free_games_list` liest `https://www.gamerpower.com/api/giveaways?platform=pc&type=game`, nur aktive Aktionen, höchstens 24, Cache 1 h. `free_game_open(id)` öffnet nur die gecachte Aktionsseite und nur, wenn sie `https://www.gamerpower.com/…` ist (kein Port, keine Zugangsdaten). Die GamerPower-Bedingungen verlangen eine Nennung mit Link; die Startseite zeigt „Daten von GamerPower.com“, der Link ist die jeweilige Aktionsseite.
5. **Sammlungen:** Tabellen `collection` und `collection_game` (Migration 0009, Löschen kaskadiert). Befehle `collections_list`, `collection_create`, `collection_rename`, `collection_delete`, `collection_set_game`; Namen 1–60 Zeichen, eindeutig ohne Groß-/Kleinschreibung. Oberfläche: „Sammlungen“ auf der Spielseite (ankreuzen oder neue anlegen), Filter „Sammlung“ in der Bibliothek, ein Regal je Sammlung auf Start und im Vollbild, Umbenennen und Löschen unter Einstellungen → Module.
6. **Stil-Patches nach CSS-Loader-Vorbild** (Einstellungen → Darstellung): Themes **Catppuccin Mocha** und **Rosé Pine** (Farbwerte aus den MIT-lizenzierten Paletten), Ecken (`corners`: Standard, Eckig, Rund) und leuchtender Fokus (`coverGlow`). Farbwerte stehen weiter nur in `tokens.css` (AK-V1).

## Nicht übernommen
- ProtonDB-Badges, Spieleinstellungen für das Deck, Speicherbereinigung, Steam-Status-Server, Screenshot-Manager: nur unter SteamOS sinnvoll oder Deck-spezifisch.
- Spielmusik aus YouTube (GameThemeMusic, GPL-3): Abruf von YouTube ohne offizielle Schnittstelle.
- HowLongToBeat (MIT): nutzt eine inoffizielle Schnittstelle, die die Nutzungsbedingungen von Ziff Davis untersagen; am 2026-12-15 auf Wunsch des Nutzers komplett entfernt (ADR-0022).
- Discord-Status (BSD-3): braucht eine eigene Discord-Anwendung mit Client-ID; offen für eine spätere Entscheidung.
- Ludusavi-Sicherungen (BSD-3): sinnvoll, setzt aber eine Installation von Ludusavi voraus; offen.
- Emuchievements, Junk-Store, Benachrichtigungen, Playtime, Playcount, Deck-Roulette: entweder nicht passend oder in ICHI schon vorhanden.

## Folgen
- Neue Module entstehen als normaler Code mit Tests und ADR-Eintrag, nicht als nachladbare Erweiterung.
- Live-Abruf von GamerPower ist ungeprüft (Proxy der Entwicklungsumgebung); die Feldnamen folgen der öffentlichen Dokumentation (`id`, `title`, `worth`, `platforms`, `end_date`, `status`, `gamerpower_url`).
