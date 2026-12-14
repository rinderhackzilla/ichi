import { cleanup, render, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { App } from './App';
import { renderLibrary } from './testUtils';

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

  const platforms = within(screen.getByRole('group', { name: 'Plattformen' }));
  fireEvent.click(platforms.getByRole('button', { name: 'Epic Games' }));
  fireEvent.click(platforms.getByRole('button', { name: 'Manuell' }));
  expect(titles(grid())).toEqual(['Zeta', 'Beta', 'Gamma']);
  fireEvent.click(screen.getByRole('checkbox', { name: 'Installiert' }));
  fireEvent.click(screen.getByRole('button', { name: 'Favoriten' }));
  expect(titles(grid())).toEqual(['Gamma']);
  expect(screen.queryByRole('region', { name: 'Weiterspielen' })).toBeNull();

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
  const images = screen.getByRole('region', { name: 'Eigenes Spiel' }).querySelectorAll('img');
  expect(Array.from(images, img => img.getAttribute('src'))).toEqual([
    'http://ichi-img.localhost/hero-local/original', 'http://ichi-img.localhost/cover-local/w300',
  ]);
  expect(detail.getByText('Installiert')).toBeTruthy();
  expect(detail.getByText('45 min · in ICHI erfasst')).toBeTruthy();
  fireEvent.click(detail.getByRole('button', { name: 'Favorit' }));
  await waitFor(() => expect(detail.getByRole('button', { name: 'Favorit' }).getAttribute('aria-pressed')).toBe('true'));
  fireEvent.click(detail.getByRole('button', { name: 'Zurück' }));
  expect(await grid().findByRole('img', { name: 'Favorit' })).toBeTruthy();
  expect(save).toHaveBeenCalledWith('manual', true);

  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  expect(await screen.findByRole('region', { name: 'Favoriten' })).toBeTruthy();
  fireEvent.click(within(screen.getByRole('region', { name: 'Favoriten' })).getByRole('button', { name: /Eigenes Spiel/ }));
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
  const featured = () => within(screen.getByRole('region', { name: 'Hervorgehobenes Spiel' }));
  const recent = () => within(screen.getByRole('region', { name: 'Weiterspielen' }));

  await screen.findByRole('region', { name: 'Hervorgehobenes Spiel' });
  expect(featured().getByRole('heading', { name: 'Alpha' })).toBeTruthy();
  expect(titles(recent())).toEqual(['Alpha']);
  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  expect(titles(grid())).toEqual(['Alpha', 'Wallpaper Engine']);

  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  expect(featured().getByRole('heading', { name: 'Alpha' })).toBeTruthy();
  expect(titles(recent())).toEqual(['Alpha']);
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
  const featured = () => within(screen.getByRole('region', { name: 'Hervorgehobenes Spiel' }));

  await screen.findByRole('region', { name: 'Hervorgehobenes Spiel' });
  expect(featured().getByRole('heading', { name: 'Beta' })).toBeTruthy();
  fireEvent.click(navigation.getByRole('button', { name: 'Bibliothek' }));
  expect(screen.queryByRole('region', { name: 'Hervorgehobenes Spiel' })).toBeNull();
  expect(screen.queryByRole('region', { name: 'Weiterspielen' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Favoriten' }));
  expect(titles(grid())).toEqual(['Alpha']);

  fireEvent.click(navigation.getByRole('button', { name: 'Start' }));
  expect(featured().getByRole('heading', { name: 'Beta' })).toBeTruthy();
  expect(screen.queryByRole('list', { name: 'Alle Spiele' })).toBeNull();
  fireEvent.click(navigation.getByRole('button', { name: 'Bibliothek' }));
  expect(titles(grid())).toEqual(['Alpha']);
});
