import { render, act, cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(cleanup);

const navigation = () => within(screen.getByRole('navigation', { name: /Hauptnavigation|Main navigation/ }));
const openSettings = () => fireEvent.click(navigation().getByRole('button', { name: /Einstellungen|Settings/ }));
const openLibrarySettings = () => fireEvent.click(within(screen.getByRole('navigation', { name: /Einstellungskategorien|Settings categories/ })).getByRole('button', { name: /Bibliothek|Library/ }));

it('saves the language via IPC, applies it immediately, and reloads it on mount', async () => {
  const api = createMockApi();
  const first = renderLibrary(<App api={api} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  openSettings();
  const language = screen.getByRole('combobox', { name: 'Sprache' });
  await waitFor(() => expect(language.matches(':disabled')).toBe(false));
  fireEvent.change(language, { target: { value: 'en' } });
  await screen.findByRole('heading', { name: 'Settings' });
  expect(document.documentElement.lang).toBe('en');
  expect(api.calls).toEqual([['settingsSet', { ...defaultPreferences, language: 'en' }]]);
  first.unmount();
  renderLibrary(<App api={api} />);
  await screen.findByRole('heading', { name: 'Library' });
  expect(await screen.findByRole('list', { name: 'All games' })).toBeTruthy();
});

it('shares the persisted library view, sort, display and filters in desktop and fullscreen', async () => {
  const favoriteAlpha = mockGame({ gameId: 'old', favorite: true, displayTitle: 'Alpha', lastPlayedAt: '2026-11-02T12:00:00Z' });
  const favoriteBeta = mockGame({ gameId: 'new', favorite: true, displayTitle: 'Beta', hidden: true, lastPlayedAt: '2026-12-01T12:00:00Z' });
  const api = createMockApi({
    settings: { preferences: { ...defaultPreferences, libraryView: 'list', librarySort: 'lastPlayed', favoritesOnly: true, showHidden: true, coverSize: 'compact' }, version: '0.1.0', fullscreen: false },
    games: [favoriteAlpha, favoriteBeta, mockGame({ gameId: 'other', displayTitle: 'Gamma' })],
  });
  renderLibrary(<App api={api} />);
  const assertList = async () => {
    const list = await screen.findByRole('list', { name: 'Alle Spiele' });
    expect(list.classList.contains('game-list')).toBe(true);
    expect(Boolean(list.closest('.compact-covers'))).toBe(true);
    expect(within(list).getAllByRole('listitem').map(item => item.querySelector('strong')?.textContent)).toEqual(['Beta', 'Alpha']);
  };
  await assertList();
  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  fireEvent.click(navigation().getByRole('button', { name: 'Bibliothek' }));
  await assertList();
});

it('applies the Weiterspielen limit on both surfaces and lets users hide the shelf', async () => {
  const api = createMockApi({
    settings: { preferences: { ...defaultPreferences, continuePlayingLimit: 1 }, version: '0.1.0', fullscreen: false },
    games: [mockGame({ lastPlayedAt: '2026-11-02T12:00:00Z' }), mockGame({ gameId: 'new', lastPlayedAt: '2026-12-01T12:00:00Z' })],
  });
  render(<App api={api} />);
  expect(within(await screen.findByRole('region', { name: 'Weiterspielen' })).getAllByRole('listitem')).toHaveLength(1);
  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  expect(within(screen.getByRole('region', { name: 'Weiterspielen' })).getAllByRole('listitem')).toHaveLength(1);
  openSettings();
  openLibrarySettings();
  fireEvent.click(screen.getByRole('switch', { name: '„Weiterspielen“ anzeigen' }));
  await waitFor(async () => expect((await api.settingsGet()).preferences.continuePlaying).toBe(false));
  fireEvent.click(navigation().getByRole('button', { name: 'Home' }));
  expect(screen.queryByRole('region', { name: 'Weiterspielen' })).toBeNull();
});

it('tracks the actual startup window mode and native exit from fullscreen', async () => {
  const api = createMockApi({settings: { preferences: { ...defaultPreferences, startupMode: 'fullscreen' }, version: '0.1.0', fullscreen: true }});
  const setMode = vi.spyOn(api, 'windowSetFullscreen');
  renderLibrary(<App api={api} />);
  await screen.findByRole('heading', { name: 'Home' });
  expect(setMode).not.toHaveBeenCalled();
  await act(() => api.windowSetFullscreen(false));
  expect(screen.getByRole('heading', { name: 'Bibliothek' })).toBeTruthy();
});

it('keeps the previous setting and shows a storage error if saving fails', async () => {
  const api = createMockApi();
  vi.spyOn(api, 'settingsSet').mockRejectedValue({ code: 'INTERNAL' });
  renderLibrary(<App api={api} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  openSettings();
  const language = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Sprache' });
  await waitFor(() => expect(language.matches(':disabled')).toBe(false));
  fireEvent.change(language, { target: { value: 'en' } });
  expect((await screen.findByRole('alert')).textContent).toContain('konnte nicht gespeichert werden');
  expect(language.value).toBe('de');
  expect(screen.getByText('Version 0.1.0')).toBeTruthy();
});
