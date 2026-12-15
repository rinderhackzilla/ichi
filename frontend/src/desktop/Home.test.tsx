import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { createMockApi, mockGame, mockSource } from '../shared/ipc/mock';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(cleanup);

it('opens Home from Desktop and orders both shelves without uninstalled games', async () => {
  const firstPlayed = '2026-12-08T12:00:00Z';
  const lastPlayed = '2026-12-10T12:00:00Z';
  const oldest = mockGame({ gameId: 'old', displayTitle: 'Aeltestes Spiel', addedAt: '2026-12-01T10:00:00Z', lastPlayedAt: lastPlayed });
  const alpha = mockGame({ gameId: 'alpha', displayTitle: 'Alpha', addedAt: '2026-12-02T10:00:00Z', lastPlayedAt: firstPlayed });
  const beta = mockGame({ gameId: 'beta', displayTitle: 'Beta', addedAt: '2026-12-02T11:00:00+01:00' });
  const purchase = mockGame({ gameId: 'purchase', displayTitle: 'Gekauftes Spiel', addedAt: lastPlayed, lastPlayedAt: lastPlayed, status: 'notInstalled' });
  renderLibrary(<App api={createMockApi({ games: [beta, purchase, alpha, oldest] })} />);

  await screen.findByText('Gekauftes Spiel');
  fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  const recent = within(screen.getByRole('region', { name: 'Zuletzt gespielt' }));
  const all = within(screen.getByRole('region', { name: 'Alle Spiele' }));
  // The hero "Weiterspielen" holds the last played game; "Zuletzt gespielt" does not repeat it.
  expect(within(screen.getByRole('region', { name: 'Weiterspielen' })).getByRole('heading', { name: 'Aeltestes Spiel' })).toBeTruthy();
  expect(recent.getAllByRole('button').map((button) => button.querySelector('strong')?.textContent)).toEqual(['Alpha']);
  expect(all.getAllByRole('button').map((button) => button.querySelector('strong')?.textContent)).toEqual(['Alpha', 'Beta', 'Aeltestes Spiel']);
  expect(document.activeElement).toBe(recent.getAllByRole('button')[0]);
  fireEvent.click(all.getByRole('button', { name: /Alpha/ }));
  expect(screen.getByRole('button', { name: 'Spielen' })).toBeTruthy();

  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  expect(screen.getByText('Gekauftes Spiel')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Zum Desktop' }));
  expect(screen.getByRole('button', { name: 'Einstellungen' })).toBeTruthy();
});

it('renders a return action when only uninstalled games are present', async () => {
  const games = [mockGame({ status: 'notInstalled' })];
  renderLibrary(<App api={createMockApi({ games })} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
  expect(screen.queryByRole('region', { name: 'Zuletzt gespielt' })).toBeNull();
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
  const card = within(await screen.findByRole('region', { name: 'Alle Spiele' })).getByRole('button');
  expect(document.activeElement).toBe(card);

  await act(async () => api.push({ sources: [mockSource({ localEnabled: false })] }));
  expect(card.isConnected).toBe(false);
  const toDesktop = within(screen.getByRole('main')).getByRole('button', { name: 'Zum Desktop' });
  expect(document.activeElement).toBe(toDesktop);
});

it('follows the game status in the Weiterspielen hero on both surfaces', async () => {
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
  expect(within(screen.getByRole('region', { name: 'Weiterspielen' })).getByRole('button', { name: 'Zum Spiel wechseln' })).toBeTruthy();
  expect(within(screen.getByRole('region', { name: 'Zuletzt gespielt' })).getAllByRole('listitem')).toHaveLength(1);
});
