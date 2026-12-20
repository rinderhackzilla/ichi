import { cleanup, render, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { App } from './App';
import { openPlatformFilter, renderLibrary } from './testUtils';

afterEach(cleanup);

const grid = () => within(screen.getByRole('list', { name: 'Alle Spiele' }));
const titles = (list: ReturnType<typeof within>) => list.getAllByRole('listitem').map((item: HTMLElement) => item.querySelector('strong')?.textContent);

it('combines platform, installed and favorite filters and preserves the query in fullscreen', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 'steam', displayTitle: 'Alpha', favorite: true, lastPlayedAt: '2026-12-10T12:00:00Z' }),
    mockGame({ gameId: 'epic', displayTitle: 'Beta', platform: 'epic', favorite: true, status: 'notInstalled' }),
    mockGame({ gameId: 'manual', displayTitle: 'Gamma', platform: 'local', favorite: true }),
    mockGame({ gameId: 'played', displayTitle: 'Zeta', platform: 'local', lastPlayedAt: '2026-12-11T12:00:00Z' }),
  ] });
  renderLibrary(<App api={api} />);
  await screen.findByRole('list', { name: 'Alle Spiele' });
  expect(titles(grid())).toEqual(['Alpha', 'Beta', 'Gamma', 'Zeta']);
  fireEvent.change(screen.getByRole('combobox', { name: 'Sortieren nach' }), { target: { value: 'lastPlayed' } });
  expect(titles(grid())).toEqual(['Zeta', 'Alpha', 'Beta', 'Gamma']);

  openPlatformFilter();
  const platforms = within(screen.getByRole('group', { name: 'Plattformen' }));
  fireEvent.click(platforms.getByRole('button', { name: 'Epic Games' }));
  fireEvent.click(platforms.getByRole('button', { name: 'Manuell' }));
  expect(titles(grid())).toEqual(['Zeta', 'Beta', 'Gamma']);
  fireEvent.click(within(screen.getByRole('group', { name: 'Anzeigen' })).getByRole('button', { name: 'Installiert' }));
  fireEvent.click(screen.getByRole('button', { name: 'Favoriten' }));
  expect(titles(grid())).toEqual(['Gamma']);
  expect(screen.queryByRole('region', { name: 'Zuletzt gespielt' })).toBeNull();

  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  expect(titles(grid())).toEqual(['Gamma']);
  expect(screen.getByRole('button', { name: 'Favoriten' }).getAttribute('aria-pressed')).toBe('true');
});

it('shares artwork, launch and persistent favorite actions between the library and Home', async () => {
  const api = createMockApi({ games: [mockGame({ gameId: 'manual', displayTitle: 'Eigenes Spiel', platform: 'local', coverId: 'cover-local', heroId: 'hero-local', playtimeMinutes: 45, playtimeSource: 'ichi' })] });
  const save = vi.spyOn(api, 'gameSetFavorite');
  const launch = vi.spyOn(api, 'gameLaunch');
  renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: /Eigenes Spiel/ }));
  const detail = within(screen.getByRole('region', { name: 'Eigenes Spiel' }));
  const images = screen.getByRole('region', { name: 'Eigenes Spiel' }).querySelectorAll('img:not(.cover-glow img)');
  // The page's colour wash is made from the small cover.
  expect(document.querySelector('.cover-glow img')?.getAttribute('src')).toBe('http://ichi-img.localhost/cover-local/w300');
  // The page opens with the same hero header as Home: hero art, no separate cover.
  expect(Array.from(images, img => img.getAttribute('src'))).toEqual(['http://ichi-img.localhost/hero-local/original']);
  expect(detail.getByText('Installiert')).toBeTruthy();
  expect(detail.getByText('45 min · in ICHI erfasst')).toBeTruthy();
  fireEvent.click(detail.getByRole('button', { name: 'Favorit' }));
  await waitFor(() => expect(detail.getByRole('button', { name: 'Favorit' }).getAttribute('aria-pressed')).toBe('true'));
  fireEvent.click(detail.getByRole('button', { name: 'Zurück' }));
  expect(await grid().findByRole('img', { name: 'Favorit' })).toBeTruthy();
  expect(save).toHaveBeenCalledWith('manual', true);

  // Big Picture: ↓ from the installed row to "Favoriten", X (the stage's "Spielseite") opens the game page.
  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('region', { name: 'Installiert' });
  fireEvent.keyDown(document.activeElement!, { key: 'ArrowDown' });
  const favorites = await screen.findByRole('region', { name: 'Favoriten' });
  expect(favorites.querySelector('[data-game-id="manual"]')).toBeTruthy();
  fireEvent.click(within(document.querySelector<HTMLElement>('.bp-stage')!).getByRole('button', { name: /Spielseite/ }));
  const homeDetail = within(screen.getByRole('region', { name: 'Eigenes Spiel' }));
  expect(homeDetail.getByRole('button', { name: 'Favorit' }).getAttribute('aria-pressed')).toBe('true');
  fireEvent.click(homeDetail.getByRole('button', { name: 'Spielen' }));
  expect(launch).toHaveBeenCalledWith('manual');
  fireEvent.click(homeDetail.getByRole('button', { name: 'Favorit' }));
  await waitFor(() => expect(homeDetail.getByRole('button', { name: 'Favorit' }).getAttribute('aria-pressed')).toBe('false'));
  fireEvent.click(homeDetail.getByRole('button', { name: 'Zurück' }));
  expect(screen.queryByRole('region', { name: 'Favoriten' })).toBeNull();
  expect(save).toHaveBeenLastCalledWith('manual', false);
});

