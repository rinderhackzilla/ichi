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
  const language = screen.getByRole('combobox', { name: 'Sprache der Oberfläche' });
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

it('shares sort and filters between monitor and TV, while the TV keeps its own large cover grid', async () => {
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
  // Joe, 2026-12-15: monitor and TV may differ. Same games in the same order, but always the large grid on the TV.
  const grid = await screen.findByRole('list', { name: 'Alle Spiele' });
  expect(grid.classList.contains('game-list')).toBe(false);
  expect(grid.closest('.compact-covers')).toBeNull();
  expect(within(grid).getAllByRole('listitem').map(item => item.querySelector('.title, strong')?.textContent)).toEqual(['Beta', 'Alpha']);
  expect(within(screen.getByRole('group', { name: 'Ansicht' })).getByRole('button', { name: /Favoriten/ }).getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByRole('searchbox', { name: 'Bibliothek durchsuchen' })).toBeTruthy();
});

it('applies the Weiterspielen limit on both surfaces and lets users hide the shelf', async () => {
  const api = createMockApi({
    settings: { preferences: { ...defaultPreferences, continuePlayingLimit: 1 }, version: '0.1.0', fullscreen: false },
    games: [mockGame({ lastPlayedAt: '2026-11-02T12:00:00Z' }), mockGame({ gameId: 'new', lastPlayedAt: '2026-12-01T12:00:00Z' })],
  });
  render(<App api={api} />);
  expect(within(await screen.findByRole('region', { name: 'Zuletzt gespielt' })).getAllByRole('listitem')).toHaveLength(1);
  fireEvent.click(screen.getByRole('button', { name: 'Fullscreen' }));
  await screen.findByRole('heading', { name: 'Home' });
  // Big Picture: the recent games lead the installed row; the row says so in its title.
  expect(screen.getByRole('region', { name: 'Weiterspielen & installiert' })).toBeTruthy();
  openSettings();
  openLibrarySettings();
  fireEvent.click(screen.getByRole('switch', { name: '„Zuletzt gespielt“ anzeigen' }));
  await waitFor(async () => expect((await api.settingsGet()).preferences.continuePlaying).toBe(false));
  fireEvent.click(navigation().getByRole('button', { name: 'Home' }));
  expect(await screen.findByRole('region', { name: 'Installiert' })).toBeTruthy();
  expect(screen.queryByRole('region', { name: 'Weiterspielen & installiert' })).toBeNull();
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
  const language = screen.getByRole<HTMLSelectElement>('combobox', { name: 'Sprache der Oberfläche' });
  await waitFor(() => expect(language.matches(':disabled')).toBe(false));
  fireEvent.change(language, { target: { value: 'en' } });
  expect((await screen.findByRole('alert')).textContent).toContain('konnte nicht gespeichert werden');
  expect(language.value).toBe('de');
  expect(screen.getByText('Version 0.1.0')).toBeTruthy();
});

const openCategory = (name: RegExp) => fireEvent.click(within(screen.getByRole('navigation', { name: /Einstellungskategorien|Settings categories/ })).getByRole('button', { name }));

it('groups the settings and hides Discover when the Store is switched off', async () => {
  const api = createMockApi();
  renderLibrary(<App api={api} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  expect(navigation().getByRole('button', { name: 'Shop' })).toBeTruthy();
  openSettings();
  expect(screen.getByRole('region', { name: 'Start und Fenster' })).toBeTruthy();
  openCategory(/^Module$/);
  const store = screen.getByRole('switch', { name: /Steam Store in Entdecken/ });
  await waitFor(() => expect(store.matches(':disabled')).toBe(false));
  fireEvent.click(store);
  await waitFor(() => expect(navigation().queryByRole('button', { name: 'Shop' })).toBeNull());
  expect(api.calls.at(-1)).toEqual(['settingsSet', { ...defaultPreferences, showStore: false }]);
});

it('applies text size and reduced motion to the document', async () => {
  const api = createMockApi({ settings: { preferences: { ...defaultPreferences, textScale: 'larger', reduceMotion: true }, version: '0.1.0', fullscreen: false } });
  renderLibrary(<App api={api} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  await waitFor(() => expect(document.documentElement.dataset.scale).toBe('larger'));
  expect(document.documentElement.dataset.motion).toBe('reduced');
  expect(document.documentElement.style.getPropertyValue('--window-height')).toMatch(/px$/);
});

it('opens the keyboard and controller overview with ?', async () => {
  const api = createMockApi();
  renderLibrary(<App api={api} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  fireEvent.keyDown(window, { key: '?' });
  expect(await screen.findByRole('heading', { name: 'Steuerung' })).toBeTruthy();
  expect(screen.getByText('Schnellsuche: Spiele und Befehle')).toBeTruthy();
});

it('opens the desktop mode on the library when that is the chosen first page', async () => {
  const api = createMockApi({ settings: { preferences: { ...defaultPreferences, startView: 'library' }, version: '0.1.0', fullscreen: false } });
  renderLibrary(<App api={api} />);
  expect(await screen.findByRole('list', { name: 'Alle Spiele' })).toBeTruthy();
  expect(navigation().getByRole('button', { name: /Bibliothek/ }).getAttribute('aria-current')).toBe('page');
  expect(navigation().getByRole('button', { name: 'Home' }).getAttribute('aria-current')).toBeNull();
});

it('shows everyday settings first and folds rarely changed ones', async () => {
  renderLibrary(<App api={createMockApi()} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  openSettings();
  openCategory(/^Module$/);
  const more = screen.getByText('Weitere Module', { selector: 'summary' }).closest('details')!;
  expect(more.open).toBe(false);
  expect(within(more).getByRole('switch', { name: /Marktdaten laden/ })).toBeTruthy();
  expect(screen.getByRole('switch', { name: /Steam Store in Entdecken/ }).closest('details')).toBeNull();
  openCategory(/Darstellung/);
  const effects = screen.getByText('Effekte und Stil-Patches', { selector: 'summary' }).closest('details')!;
  expect(within(effects).getByRole('combobox', { name: 'Ecken' })).toBeTruthy();
  expect(screen.getByRole('combobox', { name: 'Farbschema' }).closest('details')).toBeNull();
});

it('has no friends page or friends settings', async () => {
  renderLibrary(<App api={createMockApi()} />);
  await screen.findByText('Beispielspiel', { selector: 'strong' });
  expect(navigation().queryByRole('button', { name: /Freunde/ })).toBeNull();
  openSettings();
  openCategory(/^Module$/);
  expect(screen.queryByRole('region', { name: 'Freunde' })).toBeNull();
});
