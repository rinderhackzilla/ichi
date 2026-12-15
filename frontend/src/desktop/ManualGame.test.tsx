import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { Api } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { ManualGameActions, ManualGameDialog } from './ManualGame';

afterEach(cleanup);

// jsdom exposes HTMLDialogElement without the native modal operations.
Object.assign(HTMLDialogElement.prototype, {
  showModal(this: HTMLDialogElement) { this.open = true; },
  close(this: HTMLDialogElement) { this.open = false; },
});

const picked = {
  pickRef: 'opaque-exe',
  displayPath: 'C:/Games/Game.exe',
  defaultFolder: 'C:/Games',
  searchTerm: 'Standalone',
  check: { state: 'available' as const },
};

const added = { gameId: 'new', reactivated: false, artworkRequested: false, artworkLinkFailed: false };

function providerMock(): Api {
  const api = createMockApi();
  return {
    ...api,
    sgdb: {
      ...api.sgdb,
      status: async () => ({ status: 'ok', enabled: true, keyConfigured: true, retryAfterSec: null }),
    },
    manual: { ...api.manual, pickExe: async () => picked },
  };
}

it('uses picker references and saves without any link if a unique result was only preselected', async () => {
  const base = providerMock();
  const add = vi.fn(async (_input: Parameters<Api['manual']['add']>[0]) => added);
  const api: Api = {
    ...base,
    manual: {
      ...base.manual,
      search: async () => [
        { matchRef: 'match', previewRef: 'preview', name: 'One match', platformMatch: false, verified: true },
      ],
      pickFolder: async () => ({ pickRef: 'opaque-folder', displayPath: 'C:/Working' }),
      add,
    },
  };
  const onAdded = vi.fn();
  render(<ManualGameDialog api={api} onAdded={onAdded} onCancel={() => {}} onVisit={() => {}} />);
  fireEvent.click(screen.getByRole('button', { name: 'EXE auswählen' }));
  const match = await screen.findByRole<HTMLInputElement>('radio', { name: 'One match' });
  expect(match.checked).toBe(true);
  expect(match.closest('label')?.querySelector('img')?.src).toBe('http://ichi-img.localhost/preview/preview');
  fireEvent.click(screen.getByRole('button', { name: 'Arbeitsverzeichnis auswählen' }));
  await screen.findByText('C:/Working');
  fireEvent.change(screen.getByLabelText('Startparameter'), { target: { value: '--fullscreen' } });
  fireEvent.click(screen.getByRole('button', { name: 'Ohne Zuordnung hinzufügen' }));
  await waitFor(() => expect(onAdded).toHaveBeenCalledWith(added));
  expect(add).toHaveBeenCalledWith({
    pickRef: 'opaque-exe', workingRef: 'opaque-folder', installRef: null,
    title: 'Standalone', args: '--fullscreen', matchRef: null,
  });
});

it('sends a link only after confirmation and retains an editable title', async () => {
  const base = providerMock();
  const add = vi.fn(async (_input: Parameters<Api['manual']['add']>[0]) => added);
  const api: Api = {
    ...base,
    manual: {
      ...base.manual,
      search: async () => [{ matchRef: 'chosen', previewRef: null, name: 'Provider title', platformMatch: false, verified: true }],
      add,
    },
  };
  render(<ManualGameDialog api={api} onAdded={() => {}} onCancel={() => {}} onVisit={() => {}} />);
  fireEvent.click(screen.getByRole('button', { name: 'EXE auswählen' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Zuordnung bestätigen' }));
  expect((screen.getByLabelText('Spieltitel') as HTMLInputElement).value).toBe('Provider title');
  fireEvent.change(screen.getByLabelText('Spieltitel'), { target: { value: 'Own title' } });
  fireEvent.click(screen.getByRole('button', { name: 'Spiel hinzufügen' }));
  await waitFor(() => expect(add).toHaveBeenCalledWith(expect.objectContaining({ title: 'Own title', matchRef: 'chosen' })));
});

it('can create the game when SteamGridDB is offline', async () => {
  const base = providerMock();
  const add = vi.fn(async (_input: Parameters<Api['manual']['add']>[0]) => added);
  const api: Api = {
    ...base,
    manual: {
      ...base.manual,
      search: async () => { throw { code: 'offline' }; },
      add,
    },
  };
  render(<ManualGameDialog api={api} onAdded={() => {}} onCancel={() => {}} onVisit={() => {}} />);
  fireEvent.click(screen.getByRole('button', { name: 'EXE auswählen' }));
  await screen.findByText(/SteamGridDB ist gerade nicht verfügbar/);
  fireEvent.click(screen.getByRole('button', { name: 'Ohne Zuordnung hinzufügen' }));
  await waitFor(() => expect(add).toHaveBeenCalledWith(expect.objectContaining({ matchRef: null })));
});

it('offers all three overlap actions and only saves the decision for the selected pair', async () => {
  const api = createMockApi();
  const keepBoth = vi.fn(async (_manual: string, _platform: string) => {});
  const onVisit = vi.fn();
  const game = mockGame({
    gameId: 'local', platform: 'local',
    manualOverlaps: [{ platformGameId: 'epic', platform: 'epic' }],
  });
  render(<ManualGameActions game={game} manual={{ ...api.manual, keepBoth }} canEdit onVisit={onVisit} onChange={async () => {}} />);
  expect(screen.getByRole('button', { name: 'Manuellen Eintrag entfernen' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Zum Plattform-Eintrag' }));
  expect(onVisit).toHaveBeenCalledWith('epic');
  fireEvent.click(screen.getByRole('button', { name: 'Beide behalten' }));
  await waitFor(() => expect(keepBoth).toHaveBeenCalledWith('local', 'epic'));
});
