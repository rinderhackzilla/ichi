import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { Api } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { SteamGridDbArtwork, SteamGridDbSettings } from './SteamGridDb';

afterEach(cleanup);

it('sends a write-only API key and clears the masked field', async () => {
  const setKey = vi.fn(async (_key: string) => {});
  const sgdb: Api['sgdb'] = {
    ...createMockApi().sgdb,
    status: async () => ({ enabled: true, keyConfigured: false, status: 'no_key', retryAfterSec: null }),
    setKey,
  };
  render(<SteamGridDbSettings sgdb={sgdb} canEdit />);
  const input = await screen.findByLabelText<HTMLInputElement>('SteamGridDB-API-Key');
  expect(input.type).toBe('password');
  fireEvent.change(input, { target: { value: 'synthetic-key' } });
  fireEvent.click(screen.getByRole('button', { name: 'Key speichern' }));
  await waitFor(() => expect(setKey).toHaveBeenCalledWith('synthetic-key'));
  expect(input.value).toBe('');
  expect(screen.queryByText('synthetic-key')).toBeNull();
});

it('requires a separate confirmation before replacing manual artwork and displays only a local preview', async () => {
  const game = mockGame();
  const select = vi.fn(async (_gameId: string, _assetRef: string, _replaceId: string | null) => {});
  const sgdb: Api['sgdb'] = {
    ...createMockApi().sgdb,
    status: async () => ({ enabled: true, keyConfigured: true, status: 'ok', retryAfterSec: null }),
    artwork: async () => ({ remoteGameId: 42, assets: [{ kind: 'cover', artworkId: 'old', source: 'user_file', author: null, manual: true }] }),
    assets: async () => ({ assets: [{ assetRef: 'token', author: 'Artist' }], page: 0, total: 1, hasMore: false }),
    select,
  };
  render(<SteamGridDbArtwork sgdb={sgdb} game={game} canEdit />);
  fireEvent.click(screen.getByRole('button', { name: 'Artwork ändern' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Bilder anzeigen' }));
  const pick = await screen.findByRole('button', { name: 'Cover 1 auswählen' });
  expect(pick.querySelector('img')?.src).toBe('http://ichi-img.localhost/preview/token');
  fireEvent.click(pick);
  expect(select).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Bild ersetzen' }));
  await waitFor(() => expect(select).toHaveBeenCalledWith(game.gameId, 'token', 'old'));
});
