import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { App } from './App';

afterEach(cleanup);

const titles = () => within(screen.getByRole('list', { name: 'Alle Spiele' })).getAllByRole('listitem').map(item => item.querySelector('.title, strong')?.textContent);

const openTvLibrary = async () => {
  render(<App api={createMockApi({
    settings: { preferences: { ...defaultPreferences, libraryView: 'list' }, version: '0.1.0', fullscreen: true },
    games: [
      mockGame({ gameId: 'a', displayTitle: 'Alpha', platform: 'steam', lastPlayedAt: '2026-11-02T12:00:00Z', playtimeMinutes: 30 }),
      mockGame({ gameId: 'b', displayTitle: 'Beta', platform: 'epic', lastPlayedAt: '2026-12-01T12:00:00Z', playtimeMinutes: 600 }),
      mockGame({ gameId: 'c', displayTitle: 'Gamma', platform: 'gog', installState: 'notInstalled', status: 'notInstalled' }),
    ],
  })} />);
  await waitFor(() => expect(document.querySelector('.fullscreen-shell')).toBeTruthy());
  await screen.findAllByText('Alpha');
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Hauptnavigation' })).getByRole('button', { name: 'Bibliothek' }));
  await screen.findByRole('list', { name: 'Alle Spiele' });
};

it('gives the TV library its own search field and pills for the controller instead of menus', async () => {
  await openTvLibrary();
  expect(screen.getByRole('searchbox', { name: 'Bibliothek durchsuchen' })).toBeTruthy();
  expect(screen.queryByRole('combobox')).toBeNull();
  expect(screen.getByRole('list', { name: 'Alle Spiele' }).classList.contains('game-list')).toBe(false);
  expect(titles()).toEqual(['Alpha', 'Beta', 'Gamma']);

  // Platforms are one choice at a time; pressing the chosen one again shows all.
  const platforms = within(screen.getByRole('group', { name: 'Plattformen' }));
  fireEvent.click(platforms.getByRole('button', { name: 'Epic Games' }));
  expect(titles()).toEqual(['Beta']);
  fireEvent.click(platforms.getByRole('button', { name: 'Epic Games' }));
  expect(titles()).toEqual(['Alpha', 'Beta', 'Gamma']);

  const actions = within(screen.getByRole('group', { name: 'Anzeigen und sortieren' }));
  fireEvent.click(actions.getByRole('button', { name: 'Installiert' }));
  expect(titles()).toEqual(['Alpha', 'Beta']);
  fireEvent.click(actions.getByRole('button', { name: 'Installiert' }));

  // Each press of the sort pill takes the next order.
  fireEvent.click(actions.getByRole('button', { name: /Sortiert nach Name/ }));
  expect(actions.getByRole('button', { name: /Sortiert nach Zuletzt gespielt/ })).toBeTruthy();
  expect(titles()).toEqual(['Beta', 'Alpha', 'Gamma']);
  fireEvent.click(actions.getByRole('button', { name: /Sortiert nach Zuletzt gespielt/ }));
  expect(titles()[0]).toBe('Beta');
  expect(actions.getByRole('button', { name: /Sortiert nach Meistgespielt/ })).toBeTruthy();

  // The search field filters in place; the on-screen keyboard types into it.
  const field = screen.getByRole('searchbox', { name: 'Bibliothek durchsuchen' });
  fireEvent.focus(field);
  const keyboard = within(screen.getByRole('group', { name: 'Bildschirmtastatur' }));
  fireEvent.click(keyboard.getByRole('button', { name: 'g' }));
  fireEvent.click(keyboard.getByRole('button', { name: 'a' }));
  expect((field as HTMLInputElement).value).toBe('ga');
  expect(titles()).toEqual(['Gamma']);
  fireEvent.click(keyboard.getByRole('button', { name: 'Leeren' }));
  expect([...titles()].sort()).toEqual(['Alpha', 'Beta', 'Gamma']);
});
