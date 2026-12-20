import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { createMockApi, mockGame, mockSource } from '../shared/ipc/mock';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(cleanup);

const ids = (region: HTMLElement) => Array.from(region.querySelectorAll<HTMLElement>('.bp-tile')).map(tile => tile.dataset.gameId);

it('opens Big Picture Home with one row at a time; the stage follows the focus and ↓/↑ switches the row', async () => {
  const oldest = mockGame({ gameId: 'old', displayTitle: 'Aeltestes Spiel', addedAt: '2026-12-01T10:00:00Z', lastPlayedAt: '2026-12-10T12:00:00Z', playtimeMinutes: 600 });
  const alpha = mockGame({ gameId: 'alpha', displayTitle: 'Alpha', addedAt: '2026-12-02T10:00:00Z', lastPlayedAt: '2026-12-08T12:00:00Z' });
  const beta = mockGame({ gameId: 'beta', displayTitle: 'Beta', addedAt: '2026-12-02T11:00:00+01:00' });
  const purchase = mockGame({ gameId: 'purchase', displayTitle: 'Gekauftes Spiel', addedAt: '2026-12-10T12:00:00Z', lastPlayedAt: '2026-12-10T12:00:00Z', status: 'notInstalled' });
  const api = createMockApi({ games: [beta, purchase, alpha, oldest] });
  const launch = vi.spyOn(api, 'gameLaunch');
  renderLibrary(<App api={api} />);

  await screen.findByText('Gekauftes Spiel');
  fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  // The top row: installed games, the last played first; the game that is not installed is not in it.
  const installed = screen.getByRole('region', { name: 'Weiterspielen & installiert' });
  expect(ids(installed)).toEqual(['old', 'alpha', 'beta']);
  expect(document.activeElement).toBe(installed.querySelector('.bp-tile'));
  const stage = () => document.querySelector<HTMLElement>('.bp-stage')!;
  expect(within(stage()).getByRole('heading', { name: 'Aeltestes Spiel' })).toBeTruthy();
  expect(within(stage()).getByText('10 Std.')).toBeTruthy();
  expect(within(stage()).getByRole('button', { name: /Weiterspielen/ })).toBeTruthy();

  // The stage follows the focused tile.
  fireEvent.focus(installed.querySelector('[data-game-id="alpha"]')!);
  expect(within(stage()).getByRole('heading', { name: 'Alpha' })).toBeTruthy();

  // ↓: "Für dich" (owned, never started), the stage says why; ↓ again: all games; ↑ goes back.
  fireEvent.keyDown(document.activeElement!, { key: 'ArrowDown' });
  const forYou = await screen.findByRole('region', { name: 'Für dich · aus deiner Bibliothek' });
  expect(ids(forYou)).toEqual(['beta']);
  expect(screen.queryByRole('region', { name: 'Weiterspielen & installiert' })).toBeNull();
  expect(within(stage()).getByText(/nie gestartet/)).toBeTruthy();
  expect(document.activeElement).toBe(forYou.querySelector('.bp-tile'));
  fireEvent.keyDown(document.activeElement!, { key: 'ArrowDown' });
  const all = await screen.findByRole('region', { name: 'Alle Spiele' });
  expect(ids(all)).toEqual(['alpha', 'beta', 'old']);
  fireEvent.keyDown(document.activeElement!, { key: 'ArrowUp' });
  expect(await screen.findByRole('region', { name: 'Für dich · aus deiner Bibliothek' })).toBeTruthy();

  // A on a tile plays the game; X (the stage's "Spielseite") opens its page.
  fireEvent.click(screen.getByRole('button', { name: /^Beta/ }));
  await waitFor(() => expect(launch).toHaveBeenCalledWith('beta'));
  fireEvent.click(within(stage()).getByRole('button', { name: /Spielseite/ }));
  expect(await screen.findByRole('button', { name: 'Spielen' })).toBeTruthy();
  // Back returns to the same row.
  fireEvent.mouseUp(document.body, { button: 3 });
  expect(await screen.findByRole('region', { name: 'Für dich · aus deiner Bibliothek' })).toBeTruthy();

  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  expect(screen.getByText('Gekauftes Spiel')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Zum Desktop' }));
  expect(screen.getByRole('button', { name: 'Einstellungen' })).toBeTruthy();
});

it('renders a return action when only uninstalled games are present', async () => {
  const games = [mockGame({ status: 'notInstalled' })];
  renderLibrary(<App api={createMockApi({ games })} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
  expect(screen.queryByRole('region', { name: 'Installiert' })).toBeNull();
  expect(screen.queryByRole('region', { name: 'Alle Spiele' })).toBeNull();
  const toDesktop = await within(screen.getByRole('main')).findByRole('button', { name: 'Zum Desktop' });
  expect(document.activeElement).toBe(toDesktop);
  fireEvent.click(toDesktop);
  expect(await screen.findByRole('heading', { name: 'Bibliothek' })).toBeTruthy();
});

it('focuses Zum Desktop when a source update removes the last Home card', async () => {
  const api = createMockApi({ games: [mockGame()] });
  renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
  const card = (await screen.findByRole('region', { name: 'Installiert' })).querySelector<HTMLElement>('.bp-tile')!;
  expect(document.activeElement).toBe(card);

  await act(async () => api.push({ sources: [mockSource({ localEnabled: false })] }));
  expect(card.isConnected).toBe(false);
  const toDesktop = within(screen.getByRole('main')).getByRole('button', { name: 'Zum Desktop' });
  expect(document.activeElement).toBe(toDesktop);
});

it('follows the game status in the Weiterspielen stage on both surfaces', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 'run', displayTitle: 'Läuft gerade', lastPlayedAt: '2026-12-12T12:00:00Z', status: 'running', runningSince: '2026-12-12T12:00:00Z' }),
    mockGame({ gameId: 'next', displayTitle: 'Danach', lastPlayedAt: '2026-12-10T12:00:00Z' }),
  ] });
  render(<App api={api} />);
  const hero = within(await screen.findByRole('region', { name: 'Weiterspielen' }));
  expect(hero.getByRole('heading', { name: 'Läuft gerade' })).toBeTruthy();
  expect(hero.getByRole('button', { name: 'Zum Spiel wechseln' })).toBeTruthy();
  expect(hero.queryByRole('button', { name: /Spielen/ })).toBeNull();

  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  expect(within(screen.getByRole('region', { name: 'Weiterspielen' })).getByRole('button', { name: /Zum Spiel wechseln/ })).toBeTruthy();
  expect(ids(screen.getByRole('region', { name: 'Weiterspielen & installiert' }))).toEqual(['run', 'next']);
});
