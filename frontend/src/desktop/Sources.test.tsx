import { act, cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createMockApi, mockGame, mockOtherSource, mockSource, mockStatus } from '../shared/ipc/mock';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const suggestedSteam = mockOtherSource('steam', { suggested: true, detectedRoot: 'D:/Steam' });
const purchase = mockGame({ gameId: 'purchase', displayTitle: 'Gekauftes Spiel', status: 'notInstalled', playtimeMinutes: 0, playtimeSource: 'platform', playtimePlatform: 'steam' });
const openSources = () => fireEvent.click(screen.getByRole('button', { name: /^Quellen/ }));
const group = (name: string) => within(screen.getByRole('region', { name }));

describe('onboarding and sources', () => {
  it('uses the same independent Steam controls in fullscreen without starting a sync', async () => {
    const api = createMockApi({ sources: [mockSource()] });
    renderLibrary(<App api={api} />);
    fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
    await screen.findByRole('heading', { name: 'Home' });
    openSources();
    const steam = within(screen.getByRole('group', { name: 'Steam-Konto' }));
    const local = screen.getByRole('switch', { name: 'Installierte Spiele erkennen: Steam' });
    expect(api.calls).toEqual([]);
    const key = steam.getByLabelText('Steam-API-Key');
    fireEvent.change(key, { target: { value: 'synthetic-key' } });
    fireEvent.click(steam.getByRole('button', { name: 'API-Key speichern' }));
    const login = steam.getByRole('button', { name: 'Mit Steam anmelden' });
    await waitFor(() => expect((login as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(login);
    const enabled = await steam.findByRole('switch');
    expect((local as HTMLInputElement).checked).toBe(true);
    expect((enabled as HTMLInputElement).checked).toBe(false);
    expect((steam.getByRole('button', { name: 'Jetzt synchronisieren' }) as HTMLButtonElement).disabled).toBe(true);
    expect((key as HTMLInputElement).value).toBe('');
    expect(api.calls).toEqual([['accountSetApiKey', 'steam'], ['accountConnect', 'steam']]);
  });

  it('adds an Epic account without a launcher, authenticates without a key and can sync', async () => {
    const api = createMockApi({ sources: [mockOtherSource('epic')], games: [] });
    renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    openSources();
    fireEvent.click(screen.getByRole('button', { name: 'Nur Epic-Konto hinzufügen' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Mit Epic Games anmelden' }));
    const sync = await screen.findByRole('button', { name: 'Jetzt synchronisieren' });
    expect((sync as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(await screen.findByRole('switch', { name: 'Epic-Konto für die Synchronisierung aktivieren' }));
    await waitFor(() => expect((sync as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(sync);
    await waitFor(() => expect(api.calls).toEqual([
      ['sourceAdd', 'epic', 'accountOnly', null],
      ['accountConnect', 'epic'],
      ['sourceSetEnabled', 'epic', 'account', true],
      ['accountSync', 'epic'],
    ]));
    expect(screen.queryByRole('textbox')).toBeNull();
  });

  it('adds a GOG account on its own, signs in without a key and syncs (#23)', async () => {
    const api = createMockApi({ sources: [mockOtherSource('gog')], games: [] });
    renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    openSources();
    fireEvent.click(screen.getByRole('button', { name: 'Nur GOG-Konto hinzufügen' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Mit GOG anmelden' }));
    const account = within(await screen.findByRole('group', { name: 'GOG-Konto' }));
    // No label: the GOG profile name or e-mail is never shown.
    expect(account.getByRole('status').textContent).toMatch(/^GOG-Konto verbunden(?! ·)/);
    fireEvent.click(await account.findByRole('switch', { name: 'GOG-Konto für die Synchronisierung aktivieren' }));
    const sync = account.getByRole('button', { name: 'Jetzt synchronisieren' });
    await waitFor(() => expect((sync as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(sync);
    await waitFor(() => expect(api.calls).toEqual([
      ['sourceAdd', 'gog', 'accountOnly', null],
      ['accountConnect', 'gog'],
      ['sourceSetEnabled', 'gog', 'account', true],
      ['accountSync', 'gog'],
    ]));
    expect(screen.queryByRole('textbox')).toBeNull();
  });

  it('lets a new installation skip onboarding without a detected launcher (AK-SM1)', async () => {
    const api = createMockApi({
      games: [], adapters: [mockStatus({ state: 'not_installed' })],
      sources: [mockOtherSource('steam')], onboardingDone: false,
    });
    const first = renderLibrary(<App api={api} />);
    const next = await screen.findByRole('button', { name: 'Weiter zur Bibliothek' });
    expect(document.activeElement).toBe(next);
    expect(screen.queryByText(/nicht gefunden|Auf diesem PC gefunden/)).toBeNull();
    expect(screen.queryByRole('img', { name: /Achtung/ })).toBeNull();
    fireEvent.click(next);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    expect(api.calls).toEqual([['onboardingComplete']]);
    first.unmount();
    renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    openSources();
    expect(group('Weitere Plattformen').getByText('Steam')).toBeTruthy();
    expect(screen.queryByText('Epic Games')).toBeNull();
  });

  it('adds a detected platform only after its own confirmation (AK-SM2)', async () => {
    const api = createMockApi({ sources: [suggestedSteam], onboardingDone: false });
    renderLibrary(<App api={api} />);
    const add = await screen.findByRole('button', { name: 'Hinzufügen: Steam' });
    expect(document.activeElement).toBe(add);
    expect(api.calls).toEqual([]);
    fireEvent.click(add);
    await screen.findByText('hinzugefügt · 2 Spiele');
    expect(await screen.findAllByText('Steam hinzugefügt · 2 Spiele')).toHaveLength(1);
    expect(api.calls).toEqual([['sourceAdd', 'steam', 'local', null]]);
    fireEvent.click(screen.getByRole('button', { name: 'Weiter zur Bibliothek' }));
    expect(await screen.findByText('Beispielspiel', { selector: 'strong' })).toBeTruthy();
  });

  it('moves a dismissed suggestion to other platforms until restart (AK-SM3)', async () => {
    const api = createMockApi({ sources: [suggestedSteam] });
    const first = renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    openSources();
    fireEvent.click(group('Auf diesem PC gefunden').getByRole('button', { name: 'Nicht jetzt' }));
    expect(group('Weitere Plattformen').getByText('Steam')).toBeTruthy();
    expect(api.calls).toEqual([]);
    first.unmount();
    renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    openSources();
    expect(group('Auf diesem PC gefunden').getByText('Steam')).toBeTruthy();
  });

  it('ignores a cancelled folder picker, shows invalid paths inline, and forwards a valid reference (AK-SM4)', async () => {
    const api = createMockApi({ sources: [mockOtherSource('steam')] });
    renderLibrary(<App api={api} />);
    await screen.findByRole('heading', { name: 'Noch keine Spiele' });
    openSources();
    const add = screen.getByRole('button', { name: 'Hinzufügen … Steam' });
    await act(async () => fireEvent.click(add));
    expect(screen.queryByRole('alert')).toBeNull();
    act(() => api.push({ pick: { displayPath: 'D:/Games', pickRef: 'invalid', valid: false } }));
    fireEvent.click(add);
    expect((await screen.findByRole('alert')).textContent).toContain('In diesem Ordner wurde Steam nicht gefunden.');
    await waitFor(() => expect((add as HTMLButtonElement).disabled).toBe(false));
    expect(api.calls.every(([command]) => command === 'sourcePickFolder')).toBe(true);
    act(() => api.push({ pick: { displayPath: 'D:/Steam', pickRef: 'valid-folder', valid: true } }));
    fireEvent.click(add);
    expect(await groupAfter('Hinzugefügt', 'Ordner: D:/Steam · von dir gewählt')).toBeTruthy();
    expect(api.calls.at(-1)).toEqual(['sourceAdd', 'steam', 'local', 'valid-folder']);
  });

  it('rescans, disables, restores, removes and re-adds without discarding library data (AK-SM5/6/7)', async () => {
    const api = createMockApi({ games: [purchase], sources: [mockSource()] });
    renderLibrary(<App api={api} />);
    await screen.findByText('Gekauftes Spiel', { selector: 'strong' });
    expect(screen.queryByText('Willkommen bei ICHI')).toBeNull();
    openSources();
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Erneut einlesen' })));
    expect(api.calls.at(-1)).toEqual(['sourceRescan', 'steam']);
    fireEvent.click(screen.getByRole('switch'));
    const undo = await screen.findByRole('button', { name: 'Rückgängig' });
    expect(await api.libraryList()).toEqual([]);
    fireEvent.click(undo);
    await waitFor(async () => expect(await api.libraryList()).toEqual([purchase]));
    const more = screen.getByRole('button', { name: 'Weitere Aktionen für Steam' });
    await waitFor(() => expect((more as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(more);
    fireEvent.click(screen.getByRole('menuitem', { name: 'Entfernen …' }));
    const dialog = screen.getByRole('dialog', { name: 'Steam entfernen?' });
    expect(document.activeElement).toBe(within(dialog).getByRole('button', { name: 'Abbrechen' }));
    expect(dialog.textContent).toContain('Spielzeit und Artwork bleiben erhalten');
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    expect(screen.queryByRole('dialog')).toBeNull();
    fireEvent.click(more);
    fireEvent.click(screen.getByRole('menuitem', { name: 'Entfernen …' }));
    fireEvent.click(screen.getByRole('button', { name: 'Entfernen' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Hinzufügen: Steam' }));
    await waitFor(async () => expect(await api.libraryList()).toEqual([purchase]));
  });

  it('configures the root and can switch back to the detected folder', async () => {
    const api = createMockApi({ pick: { valid: true, displayPath: 'E:/Steam', pickRef: 'other-folder' } });
    renderLibrary(<App api={api} />);
    await screen.findByText('Beispielspiel', { selector: 'strong' });
    openSources();
    const more = screen.getByRole('button', { name: 'Weitere Aktionen für Steam' });
    fireEvent.click(more);
    fireEvent.click(screen.getByRole('menuitem', { name: 'Ordner ändern …' }));
    await screen.findByText('Ordner: E:/Steam · von dir gewählt');
    await waitFor(() => expect((more as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(more);
    fireEvent.click(screen.getByRole('menuitem', { name: 'Erkannten Ordner verwenden' }));
    await screen.findByText('Ordner: D:/Steam · automatisch erkannt');
    expect(api.calls.at(-1)).toEqual(['sourceSetRoot', 'steam', null]);
  });

  it('shows paths but protects source settings in read-only mode', async () => {
    const api = createMockApi({ app: { dbReadOnly: true, dbReadOnlyReason: 'DB_NEWER_VERSION' } });
    renderLibrary(<App api={api} />);
    await screen.findByText('Nur-Lese-Modus');
    openSources();
    expect(await screen.findByText('Ordner: D:/Steam · automatisch erkannt')).toBeTruthy();
    expect((screen.getByRole('switch') as HTMLInputElement).disabled).toBe(true);
    expect((screen.getByRole('button', { name: 'Erneut einlesen' }) as HTMLButtonElement).disabled).toBe(true);
    expect(api.calls).toEqual([]);
  });

  it('keeps uninstalled games in the library, displays platform zero, and filters on request', async () => {
    renderLibrary(<App api={createMockApi({ games: [purchase] })} />);
    fireEvent.click(await screen.findByRole('button', { name: /Gekauftes Spiel/ }));
    expect(screen.getByText('0 Min · laut Steam')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Spielen' })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Zurück' }));
    fireEvent.click(screen.getByRole('checkbox', { name: 'Installiert' }));
    expect(screen.queryByText('Gekauftes Spiel')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Filter zurücksetzen' }));
    expect(screen.getByRole('button', { name: /Gekauftes Spiel/ })).toBeTruthy();
  });
});

async function groupAfter(name: string, text: string) {
  return within(await screen.findByRole('region', { name })).findByText(text);
}
