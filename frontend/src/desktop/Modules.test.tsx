import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { playWith, setAudioContextForTests, soundForKey } from '../shared/sounds';
import { App } from './App';
import { giveawayTitle, groupGiveaways } from './Modules';
import { renderLibrary } from './testUtils';

afterEach(() => {
  cleanup();
  setAudioContextForTests(undefined);
});

const played = (gameId: string, displayTitle: string) => mockGame({ gameId, displayTitle, lastPlayedAt: '2026-12-10T12:00:00Z' });
const giveaway = { id: 42, title: 'Gratis Abenteuer', worth: '$19.99', stores: ['Epic Games Store'], endsAt: '2026-12-24T23:59:00Z' };

it('lists free games in the Shop with the GamerPower credit and opens an offer', async () => {
  const api = createMockApi({ games: [played('a', 'Alpha')], freeGames: { enabled: true, items: [giveaway] },
    settings: { preferences: { ...defaultPreferences, freeGames: true }, version: '0.1.0', fullscreen: false } });
  render(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Shop' }));
  const section = within(await screen.findByRole('region', { name: 'Gerade gratis' }));
  // Grouped by store, each store a plain list (no scrolling card rail; Joe, 2026-12-16).
  const epic = section.getByRole('heading', { name: /Epic/ });
  expect(epic.closest('[data-platform]')?.getAttribute('data-platform')).toBe('epic');
  expect(epic.closest('section')?.querySelector('ul.free-list')).toBeTruthy();
  expect(epic.closest('section')?.querySelector('.rail-arrow, .free-game-price')).toBeNull();
  expect(section.getByText('$19.99').tagName).toBe('S');
  expect(section.getByText(/GamerPower\.com/)).toBeTruthy();
  fireEvent.click(section.getByRole('button', { name: /Gratis Abenteuer/ }));
  expect(api.calls.at(-1)).toEqual(['openFreeGame', 42]);
});

it('hides free games and the Store parts of Start when their modules are off', async () => {
  const preferences = { ...defaultPreferences, freeGames: false, showStore: false };
  const api = createMockApi({
    games: [played('a', 'Alpha')], freeGames: { enabled: true, items: [giveaway] },
    settings: { preferences, version: '0.1.0', fullscreen: false },
  });
  const freeGames = vi.spyOn(api.modules, 'freeGames');
  const featured = vi.spyOn(api.store, 'featured');
  render(<App api={api} />);
  await screen.findByRole('region', { name: 'Weiterspielen' });
  expect(screen.queryByRole('region', { name: 'Gerade gratis' })).toBeNull();
  expect(screen.queryByRole('region', { name: 'Steam Store' })).toBeNull();
  expect(freeGames).not.toHaveBeenCalled();
  expect(featured).not.toHaveBeenCalled();
});

it('puts a game into a new collection, shows it as a shelf on Start and filters the library by it', async () => {
  const api = createMockApi({ games: [played('a', 'Alpha'), played('b', 'Beta')] });
  renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: /Alpha/ }));
  fireEvent.click(await screen.findByText('Sammlungen'));
  fireEvent.change(screen.getByRole('textbox', { name: 'Neue Sammlung' }), { target: { value: 'Koop' } });
  fireEvent.click(screen.getByRole('button', { name: 'Anlegen' }));
  await waitFor(() => expect((screen.getByRole('checkbox', { name: 'Koop' }) as HTMLInputElement).checked).toBe(true));
  expect(api.calls.slice(-2)).toEqual([['createCollection', 'Koop'], ['setCollectionGame', 'col-1', 'a', true]]);

  // A taken name is refused next to the field.
  fireEvent.change(screen.getByRole('textbox', { name: 'Neue Sammlung' }), { target: { value: 'koop' } });
  fireEvent.click(screen.getByRole('button', { name: 'Anlegen' }));
  expect(await screen.findByText('Eine Sammlung mit diesem Namen gibt es schon.')).toBeTruthy();

  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  // Collections are views of the library, listed in its side column under "Sammlungen".
  fireEvent.click(within(await screen.findByRole('group', { name: 'Sammlungen' })).getByRole('button', { name: 'Koop' }));
  await waitFor(() => expect(screen.queryByRole('button', { name: /Beta/ })).toBeNull());
  expect(screen.getByRole('button', { name: /Alpha/ })).toBeTruthy();

  fireEvent.click(screen.getByRole('button', { name: 'Home' }));
  const shelf = within(await screen.findByRole('region', { name: 'Koop' }));
  expect(shelf.getByRole('button', { name: /Alpha/ })).toBeTruthy();
  expect(shelf.queryByRole('button', { name: /Beta/ })).toBeNull();
});

