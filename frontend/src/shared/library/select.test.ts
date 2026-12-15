import { describe, expect, it } from 'vitest';
import { mockGame } from '../ipc/mock';
import { countInvisible, defaultVisibility, homeGames, selectVisibleGames, type Mode } from './select';

const games = [
  mockGame({ gameId: 'b', displayTitle: 'The Beta', sortTitle: 'beta' }),
  mockGame({ gameId: 'a', displayTitle: 'alpha' }),
  mockGame({ gameId: 't', displayTitle: 'Tool', isTechnical: true }),
  mockGame({ gameId: 'h', displayTitle: 'Hidden', hidden: true }),
  mockGame({ gameId: 'th', displayTitle: 'Tool hidden', isTechnical: true, hidden: true }),
];
const ids = (showTechnicalComponents: boolean, showHidden: boolean, mode: Mode = 'desktop') =>
  selectVisibleGames(games, { showTechnicalComponents, showHidden }, mode).map((g) => g.gameId);

describe('selectVisibleGames', () => {
  it('hides technical and hidden entries by default and sorts by title', () => {
    expect(selectVisibleGames(games, defaultVisibility, 'desktop').map((g) => g.gameId)).toEqual(['a', 'b']);
  });
  it('applies both switches independently (AK-TC8)', () => {
    expect(ids(true, false)).toEqual(['a', 'b', 't']);
    expect(ids(false, true)).toEqual(['a', 'b', 'h']);
    expect(ids(true, true)).toEqual(['a', 'b', 'h', 't', 'th']);
  });
  it('never shows technical entries in fullscreen (AK-TC6)', () => {
    expect(ids(true, true, 'fullscreen')).toEqual(['a', 'b', 'h']);
  });
  it('does not mutate its input', () => {
    ids(true, true);
    expect(games[0].gameId).toBe('b');
  });
  it('keeps uninstalled games in the library but excludes them from Home (O-NI1/2)', () => {
    const purchase = mockGame({ gameId: 'purchase', status: 'notInstalled', lastPlayedAt: '2026-12-01T10:00:00Z' });
    const library = selectVisibleGames([...games, purchase], defaultVisibility, 'fullscreen');
    expect(library).toContain(purchase);
    expect(homeGames(library).allGames).toEqual(library.filter((game) => game !== purchase));
    expect(homeGames(library).continuePlaying).toEqual([]);
  });
  it('counts invisible entries once, technical before hidden', () => {
    expect(countInvisible(games)).toEqual({ technical: 2, hidden: 1 });
  });
});
