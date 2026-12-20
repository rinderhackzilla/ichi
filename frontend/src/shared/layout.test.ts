import { expect, it } from 'vitest';
import { defaultPreferences } from './settings';
import { moveSection, PAGE_SECTIONS, resolveLayout, setSectionVisible, visibleSections } from './layout';

it('keeps the built-in order when nothing is saved', () => {
  expect(resolveLayout('game').map(s => s.id)).toEqual([...PAGE_SECTIONS.game]);
  expect(resolveLayout('game').every(s => s.visible)).toBe(true);
});

it('follows the saved order, skips unknown sections and puts missing ones after their predecessor', () => {
  const layout = resolveLayout('home', [
    { id: 'allGames', visible: true },
    { id: 'gone', visible: true },
    { id: 'hero', visible: false },
    { id: 'allGames', visible: false },
  ]);
  expect(layout).toEqual([
    { id: 'allGames', visible: true },
    { id: 'hero', visible: false },
    { id: 'installed', visible: true },
    { id: 'forYou', visible: true },
    { id: 'favorites', visible: true },
    { id: 'collections', visible: true },
  ]);
});

it('moves and switches sections without leaving the list', () => {
  const layout = resolveLayout('game');
  expect(moveSection(layout, 'collections', -1)).toBe(layout);
  expect(moveSection(layout, 'history', -1).map(s => s.id).slice(0, 2)).toEqual(['history', 'collections']);
  expect(moveSection(layout, 'tools', 1)).toBe(layout);
  expect(setSectionVisible(layout, 'market', false).find(s => s.id === 'market')?.visible).toBe(false);
});

it('shows a section only when its module or library switch is on too', () => {
  expect(visibleSections('start', { ...defaultPreferences, freeGames: true })).toEqual([...PAGE_SECTIONS.start]);
  // "discover" has two switches (Store, Gratis-Spiele) and renders whatever of them is on, so it stays listed.
  const off = { ...defaultPreferences, freeGames: false, showStore: false, continuePlaying: false };
  // The wishlist needs the Store module (its prices come from Steam).
  expect(visibleSections('start', off)).toEqual(['hero', 'installed', 'forYou', 'collections', 'discover']);
  expect(visibleSections('game', { ...defaultPreferences, marketData: false })).toEqual(['collections', 'history', 'achievements', 'media', 'storeInfo', 'tools']);
  // Collections on the game page are the picker, not the shelves.
  expect(visibleSections('game', { ...defaultPreferences, collectionShelves: false })).toContain('collections');
  const hidden = { ...defaultPreferences, pageLayouts: { start: [], home: [{ id: 'hero', visible: false }], game: [] } };
  expect(visibleSections('home', hidden)).toEqual(['installed', 'forYou', 'favorites', 'collections', 'allGames']);
});