it('groups the modules in settings and renames and deletes collections there', async () => {
  const api = createMockApi({ games: [played('a', 'Alpha')], collections: [{ id: 'c1', name: 'Koop', gameIds: ['a'] }] });
  render(<App api={api} />);
  await screen.findByRole('region', { name: 'Weiterspielen' });
  fireEvent.click(screen.getByRole('button', { name: 'Einstellungen' }));
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Einstellungskategorien' })).getByRole('button', { name: 'Module' }));
  for (const name of ['Marktdaten', 'Gratis-Spiele', 'Sammlungen', 'Spielvorschläge', 'Klänge im Vollbild', 'Store']) {
    expect(screen.getByRole('region', { name })).toBeTruthy();
  }
  const suggest = screen.getByRole('combobox', { name: 'Vorschlagsart' });
  await waitFor(() => expect(suggest.matches(':disabled')).toBe(false));
  fireEvent.change(suggest, { target: { value: 'backlog' } });
  await waitFor(() => expect(api.calls.at(-1)).toEqual(['settingsSet', { ...defaultPreferences, suggestMode: 'backlog' }]));

  const manager = within(screen.getByRole('region', { name: 'Sammlungen verwalten' }));
  fireEvent.change(manager.getByRole('textbox', { name: 'Name von Koop' }), { target: { value: 'Koop-Abende' } });
  fireEvent.click(manager.getByRole('button', { name: 'Umbenennen' }));
  await waitFor(() => expect(api.calls).toContainEqual(['renameCollection', 'c1', 'Koop-Abende']));
  fireEvent.click(await manager.findByRole('button', { name: 'Koop-Abende löschen' }));
  await waitFor(() => expect(api.calls.at(-1)).toEqual(['deleteCollection', 'c1']));
  expect(await manager.findByText('Noch keine Sammlungen.')).toBeTruthy();
});

it('offers the CSS Loader style themes and patches and applies them to the document', async () => {
  const preferences = { ...defaultPreferences, theme: 'rosePine' as const, corners: 'round' as const, coverGlow: true };
  render(<App api={createMockApi({ settings: { preferences, version: '0.1.0', fullscreen: false } })} />);
  await waitFor(() => expect(document.documentElement.dataset.theme).toBe('rosePine'));
  expect(document.documentElement.dataset.corners).toBe('round');
  expect(document.documentElement.dataset.glow).toBe('on');
  fireEvent.click(screen.getByRole('button', { name: 'Einstellungen' }));
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Einstellungskategorien' })).getByRole('button', { name: 'Darstellung' }));
  const theme = screen.getByRole('combobox', { name: 'Farbschema' });
  expect(within(theme).getByRole('option', { name: 'Catppuccin Mocha' })).toBeTruthy();
  expect(screen.getByRole('combobox', { name: 'Ecken' })).toBeTruthy();
});

it('synthesises short interface sounds and stays silent without audio', () => {
  expect(soundForKey('Enter')).toBe('select');
  expect(soundForKey('Escape')).toBe('back');
  expect(soundForKey('a')).toBeNull();
  setAudioContextForTests(null);
  expect(() => playWith('builtin:ichi', 'move', 60)).not.toThrow();

  const param = () => ({ setValueAtTime: vi.fn(), linearRampToValueAtTime: vi.fn() });
  const oscillator = { type: '', frequency: param(), connect: vi.fn((node: unknown) => node), start: vi.fn(), stop: vi.fn() };
  const gain = { gain: param(), connect: vi.fn() };
  const audio = { currentTime: 1, destination: {}, state: 'running', resume: vi.fn(), createOscillator: () => oscillator, createGain: () => gain };
  setAudioContextForTests(audio as never);
  playWith('builtin:ichi', 'select', 60);
  expect(oscillator.frequency.setValueAtTime).toHaveBeenCalledWith(660, 1);
  expect(oscillator.frequency.linearRampToValueAtTime).toHaveBeenCalledWith(990, expect.closeTo(1.09, 5));
  expect(gain.connect).toHaveBeenCalledWith(audio.destination);
  expect(oscillator.stop).toHaveBeenCalled();
});

it('groups giveaways by their first known store, once each, and cleans the titles', () => {
  const offer = (id: number, title: string, stores: string[]) => ({ id, title, worth: null, stores, endsAt: null });
  const groups = groupGiveaways([
    offer(1, 'Alpha (Epic Games) Giveaway', ['Epic Games Store']),
    offer(2, 'Beta (Steam)', ['Steam', 'Epic Games Store']),
    offer(3, 'Gamma', ['itch.io']),
    offer(4, 'Delta', ['GOG']),
  ]);
  expect(groups.map(group => [group.platform, group.items.map(item => item.id)])).toEqual([
    ['steam', [2]], ['epic', [1]], ['gog', [4]], [null, [3]],
  ]);
  expect(giveawayTitle('Alpha (Epic Games) Giveaway')).toBe('Alpha');
  expect(giveawayTitle('Beta (Steam)')).toBe('Beta');
});
