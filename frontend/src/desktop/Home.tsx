import { Fragment, useLayoutEffect, useRef, type ReactNode } from 'react';
import { visibleSections, type SectionId } from '../shared/layout';
import { useI18n } from '../shared/i18n';
import type { Api, Collection, UserPreferences } from '../shared/ipc/api';
import { homeGames, homeHighlights } from '../shared/library/select';
import { useLanguage } from '../shared/locale';
import { HomeHero } from './HomeHero';
import { GameShelf, type GameGridProps } from './GameGrid';
import { CollectionShelves } from './Modules';

export function Home({ api, games, preferences, collections = [], onSelect, onExit, actions }: Pick<GameGridProps, 'games' | 'onSelect' | 'actions'> & {
  api: Api;
  preferences: UserPreferences;
  collections?: Collection[];
  onExit: () => void;
}) {
  const { ui } = useI18n();
  const language = useLanguage();
  const { allGames, favorites } = homeGames(games, preferences, 0, language);
  // Same choice as the desktop Start: the hero is "Weiterspielen", the shelf after it never repeats it.
  const order = visibleSections('home', preferences) as SectionId<'home'>[];
  const { hero: featured, recent } = homeHighlights(allGames, preferences.continuePlaying ? preferences.continuePlayingLimit : 0, language, order.includes('hero'));
  const shelves = useRef<HTMLDivElement>(null);
  const exit = useRef<HTMLButtonElement>(null);
  const isEmpty = allGames.length === 0;
  const gridProps = { onSelect, actions };

  useLayoutEffect(() => {
    const target = isEmpty ? exit.current : shelves.current?.querySelector<HTMLButtonElement>('button:not(.rail-arrow)');
    // First shelf card; with no shelf (all switched off or empty) the hero's first action, so focus never gets lost.
    (target ?? document.querySelector<HTMLButtonElement>('.start-hero button'))?.focus({ preventScroll: true });
  }, [isEmpty]);

  if (isEmpty) {
    return (
      <section className="empty">
        <h2>{ui.homeEmpty}</h2>
        <p>{ui.homeSetup}</p>
        <button ref={exit} type="button" className="primary" onClick={onExit}>{ui.toDesktop}</button>
      </section>
    );
  }

  // ADR-0022: the sections in the order and visibility from Settings → Seiten.
  const sections: Record<SectionId<'home'>, () => ReactNode> = {
    hero: () => featured && <HomeHero api={api} game={featured} actions={actions} onSelect={onSelect} storeEnabled={preferences.showStore} />,
    continue: () => <GameShelf title={ui.recentlyPlayed} games={recent} {...gridProps} recent />,
    favorites: () => <GameShelf title={ui.favorites} games={favorites} {...gridProps} />,
    collections: () => <CollectionShelves collections={collections} games={allGames} {...gridProps} />,
    allGames: () => <GameShelf title={ui.allGames} games={allGames} {...gridProps} />,
  };
  const heroFirst = order[0] === 'hero';

  return (
    <div className={`library home ${preferences.coverSize === 'compact' ? 'compact-covers' : ''}`}>
      {heroFirst && sections.hero()}
      <div ref={shelves}>
        {order.filter((_, i) => !(heroFirst && i === 0)).map(id => <Fragment key={id}>{sections[id]()}</Fragment>)}
      </div>
    </div>
  );
}