it('keeps Wallpaper Engine in the library but excludes it from both featured and recent games', async () => {
  const games = [
    mockGame({ gameId: 'wallpaper', displayTitle: 'Wallpaper Engine', heroId: 'wallpaper-hero', lastPlayedAt: '2026-12-13T12:00:00Z' }),
    mockGame({ gameId: 'game', displayTitle: 'Alpha', heroId: 'alpha-hero', lastPlayedAt: '2026-12-12T12:00:00Z' }),
  ];
  render(<App api={createMockApi({ games })} />);
  const featured = () => within(screen.getByRole('region', { name: 'Weiterspielen' }));

  await screen.findByRole('region', { name: 'Weiterspielen' });
  expect(featured().getByRole('heading', { name: 'Alpha' })).toBeTruthy();
  // Alpha is the hero, so "Zuletzt gespielt" has nothing else to show and Wallpaper Engine never fills it.
  expect(screen.queryByRole('region', { name: 'Zuletzt gespielt' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  expect(titles(grid())).toEqual(['Alpha', 'Wallpaper Engine']);

  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  expect(featured().getByRole('heading', { name: 'Alpha' })).toBeTruthy();
  expect(screen.queryByRole('region', { name: 'Zuletzt gespielt' })).toBeNull();
});

it('returns from a detail page to the focused card and keeps the query', async () => {
  renderLibrary(<App api={createMockApi({ games: [mockGame({ favorite: true, displayTitle: 'Alpha' })] })} />);
  await screen.findByRole('list', { name: 'Alle Spiele' });
  fireEvent.click(screen.getByRole('button', { name: 'Favoriten' }));
  const card = grid().getByRole('button', { name: /Alpha/ });
  card.focus();
  fireEvent.click(card);
  const back = screen.getByRole('button', { name: 'Zurück' });
  expect(document.activeElement).toBe(back);
  expect(screen.queryByRole('list', { name: 'Alle Spiele' })).toBeNull();
  fireEvent.keyDown(back, { key: 'Escape' });
  expect(document.activeElement).toBe(grid().getByRole('button', { name: /Alpha/ }));
  expect(screen.getByRole('button', { name: 'Favoriten' }).getAttribute('aria-pressed')).toBe('true');
});

it('opens the full library without the feature and keeps its filters when returning to Start', async () => {
  render(<App api={createMockApi({ games: [
    mockGame({ gameId: 'old', displayTitle: 'Alpha', heroId: 'old-hero', favorite: true, lastPlayedAt: '2026-12-10T12:00:00Z' }),
    mockGame({ gameId: 'new', displayTitle: 'Beta', lastPlayedAt: '2026-12-11T12:00:00Z' }),
  ] })} />);
  const navigation = within(screen.getByRole('navigation', { name: 'Hauptnavigation' }));
  const featured = () => within(screen.getByRole('region', { name: 'Weiterspielen' }));

  await screen.findByRole('region', { name: 'Weiterspielen' });
  expect(featured().getByRole('heading', { name: 'Beta' })).toBeTruthy();
  fireEvent.click(navigation.getByRole('button', { name: 'Bibliothek' }));
  expect(screen.queryByRole('region', { name: 'Weiterspielen' })).toBeNull();
  expect(screen.queryByRole('region', { name: 'Zuletzt gespielt' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Favoriten' }));
  expect(titles(grid())).toEqual(['Alpha']);

  fireEvent.click(navigation.getByRole('button', { name: 'Start' }));
  expect(featured().getByRole('heading', { name: 'Beta' })).toBeTruthy();
  expect(screen.queryByRole('list', { name: 'Alle Spiele' })).toBeNull();
  fireEvent.click(navigation.getByRole('button', { name: 'Bibliothek' }));
  expect(titles(grid())).toEqual(['Alpha']);
});

it('marks owned-only covers, tints missing covers per title and lists the facts of a game', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 'ready', displayTitle: 'Alpha' }),
    mockGame({ gameId: 'owned', displayTitle: 'Beta', platform: 'epic', status: 'notInstalled', installState: 'notInstalled' }),
  ] });
  renderLibrary(<App api={api} />);
  await screen.findByRole('list', { name: 'Alle Spiele' });
  const [alpha, beta] = grid().getAllByRole('listitem');
  expect(alpha.hasAttribute('data-owned')).toBe(false);
  expect(beta.hasAttribute('data-owned')).toBe(true);
  const hue = (item: HTMLElement) => item.querySelector<HTMLElement>('.cover-fallback')?.style.getPropertyValue('--fallback-hue');
  expect(hue(alpha)).not.toBe(hue(beta));

  fireEvent.click(within(alpha).getByRole('button', { name: /Alpha/ }));
  const facts = await screen.findByText('Plattform');
  expect(facts.nextElementSibling?.textContent).toBe('Steam');
  expect(screen.getByText('In der Bibliothek seit')).toBeTruthy();
});

