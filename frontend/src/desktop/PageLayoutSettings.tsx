// Settings → Seiten (ADR-0022): which sections a page shows and in which order.
// Idea from the Decky plugins Deck-Shelves and TabMaster (ordering the home shelves); no code is taken.
import type { UserPreferences } from '../shared/ipc/api';
import { featureSwitch, moveSection, resolveLayout, setSectionVisible, type PageId, type SectionState } from '../shared/layout';
import { useTranslation } from '../shared/locale';

type Props = { preferences: UserPreferences; onChange: (changes: Partial<UserPreferences>) => void };

export function PageLayoutSettings({ preferences: p, onChange }: Props) {
  const t = useTranslation();
  const pages: [PageId, string, string][] = [
    ['start', t('Start im Desktop-Modus', 'Start in desktop mode'), t('Die erste Seite im normalen Fenster.', 'The first page in the normal window.')],
    ['home', t('Startseite im Vollbild', 'Home in fullscreen'), t('Die Reihen im Vollbildmodus, eine nach der anderen mit ↑ und ↓.', 'The rows in fullscreen mode, one at a time with ↑ and ↓.')],
    ['game', t('Spielseite', 'Game page'), t('Unter dem Kopf mit Titel und Spielen-Knopf.', 'Below the header with the title and the play button.')],
  ];
  const names: Record<string, string> = {
    hero: t('Weiterspielen (großes Titelbild)', 'Continue playing (large hero)'),
    continue: t('Zuletzt gespielt', 'Recently played'),
    installed: t('Bereit zum Spielen (installierte Spiele)', 'Ready to play (installed games)'),
    forYou: t('Für dich: Empfehlung aus der Bibliothek, letzte 7 Tage, Gut zu wissen', 'For you: pick from your library, last 7 days, good to know'),
    wishlist: t('Aus deiner Wunschliste', 'From your wishlist'),
    collections: t('Sammlungen', 'Collections'),
    discover: t('Entdecken: Neuerscheinungen, Topseller, Angebote, Gratis-Spiele', 'Discover: new releases, top sellers, specials, free games'),
    favorites: t('Favoriten', 'Favorites'),
    allGames: t('Alle Spiele', 'All games'),
    history: t('Spielverlauf', 'Play history'),
    achievements: t('Erfolge', 'Achievements'),
    media: t('Screenshots', 'Screenshots'),
    market: t('Spielerzahl und Preise', 'Players and prices'),
    storeInfo: t('Beschreibung und Bilder aus dem Store', 'Store description and screenshots'),
    tools: t('Artwork und Werkzeuge', 'Artwork and tools'),
  };
  const switchNames: Partial<Record<keyof UserPreferences, string>> = {
    continuePlaying: t('Bibliothek → Zuletzt gespielt', 'Library → Recently played'),
    collectionShelves: t('Module → Sammlungen', 'Modules → Collections'),
    freeGames: t('Module → Gratis-Spiele', 'Modules → Free games'),
    showStore: t('Module → Store', 'Modules → Store'),
    marketData: t('Module → Marktdaten', 'Modules → Market data'),
  };
  const save = (page: PageId, layout: SectionState[]) => onChange({ pageLayouts: { ...p.pageLayouts, [page]: layout } });

  return (
    <>
      {pages.map(([page, title, note]) => {
        const layout = resolveLayout(page, p.pageLayouts[page]);
        const changed = (p.pageLayouts[page] ?? []).length > 0;
        return (
          <section key={page} className="settings-group page-layout" aria-label={title}>
            <h3>{title}</h3>
            <ol className="settings-card page-sections">
              {layout.map((section, index) => {
                const feature = featureSwitch(page, section.id);
                const off = feature !== null && p[feature] !== true;
                const name = names[section.id] ?? section.id;
                return (
                  <li key={section.id} className="settings-row page-section" data-hidden={!section.visible || off ? true : undefined}>
                    <span>{name}{off && feature && <small className="settings-hint">{t(`Ausgeschaltet unter ${switchNames[feature]}.`, `Switched off under ${switchNames[feature]}.`)}</small>}</span>
                    <span className="page-section-move">
                      <button type="button" aria-label={t(`${name} nach oben`, `Move ${name} up`)} disabled={index === 0} onClick={() => save(page, moveSection(layout, section.id, -1))}>↑</button>
                      <button type="button" aria-label={t(`${name} nach unten`, `Move ${name} down`)} disabled={index === layout.length - 1} onClick={() => save(page, moveSection(layout, section.id, 1))}>↓</button>
                    </span>
                    <input type="checkbox" role="switch" aria-label={t(`${name} anzeigen`, `Show ${name}`)} checked={section.visible}
                      onChange={event => save(page, setSectionVisible(layout, section.id, event.target.checked))} />
                  </li>
                );
              })}
            </ol>
            <p className="settings-note page-layout-note">
              {note}{' '}
              {changed && <button type="button" className="link-button" onClick={() => save(page, [])}>{t('Standard wiederherstellen', 'Restore default')}</button>}
            </p>
          </section>
        );
      })}
      <p className="settings-note">{t('Ein Abschnitt ohne Inhalt, etwa ohne Favoriten, nimmt keinen Platz ein.', 'A section without content, such as no favorites, takes no space.')}</p>
    </>
  );
}
