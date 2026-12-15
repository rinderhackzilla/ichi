import { Fragment, useLayoutEffect, useRef, type ReactNode } from 'react';
import { visibleSections, type SectionId } from '../shared/layout';
import { useI18n } from '../shared/i18n';
import type { Collection, UserPreferences } from '../shared/ipc/api';
import { featuredGame, homeGames } from '../shared/library/select';
import { useLanguage } from '../shared/locale';
import { LibraryHero } from './LibraryHero';
import { GameShelf, type GameGridProps } from './GameGrid';
import { CollectionShelves } from './Modules';

export function Home({ games, preferences, collections = [], onSelect, onExit, actions }: Pick<GameGridProps, 'games' | 'onSelect' | 'actions'> & {
  preferences: UserPreferences;
  collections?: Collection[];
  onExit: () => void;
}) {
  const { ui } = useI18n();
  const language = useLanguage();
  const { allGames, continuePlaying, favorites } = homeGames(games, preferences, preferences.continuePlaying ? preferences.continuePlayingLimit : 0, language);
  const shelves = useRef<HTMLDivElement>(null);
  const exit = useRef<HTMLButtonElement>(null);
  const featured = featuredGame(allGames, language);
  const isEmpty = allGames.length === 0;
  const gridProps = { onSelect, actions };

  useLayoutEffect(() => {
    const target = isEmpty ? exit.current : shelves.current?.querySelector('button');
    target?.focus({ preventScroll: true });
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
    hero: () => featured && <LibraryHero game={featured} actions={actions} onSelect={onSelect} />,
    continue: () => <GameShelf title={ui.continuePlaying} games={continuePlaying} {...gridProps} recent />,
    favorites: () => <GameShelf title={ui.favorites} games={favorites} {...gridProps} />,
    collections: () => <CollectionShelves collections={collections} games={allGames} {...gridProps} />,
    allGames: () => <GameShelf title={ui.allGames} games={allGames} {...gridProps} />,
  };
  const order = visibleSections('home', preferences) as SectionId<'home'>[];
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
