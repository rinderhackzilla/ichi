import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import type { Friend, FriendSource } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { App } from './App';

afterEach(cleanup);

const friend = (name: string, presence: Friend['presence'], extra: Partial<Friend> = {}): Friend =>
  ({ platform: 'steam', id: name, name, avatar: null, presence, game: null, libraryGameId: null, lastOnlineAt: null, ...extra });
const unsupported = (platform: FriendSource['platform']): FriendSource => ({ platform, state: 'unsupported', count: 0, error: null });

async function openFriends(api: ReturnType<typeof createMockApi>) {
  render(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Freunde' }));
  return screen.findByRole('heading', { level: 1, name: 'Freunde' });
}

it('puts friends in game first and largest, online smaller, and folds offline friends', async () => {
  const api = createMockApi({
    games: [mockGame({ gameId: 'g1', displayTitle: 'Hofleben' })],
    friends: {
      friends: [
        friend('Ada', 'inGame', { game: 'Hofleben', libraryGameId: 'g1' }),
        friend('Bo', 'online'),
        friend('Cy', 'offline'),
      ],
      sources: [{ platform: 'steam', state: 'ok', count: 3, error: null }, unsupported('gog'), unsupported('epic')],
    },
  });
  await openFriends(api);
  expect(await screen.findByText('1 im Spiel · 1 online')).toBeTruthy();
  const playing = within(screen.getByRole('region', { name: 'Im Spiel' }));
  expect(playing.getByText('Spielt Hofleben')).toBeTruthy();
  expect(playing.getByText('Ada').closest('.friend-card')?.getAttribute('data-size')).toBe('lg');
  expect(within(screen.getByRole('region', { name: 'Online' })).getByText('Bo').closest('.friend-card')?.getAttribute('data-size')).toBe('md');
  const offline = screen.getByText('Offline', { selector: 'summary' }).closest('details')!;
  expect(offline.open).toBe(false);
  expect(within(offline).getByText('Cy')).toBeTruthy();
  // Platform states are one quiet line at the end; unsupported ones share a folded note with the reason.
  expect(screen.getByText('Steam · 3 Freunde')).toBeTruthy();
  const note = screen.getByText(/Noch ohne Freundesliste: (GOG|Epic)/).closest('details')!;
  expect(within(note).getByText(/GOG Galaxy/)).toBeTruthy();
  fireEvent.click(playing.getByRole('button', { name: 'Zum Spiel' }));
  expect(await screen.findByRole('heading', { level: 1, name: 'Hofleben' })).toBeTruthy();
});

it('opens offline friends while searching', async () => {
  const api = createMockApi({
    friends: { friends: [friend('Bo', 'online'), friend('Cy', 'offline')], sources: [{ platform: 'steam', state: 'ok', count: 2, error: null }] },
  });
  await openFriends(api);
  fireEvent.change(screen.getByRole('searchbox', { name: 'Freunde durchsuchen' }), { target: { value: 'cy' } });
  const offline = screen.getByText('Offline', { selector: 'summary' }).closest('details')!;
  expect(offline.open).toBe(true);
  expect(screen.queryByText('Bo')).toBeNull();
});

it('explains a private Steam friends list and opens Steam privacy settings', async () => {
  const api = createMockApi({
    friends: { friends: [], sources: [{ platform: 'steam', state: 'failed', count: 0, error: { code: 'ACCOUNT_PROFILE_PRIVATE', params: {} } }] },
  });
  await openFriends(api);
  const help = within(await screen.findByRole('region', { name: 'Steam-Freundesliste ist privat' }));
  expect(help.getByText(/Freundesliste auf „Öffentlich“/)).toBeTruthy();
  expect(screen.queryByText('Die verbundenen Konten melden keine Freunde.')).toBeNull();
  fireEvent.click(help.getByRole('button', { name: 'Steam-Datenschutz öffnen' }));
  expect(api.calls.at(-1)).toEqual(['steamPrivacyOpen']);
});