it('searches titles, sorts by playtime or date added and shows a clear empty state', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 'a', displayTitle: 'Hollow Knight™', playtimeMinutes: 30, addedAt: '2026-12-01T10:00:00Z' }),
    mockGame({ gameId: 'b', displayTitle: 'Hades II', playtimeMinutes: 600, addedAt: '2026-12-03T10:00:00Z' }),
    mockGame({ gameId: 'c', displayTitle: 'Celeste', playtimeMinutes: null, addedAt: '2026-12-02T10:00:00Z' }),
  ] });
  renderLibrary(<App api={api} />);
  await screen.findByRole('list', { name: 'Alle Spiele' });
  const search = screen.getByRole('searchbox', { name: 'In der Bibliothek suchen' });
  // Case, ™ and word order do not matter.
  fireEvent.change(search, { target: { value: 'knight HOLLOW' } });
  await waitFor(() => expect(titles(grid())).toEqual(['Hollow Knight™']));
  expect(screen.getByText('1 von 3')).toBeTruthy();
  fireEvent.keyDown(search, { key: 'Escape' });
  await waitFor(() => expect(titles(grid())).toHaveLength(3));

  const sort = screen.getByRole('combobox', { name: 'Sortieren nach' });
  fireEvent.change(sort, { target: { value: 'playtime' } });
  expect(titles(grid())).toEqual(['Hades II', 'Hollow Knight™', 'Celeste']);
  fireEvent.change(sort, { target: { value: 'added' } });
  expect(titles(grid())).toEqual(['Hades II', 'Celeste', 'Hollow Knight™']);

  fireEvent.change(search, { target: { value: 'zelda' } });
  expect(await screen.findByRole('heading', { name: 'Nichts gefunden für „zelda“' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Filter zurücksetzen' }));
  await waitFor(() => expect(titles(grid())).toHaveLength(3));
  expect((search as HTMLInputElement).value).toBe('');
});

it('shows the installed games directly from the side column and from the quick search, like Steam', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 'a', displayTitle: 'Alpha', installState: 'installed' }),
    mockGame({ gameId: 'b', displayTitle: 'Beta', status: 'notInstalled', installState: 'notInstalled' }),
  ] });
  renderLibrary(<App api={api} />);
  await screen.findByRole('list', { name: 'Alle Spiele' });
  const scope = within(screen.getByRole('group', { name: 'Anzeigen' }));
  expect(scope.getByRole('button', { name: 'Alle' }).textContent).toBe('Alle2');
  expect(scope.getByRole('button', { name: 'Installiert' }).textContent).toBe('Installiert1');
  fireEvent.click(scope.getByRole('button', { name: 'Installiert' }));
  expect(titles(grid())).toEqual(['Alpha']);
  fireEvent.click(scope.getByRole('button', { name: 'Alle' }));
  expect(titles(grid())).toEqual(['Alpha', 'Beta']);

  fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
  fireEvent.click(await screen.findByRole('option', { name: /Installierte Spiele/ }));
  await waitFor(() => expect(titles(grid())).toEqual(['Alpha']));
  expect(within(screen.getByRole('group', { name: 'Anzeigen' })).getByRole('button', { name: 'Installiert' }).getAttribute('aria-pressed')).toBe('true');
});

it('opens a game page with the same hero header as Start: context line with the platform, wordmark or title', async () => {
  renderLibrary(<App api={createMockApi({ games: [mockGame({ gameId: 's', displayTitle: 'Hades', platform: 'steam', heroId: 'hero-s' })] })} />);
  fireEvent.click(await screen.findByRole('button', { name: /Hades/ }));
  const page = screen.getByRole('region', { name: 'Hades' });
  const stage = page.querySelector('.start-hero.detail-stage');
  expect(stage).toBeTruthy();
  expect(stage?.querySelector('.hero-context')?.textContent).toContain('Steam-Version');
  expect(within(page).getByRole('heading', { level: 1, name: 'Hades' })).toBeTruthy();
});
