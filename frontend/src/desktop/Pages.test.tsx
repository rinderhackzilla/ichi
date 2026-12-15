// ADR-0022: sound packs and modular pages.
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { playWith, setAudioContextForTests, soundUrl } from '../shared/sounds';
import { App } from './App';

afterEach(() => {
  cleanup();
  setAudioContextForTests(undefined);
});

const played = (gameId: string, displayTitle: string, playtimeMinutes = 0) => mockGame({ gameId, displayTitle, playtimeMinutes, lastPlayedAt: '2026-12-10T12:00:00Z' });

const openSettings = (category: string) => {
  fireEvent.click(screen.getByRole('button', { name: 'Einstellungen' }));
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Einstellungskategorien' })).getByRole('button', { name: category }));
};

it('orders and hides sections of the start page from the settings', async () => {
  const api = createMockApi({ games: [played('a', 'Alpha')] });
  render(<App api={api} />);
  await screen.findByRole('region', { name: 'Weiterspielen' });
  openSettings('Seiten');
  const start = within(screen.getByRole('region', { name: 'Start im Desktop-Modus' }));
  const toggle = start.getByRole('switch', { name: 'Weiterspielen (großes Titelbild) anzeigen' });
  await waitFor(() => expect(toggle.matches(':disabled')).toBe(false));
  fireEvent.click(toggle);
  await waitFor(() => expect(api.calls.at(-1)?.[0]).toBe('settingsSet'));
  const saved = (api.calls.at(-1)?.[1] as typeof defaultPreferences).pageLayouts.start!;
  expect(saved[0]).toEqual({ id: 'hero', visible: false });

  const game = within(screen.getByRole('region', { name: 'Spielseite' }));
  await waitFor(() => expect(game.getByRole('button', { name: 'Spielverlauf nach oben' }).matches(':disabled')).toBe(false));
  fireEvent.click(game.getByRole('button', { name: 'Spielverlauf nach oben' }));
  await waitFor(() => expect((api.calls.at(-1)?.[1] as typeof defaultPreferences).pageLayouts.game!.slice(0, 2).map(s => s.id)).toEqual(['history', 'collections']));
  expect(screen.queryAllByText('Ausgeschaltet unter Module → Marktdaten.')).toHaveLength(1);

  // Without the hero, its game moves back into "Zuletzt gespielt" instead of disappearing from Start.
  fireEvent.click(screen.getByRole('button', { name: 'Start' }));
  expect(within(await screen.findByRole('region', { name: 'Zuletzt gespielt' })).getByRole('button', { name: /Alpha/ })).toBeTruthy();
  expect(screen.queryByRole('region', { name: 'Weiterspielen' })).toBeNull();
});

it('names the module switch when a section is off elsewhere', async () => {
  const preferences = { ...defaultPreferences, marketData: false };
  render(<App api={createMockApi({ games: [played('a', 'Alpha')], settings: { preferences, version: '0.1.0', fullscreen: false } })} />);
  await screen.findByRole('region', { name: 'Weiterspielen' });
  openSettings('Seiten');
  expect(within(screen.getByRole('region', { name: 'Spielseite' })).getByText('Ausgeschaltet unter Module → Marktdaten.')).toBeTruthy();
});

it('lists folder sound packs, saves the choice and opens the sound folder', async () => {
  const api = createMockApi({
    games: [played('a', 'Alpha')],
    soundPacks: { folder: 'C:\\ichi\\sounds', packs: [{ id: 'Deck Classic', name: 'Deck Classic', author: 'Valve-Fan', description: null, events: ['move', 'select', 'music'] }] },
  });
  render(<App api={api} />);
  await screen.findByRole('region', { name: 'Weiterspielen' });
  openSettings('Module');
  const sounds = within(screen.getByRole('region', { name: 'Klänge im Vollbild' }));
  const pack = await sounds.findByRole('option', { name: 'Deck Classic · Valve-Fan' });
  expect(sounds.getByText('C:\\ichi\\sounds')).toBeTruthy();
  const select = sounds.getByRole('combobox', { name: 'Soundpaket' });
  await waitFor(() => expect(select.matches(':disabled')).toBe(false));
  fireEvent.change(select, { target: { value: (pack as HTMLOptionElement).value } });
  await waitFor(() => expect(api.calls.at(-1)).toEqual(['settingsSet', { ...defaultPreferences, soundPack: 'Deck Classic' }]));
  expect(await sounds.findByText(/Enthält: Bewegen, Auswählen, Musik/)).toBeTruthy();
  fireEvent.click(sounds.getByRole('button', { name: 'Ordner öffnen' }));
  expect(api.calls.at(-1)).toEqual(['openSoundFolder']);
  fireEvent.click(sounds.getByRole('button', { name: 'Neu einlesen' }));
  await waitFor(() => expect(api.calls.at(-1)).toEqual(['soundPacks']));
});

it('addresses pack files through the sound scheme', () => {
  expect(soundUrl('Deck Classic', 'move')).toBe('http://ichi-sound.localhost/Deck%20Classic/move');
  expect(soundUrl('../x', 'music')).toBe('http://ichi-sound.localhost/..%2Fx/music');
});

it('plays the built-in tone for moments a folder pack lacks, at the chosen volume', () => {
  const param = () => ({ setValueAtTime: vi.fn(), linearRampToValueAtTime: vi.fn() });
  const oscillator = { type: '', frequency: param(), connect: vi.fn((node: unknown) => node), start: vi.fn(), stop: vi.fn() };
  const gain = { gain: param(), connect: vi.fn() };
  setAudioContextForTests({ currentTime: 0, destination: {}, state: 'running', resume: vi.fn(), createOscillator: () => oscillator, createGain: () => gain } as never);
  playWith('Deck Classic', 'launch', 30, ['move']);
  expect(oscillator.type).toBe('sine');
  expect(oscillator.frequency.setValueAtTime).toHaveBeenCalledWith(330, 0);
  expect(gain.gain.linearRampToValueAtTime).toHaveBeenCalledWith(expect.closeTo(0.0225, 5), expect.anything());
  playWith('builtin:retro', 'move', 60);
  expect(oscillator.type).toBe('square');
  oscillator.start.mockClear();
  playWith('builtin:ichi', 'move', 0);
  expect(oscillator.start).not.toHaveBeenCalled();
});
