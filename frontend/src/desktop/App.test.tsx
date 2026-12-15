import { act, cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createMockApi, mockGame, mockStatus } from '../shared/ipc/mock';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const tool = mockGame({ gameId: 't', displayTitle: 'Redistributables', isTechnical: true });
const failedScan = mockStatus({ state: 'error', errorCode: 'LIBRARYFOLDERS_MISSING' });

describe('desktop library', () => {
  it('lists games with title and platform, without technical entries', async () => {
    renderLibrary(<App api={createMockApi({ games: [mockGame({ displayTitle: 'Alpha' }), tool] })} />);
    expect(within(await screen.findByRole('listitem')).getByRole('button').textContent).toBe('AlphaSteam');
    expect(screen.getByRole('heading', { name: 'Bibliothek' })).toBeTruthy();
    expect(screen.getByText('1 Spiel')).toBeTruthy();
    expect(screen.queryByText('Redistributables')).toBeNull();
  });

  it('marks only missing installations, without actions', async () => {
    const games = [mockGame({ displayTitle: 'Alpha' }), mockGame({ gameId: 'm', displayTitle: 'Beta', installState: 'missing' })];
    renderLibrary(<App api={createMockApi({ games })} />);
    const [ok, missing] = await screen.findAllByRole('listitem');
    expect(within(ok).getByRole('button').textContent).toBe('AlphaSteam');
    expect(within(missing).getByRole('button').textContent).toBe('Beta⚠ Installation nicht gefundenSteam');
    expect(within(missing).queryByRole('button', { name: /Erneut|Exe|Spielen/ })).toBeNull();
  });

  it.each([
    ['not installed', [], [mockStatus({ state: 'not_installed', lastSuccessAt: null })], 'Steam nicht gefunden', /Steam wurde im gewählten Ordner nicht gefunden/],
    ['only technical', [tool], [mockStatus()], 'Keine Spiele gefunden', /nur technische Komponenten \(1\)/],
    ['no games', [], [mockStatus()], 'Keine Spiele gefunden', /Steam melden derzeit keine Spiele/],
    ['adapter error', [], [failedScan], 'Spiele konnten nicht eingelesen werden', /Die Steam-Bibliotheksliste fehlt/],
    ['hidden only', [mockGame({ hidden: true })], [mockStatus()], 'Alle Spiele sind ausgeblendet', null],
  ])('empty state: %s', async (_name, games, adapters, heading, text) => {
    renderLibrary(<App api={createMockApi({ games, adapters })} />);
    expect(await screen.findByRole('heading', { name: heading })).toBeTruthy();
    if (text) expect(screen.getByText(text)).toBeTruthy();
  });

  it('shows the first scan instead of an empty state', async () => {
    renderLibrary(<App api={createMockApi({ games: [], adapters: [mockStatus({ scanning: true, lastSuccessAt: null })] })} />);
    expect(await screen.findByText('Steam wird eingelesen …')).toBeTruthy();
    expect(screen.queryByText(/Keine/)).toBeNull();
  });

  it('keeps known games and shows a dismissible hint after a failed scan', async () => {
    renderLibrary(<App api={createMockApi({ adapters: [failedScan] })} />);
    expect(await screen.findByText(/zuletzt bekannten Spiele bleiben sichtbar/)).toBeTruthy();
    expect(screen.getByText(/Die Steam-Bibliotheksliste fehlt/)).toBeTruthy();
    expect(screen.getAllByRole('listitem').length).toBeGreaterThan(0);
    expect(screen.queryByRole('dialog')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Schließen' }));
    expect(screen.queryByText(/zuletzt bekannten Spiele/)).toBeNull();
  });

  it.each([
    ['LIBRARYFOLDERS_INVALID', /beschädigt oder nicht lesbar/],
    ['SCAN_TIMEOUT', /Steam hat nicht rechtzeitig geantwortet/],
    ['NOT_FOUND', /Steam: Unbekannter Fehler \(NOT_FOUND\)/],
  ] as const)('has a text for %s', async (errorCode, text) => {
    renderLibrary(<App api={createMockApi({ games: [], adapters: [mockStatus({ state: 'error', errorCode })] })} />);
    expect(await screen.findByText(text)).toBeTruthy();
  });

  it('reloads on change events and unsubscribes on unmount', async () => {
    const api = createMockApi({ games: [] });
    const view = renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Keine Spiele gefunden' });
    act(() => api.push({ games: [mockGame({ displayTitle: 'Neu' })] }));
    expect(await screen.findByText('Neu', { selector: 'strong' })).toBeTruthy();
    view.unmount();
    await waitFor(() => expect(api.listenerCount()).toBe(0));
  });

  it('ignores a slow response that a newer one overtook', async () => {
    const api = createMockApi({ games: [] });
    let resolveOld!: (games: []) => void;
    const spy = vi.spyOn(api, 'libraryList').mockReturnValueOnce(new Promise((resolve) => (resolveOld = resolve)));
    renderLibrary(<App api={api} />);
    await waitFor(() => expect(spy).toHaveBeenCalled());
    act(() => api.push({ games: [mockGame({ displayTitle: 'Neu' })] }));
    await screen.findByText('Neu', { selector: 'strong' });
    await act(async () => resolveOld([]));
    expect(screen.getByText('Neu', { selector: 'strong' })).toBeTruthy();
  });

  it('offers a retry when loading fails', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const api = createMockApi();
    vi.spyOn(api, 'libraryList').mockRejectedValueOnce(new Error('boom'));
    renderLibrary(<App api={api} />);
    fireEvent.click(await screen.findByRole('button', { name: 'Erneut versuchen' }));
    expect(await screen.findAllByRole('listitem')).toHaveLength(2);
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it.each([
    ['BACKUP_FAILED', /keine Sicherung anlegen/],
    ['DB_NEWER_VERSION', /von einer neueren ICHI-Version/],
    ['DISK_ON_FIRE', /nur lesen\. Änderungen werden nicht gespeichert \(DISK_ON_FIRE\)/],
  ])('shows the read-only banner above error banners: %s', async (reason, text) => {
    // the cast lets the test send a reason the contract does not know yet
    const app = { dbReadOnly: true, dbReadOnlyReason: reason as 'BACKUP_FAILED' };
    renderLibrary(<App api={createMockApi({ app, adapters: [failedScan] })} />);
    await screen.findByText(/zuletzt bekannten Spiele/);
    const [readOnly, adapterError] = screen.getAllByRole('status');
    expect(readOnly.textContent).toContain('Nur-Lese-Modus');
    expect(readOnly.textContent).toMatch(text);
    expect(readOnly.querySelector('button')).toBeNull();
    expect(adapterError.textContent).toContain('Steam-Bibliotheksliste fehlt');
  });

  it('does not keep loading in read-only mode without a stored status', async () => {
    const api = createMockApi({
      games: [],
      adapters: [mockStatus({ state: 'error', errorCode: 'ADAPTER_UNAVAILABLE', lastSuccessAt: null })],
      app: { dbReadOnly: true, dbReadOnlyReason: 'DB_NEWER_VERSION' },
    });
    renderLibrary(<App api={api} />);
    expect(await screen.findByRole('heading', { name: 'Spiele konnten nicht eingelesen werden' })).toBeTruthy();
    expect(screen.getByText('Steam ist nicht verfügbar.')).toBeTruthy();
    expect(await screen.findByText('Nur-Lese-Modus')).toBeTruthy();
    expect(screen.queryByText(/wird geladen|eingelesen …/)).toBeNull();
  });
});

describe('hub features', () => {
  it('opens the statistics page and finds a game with Ctrl+K', async () => {
    const games = [mockGame({ displayTitle: 'Alpha', playtimeMinutes: 90 }), mockGame({ gameId: 'b', displayTitle: 'Beta' })];
    renderLibrary(<App api={createMockApi({ games })} />);
    await screen.findAllByRole('listitem');
    fireEvent.click(screen.getByRole('button', { name: 'Statistik' }));
    expect(await screen.findByRole('heading', { name: 'Statistik' })).toBeTruthy();
    expect(screen.getAllByText('1 h 30 min').length).toBeGreaterThan(0);
    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    const input = await screen.findByRole('combobox');
    fireEvent.change(input, { target: { value: 'bet' } });
    fireEvent.keyDown(input, { key: 'Enter' });
    expect(await screen.findByRole('heading', { name: 'Beta' })).toBeTruthy();
    expect(screen.queryByRole('combobox')).toBeNull();
  });
});
