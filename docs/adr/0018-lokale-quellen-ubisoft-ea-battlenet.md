# ADR-0018: Lokale Quellen Ubisoft Connect, EA app und Battle.net

- Status: **Accepted** (2026-12-15), umgesetzt auf Branch `claude/complete-hub`. Freigabe des PO am 2026-12-14 um 23:39: „Ignoriere die Blocker und baue alles so wie du es brauchst.“
- Grundlage: Auftrag des PO vom 2026-12-14: weitere Plattformen (EA, Ubisoft, Battle.net) einbinden, GOG-Galaxy-Plugins als Grundlage, Lizenzen beachten.
- Bezug: ADR-0006, ADR-0007, ADR-0011, ADR-0013 (Quellenkatalog #30/#31, #40/#41, #50/#51), ADR-0015, ADR-0016

## Kontext
Die drei Launcher haben keine offiziellen, offline lesbaren Bibliotheks-APIs. Die GOG-Galaxy-Plugins der Community zeigen, wo die Launcher ihre Installationen in Windows ablegen.

## Lizenzprüfung der Vorlagen
Details und Lizenztexte in `docs/licenses/THIRD_PARTY.md`.
| Plugin | Lizenz | Verwendung |
|---|---|---|
| FriendsOfGalaxy/galaxy-integration-uplay | MIT | Registry-Pfade und Start-URI übernommen (kein Code kopiert), Hinweis erhalten |
| bartok765/galaxy_blizzard_plugin | MIT | Tabelle Produkt-UID → Produktcode übernommen, Hinweis erhalten |
| FriendsOfGalaxy/galaxy-integration-origin | keine Lizenz | nur gelesen; nichts übernommen |
| GPL-lizenzierte Plugins | GPL | nicht verwendet |
In Plugins eingebettete Client-IDs und -Secrets (z. B. Battle.net, Epic, GOG Galaxy) werden **nicht** verwendet.

## Entscheidung
Je Plattform ein lokaler Adapter: nur lesend, offline, ohne Anmeldung, ohne verschlüsselte Caches.
| Plattform | Installierte Spiele | Start (nur über den Launcher) |
|---|---|---|
| Ubisoft Connect | `HKLM\SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs\<id>` → `InstallDir`; Titel aus dem Uninstall-Eintrag `Uplay Install <id>` | `uplay://launch/<id>/0` |
| EA app | Uninstall-Einträge mit `EAInstaller\…\Cleanup.exe`; Titel und Content-ID aus `__Installer\installerdata.xml` | `origin2://game/launch?offerIds=<content id>` |
| Battle.net | Uninstall-Einträge mit `Blizzard Uninstaller.exe --uid=<uid>` | `Battle.net.exe --exec="launch <Produktcode>"` |
- Die Start-Allowlist (ADR-0011) erlaubt nur genau diese Muster; `uplay://install/…` oder Store-Links sind abgelehnt.
- Kontoanbindung (Teil B von ADR-0013) für diese drei: **nicht umgesetzt**, weil es keine offiziellen APIs mit eigenen Zugangsdaten gibt.
- Die Quellen werden wie Steam/Epic über `platform_source` hinzugefügt (ADR-0016), nie automatisch.

## Folgen
- Unter Linux nur mit Unit-Tests auf nachgebildeten Registry-Daten und Dateien geprüft. Auf Windows ungeprüft: echte Registry-Einträge, URI-Starts, Battle.net-Startparameter.
- Neue Battle.net-Spiele brauchen einen Eintrag in der UID-Tabelle; unbekannte UIDs erscheinen ohne Startziel.
- Die Launcher-Regel aus ADR-0007/0011/0013 bleibt unverändert; Plattformspiele starten weiter nur über ihren Launcher (bestehende Regel). Die von Duet notierte PO-Entscheidung „Launcher behalten“ vom 2026-12-15 ist nicht vom Nutzer bestätigt. Hintergrund: `docs/reports/2026-12-15-direktstart-exe.md`.
