# Drittanbieter-Hinweise (P5)

ICHI übernimmt Code nur aus freizügigen Lizenzen; GPL-Projekte und Projekte ohne Lizenz dienen nur als Referenz.
Hier stehen die Quellen, deren Wissen oder Daten in ICHI eingeflossen sind, mit ihren Lizenztexten.

| Quelle | Lizenz | Verwendung in ICHI |
|---|---|---|
| FriendsOfGalaxy/galaxy-integration-uplay | MIT | Registry-Layout von Ubisoft Connect und `uplay://launch/` (`adapters/ubisoft.rs`), nur nachgebaut |
| bartok765/galaxy_blizzard_plugin | MIT | Tabelle Produkt-UID → Startcode und `--exec="launch …"` (`adapters/battlenet.rs`) |
| FriendsOfGalaxy/galaxy-integration-origin | keine Lizenzdatei | nur Referenz für `origin2://game/launch` (nichts übernommen) |
| Rall3n/galaxy-integration-amazon | GPL-3.0 | nur gelesen, nichts übernommen (Amazon Games nicht eingebaut) |
| zoyekerako/tvos-deck ("tvOS Deck") | MIT | Gestaltungsideen (Fokus, Glas, Top Shelf), kein Code übernommen |
| catppuccin/palette | MIT | Farbwerte der Variante Mocha für das Theme `catppuccin` (`tokens.css`, ADR-0021) |
| rose-pine/palette | MIT | Farbwerte der Hauptvariante für das Theme `rosePine` (`tokens.css`, ADR-0021) |
| DeckThemes/SDH-CssLoader | GPL-3.0 | nur Idee: Themes und schaltbare Patches; nichts übernommen |
| SteamDeckHomebrew/decky-loader | GPL-2.0 | nur gelesen: Plugin-Modell; keine Plugin-Laufzeit in ICHI (ADR-0021) |
| free-loader (Decky-Plugin) | BSD-3-Clause | nur Idee: Gratis-Spiele über GamerPower; kein Code übernommen |
| suggestme-decky-plugin | BSD-3-Clause | nur Idee: Vorschlagsarten (Backlog, vergessene Spiele, Zufall); kein Code übernommen |
| SDH-AudioLoader | MIT | nur Idee: Klänge in der Oberfläche; keine Klangdateien, die Töne erzeugt ICHI selbst |
| TabMaster (Decky-Plugin) | GPL-3.0 | nur Idee: eigene Sammlungen als Reiter; nichts übernommen |
| Deck-Shelves (Decky-Plugin) | BSD-3-Clause | nur Idee: Regale je Sammlung; kein Code übernommen |
| GamerPower API | Nutzungsbedingungen (frei, Nennung mit Link) | Daten der Gratis-Spiele; Hinweis „Daten von GamerPower.com“ auf der Startseite |
| SDH-AudioLoader (Paketformat) | MIT | ICHI liest das Paketformat (`pack.json`, Steam-Deck-Dateinamen, `menu_music.mp3`) eigener Pakete im Soundordner; kein Code übernommen, keine Klangdateien gebündelt (ADR-0022) |
| hltb-for-deck (Decky-Plugin) | MIT | nur Idee: Spieldauer auf der Spielseite; keine Abfrage von HowLongToBeat, kein Code übernommen (ADR-0022) |
| HowLongToBeat | Nutzungsbedingungen | keine automatisierten Abfragen; ICHI öffnet nur die Website, Zeiten trägt man selbst ein |
| simple-icons/simple-icons | CC0-1.0 (Pfaddaten); Logos sind Marken ihrer Inhaber | Pfaddaten der Zeichen für Steam, Epic Games, GOG, Ubisoft, EA und Battle.net in `desktop/PlatformLogo.tsx`, unverändert; nur zur Benennung der Plattform (ADR-0022) |

## FriendsOfGalaxy/galaxy-integration-uplay

```
MIT License

Copyright (c) 2019 FriendsOfGalaxy

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## bartok765/galaxy_blizzard_plugin

```
MIT License

Copyright (c) 2019 vlad-glint, FriendsOfGalaxy, felipeparaujo, BradleyPJ, Stanzilla, piergud, bartok765
Copyright (c) 2020 bartok765, wanze, saitho, elkangaroo, jordantram
Copyright (c) 2021 bartok765, duffyboyo, nwarrenfl

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## catppuccin/palette

```
MIT License

Copyright (c) 2021 Catppuccin

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## rose-pine/palette

```
MIT License

Copyright (c) mvllow

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## GamerPower API

Laut den Nutzungsbedingungen von GamerPower ist die API für private und gewerbliche Nutzung frei, verlangt aber eine Nennung mit aktivem Link auf GamerPower.com, verbietet, die Daten als eigene auszugeben oder zu verkaufen, und erlaubt höchstens 10 Anfragen pro Sekunde. ICHI fragt höchstens einmal pro Stunde ab, nennt die Quelle auf der Startseite und öffnet beim Klick die Aktionsseite auf gamerpower.com.

## Simple Icons

Die SVG-Pfaddaten von Simple Icons stehen unter CC0-1.0 (https://creativecommons.org/publicdomain/zero/1.0/).
Die dargestellten Logos sind Marken ihrer jeweiligen Inhaber (Valve, Epic Games, CD PROJEKT, Ubisoft, Electronic Arts, Blizzard Entertainment). ICHI nutzt sie unverändert und einfarbig, nur um anzuzeigen, von welcher Plattform ein Spiel stammt; ICHI ist mit keinem der Inhaber verbunden und wird nicht von ihnen unterstützt. Simple Icons weist darauf hin, dass für die Marken die Richtlinien der Inhaber gelten.
