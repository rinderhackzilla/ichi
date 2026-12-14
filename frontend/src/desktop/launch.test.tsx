import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { busyText, focusFailedText, formatDuration, launchErrorText } from '../shared/i18n';
import type { ErrorCode, GameDto } from '../shared/ipc/api';
import { createMockApi, mockGame, mockSource } from '../shared/ipc/mock';
import { App } from './App';
import { GameDetails } from './GameDetails';
import { primaryAction } from './useGameActions';
import { renderLibrary } from './testUtils';

let hasFocus: { mockReturnValue(value: boolean): unknown };
beforeEach(() => {
  hasFocus = vi.spyOn(document, 'hasFocus').mockReturnValue(true);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

const game = (over: Partial<GameDto> = {}) => mockGame({ displayTitle: 'Alpha', ...over });

async function setup(over: Partial<GameDto> = {}, extra: Parameters<typeof createMockApi>[0] = {}) {
  const api = createMockApi({ games: [game(over)], ...extra });
  const launch = vi.spyOn(api, 'gameLaunch');
  const focus = vi.spyOn(api, 'gameFocusWindow');
  renderLibrary(<App api={api} />);
  const grid = await screen.findByRole('list', { name: 'Alle Spiele' });
  const row = within(grid).getByRole('button', { name: /Alpha/ });
  return { api, launch, focus, row };
}
const select = async (row: HTMLElement) => {
  fireEvent.click(row);
  return screen.findByRole('region', { name: 'Alpha' });
};
const reject = (code: ErrorCode) => Promise.reject({ code, params: null });
const SINCE = '2026-12-09T13:20:00.000Z';
const clock = new Date(SINCE).toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });

describe('status display (AK-LS1..LS4, LS11)', () => {
  it('ready: Spielen is offered, with playtime fact', async () => {
    const { row } = await setup({ playtimeMinutes: 72, lastPlayedAt: '2026-03-12T21:40:00Z' });
    const details = within(await select(row));
    expect(details.getByRole('button', { name: 'Spielen' })).toBeTruthy();
    expect(details.getByText('1 h 12 min')).toBeTruthy();
    expect(details.getByText('Zuletzt gespielt')).toBeTruthy();
  });

  it('shows no invented values: null playtime explains itself, 0 reads "< 1 min" (M5)', async () => {
    const first = await setup({ playtimeMinutes: null });
    const details = within(await select(first.row));
    expect(details.getByText(/Noch keine erfasst/)).toBeTruthy();
    expect(details.queryByText('Zuletzt gespielt')).toBeNull();
    cleanup();
    const second = await setup({ playtimeMinutes: 0 });
    expect(within(await select(second.row)).getByText('< 1 min')).toBeTruthy();
  });

  it('launching: disabled "Startet …" with launcher wait line', async () => {
    const { row } = await setup({ status: 'launching' });
    const details = within(await select(row));
    expect((details.getByRole('button', { name: 'Startet …' }) as HTMLButtonElement).disabled).toBe(true);
    expect(details.getByText('Warte auf Steam …')).toBeTruthy();
    expect(row.textContent).toContain('Startet …');
  });

  it('launching for Epic names Epic Games', async () => {
    const { row } = await setup({ status: 'launching', platform: 'epic' });
    expect(within(await select(row)).getByText('Warte auf Epic Games …')).toBeTruthy();
  });

  it('GOG names its launcher GOG Galaxy: waiting and LAUNCHER_NOT_FOUND (S5)', async () => {
    const { api, row } = await setup({ status: 'launching', platform: 'gog' });
    const details = within(await select(row));
    expect(details.getByText('Warte auf GOG Galaxy …')).toBeTruthy();
    act(() => api.patchGame('mock-1', { status: 'error', errorCode: 'LAUNCHER_NOT_FOUND' }));
    expect(await details.findByText('GOG Galaxy wurde nicht gefunden. Ist er installiert?')).toBeTruthy();
    expect(details.getByRole('button', { name: /Erneut versuchen/ })).toBeTruthy();
  });

  it.each([
    ['ichi_launch', `Läuft seit ${clock} · 12 min`],
    ['detected', `Läuft · erkannt um ${clock} · 12 min`],
  ] as const)('running (%s): switch button and start time', async (origin, text) => {
    vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'], now: Date.parse(SINCE) + 12 * 60_000 });
    const { row } = await setup({ status: 'running', origin, runningSince: SINCE });
    const details = within(await select(row));
    expect(details.getByRole('button', { name: 'Zum Spiel wechseln' })).toBeTruthy();
    expect(details.getByText(text)).toBeTruthy();
    expect(row.textContent).toContain('Läuft');
  });

  it('running: the minute counter counts up once per minute and starts as "gerade gestartet"', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'], now: Date.parse(SINCE) + 10_000 });
    const { row } = await setup({ status: 'running', origin: 'ichi_launch', runningSince: SINCE });
    const details = within(await select(row));
    expect(details.getByText(`Läuft seit ${clock} · gerade gestartet`)).toBeTruthy();
    act(() => void vi.advanceTimersByTime(60_000));
    expect(details.getByText(`Läuft seit ${clock} · 1 min`)).toBeTruthy();
  });

  it('running detected without a minute: "gerade erkannt"', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'], now: Date.parse(SINCE) });
    const { row } = await setup({ status: 'running', origin: 'detected', runningSince: SINCE });
    expect(within(await select(row)).getByText(`Läuft · erkannt um ${clock} · gerade erkannt`)).toBeTruthy();
  });

  it('LAUNCH_TIMEOUT: retry is active at once, text without code, Details shows code and limit, recovers without action', async () => {
    const { api, row } = await setup({ status: 'error', errorCode: 'LAUNCH_TIMEOUT', errorParams: { timeoutSeconds: 90 } });
    const details = within(await select(row));
    const retry = details.getByRole('button', { name: /Erneut versuchen/ }) as HTMLButtonElement;
    expect(retry.disabled).toBe(false);
    expect(details.getByText('Kein Spielprozess gefunden. Steam arbeitet eventuell noch.')).toBeTruthy();
    expect(screen.queryByText(/LAUNCH_TIMEOUT/)).toBeNull();
    fireEvent.click(details.getByRole('button', { name: 'Details' }));
    expect(details.getByText('Fehlercode: LAUNCH_TIMEOUT · Zeitlimit: 90 s')).toBeTruthy();
    act(() => api.patchGame('mock-1', { status: 'running', origin: 'ichi_launch', runningSince: SINCE, errorCode: null, errorParams: null }));
    expect(await screen.findByRole('button', { name: 'Zum Spiel wechseln' })).toBeTruthy();
    expect(screen.queryByText(/Kein Spielprozess/)).toBeNull();
    expect(screen.queryByText(/Gespielt/)).toBeNull();
  });

  it.each([
    ['LAUNCHER_NOT_FOUND', 'Steam wurde nicht gefunden. Ist er installiert?'],
    ['URI_HANDLER_FAILED', 'Steam konnte nicht geöffnet werden.'],
    ['INTERNAL', 'Beim Start ist ein interner Fehler aufgetreten.'],
    ['NOT_FOUND', 'Installation nicht gefunden.'],
    ['SPAWN_FAILED', 'Das Spiel konnte nicht gestartet werden.'],
  ] as const)('error %s: catalog text without code (AK-LS4)', async (errorCode, text) => {
    const { row } = await setup({ status: 'error', errorCode });
    const details = within(await select(row));
    expect(details.getByText(text)).toBeTruthy();
    expect(details.queryByText(new RegExp(errorCode))).toBeNull();
    expect(details.getByRole('button', { name: /Erneut versuchen/ })).toBeTruthy();
  });

  it('unavailable: Spielen is focusable but inactive and does not launch', async () => {
    const { row, launch } = await setup({ status: 'unavailable' });
    const details = within(await select(row));
    const play = details.getByRole('button', { name: 'Spielen' });
    expect(play.getAttribute('aria-disabled')).toBe('true');
    fireEvent.click(play);
    expect(launch).not.toHaveBeenCalled();
    expect(details.getByText('Steam wurde nicht gefunden.')).toBeTruthy();
  });

  it.each(['missing', 'notInstalled'] as const)('%s: no Spielen button', async (status) => {
    const { row } = await setup({ status, installState: 'missing' });
    const details = within(await select(row));
    expect(details.queryByRole('button', { name: 'Spielen' })).toBeNull();
  });

  it('technical entries are not startable, whatever the status (AK-LS11)', () => {
    for (const status of ['ready', 'running', 'error', 'launching'] as const) expect(primaryAction(game({ isTechnical: true, status }))).toBeNull();
    const actions = { busy: new Set<string>(), launchError: () => null, focusFailed: null } as unknown as Parameters<typeof GameDetails>[0]['actions'];
    render(<GameDetails game={game({ isTechnical: true, playtimeMinutes: 5 })} actions={actions} />);
    expect(screen.getByText(/Technische Komponente von Steam\. Sie wird von Steam verwaltet und nicht als Spiel gestartet\./)).toBeTruthy();
    expect(screen.queryByRole('button')).toBeNull();
    expect(screen.queryByText('Spielzeit')).toBeNull();
  });
});

describe('launch flow', () => {
  it('Spielen disables at once and a second click starts nothing (AK-LS1)', async () => {
    const { row, launch } = await setup();
    const details = within(await select(row));
    let resolve!: () => void;
    launch.mockReturnValueOnce(new Promise((r) => (resolve = r)));
    const play = details.getByRole('button', { name: 'Spielen' }) as HTMLButtonElement;
    fireEvent.click(play);
    await waitFor(() => expect(play.disabled).toBe(true));
    fireEvent.click(play);
    expect(launch).toHaveBeenCalledTimes(1);
    expect(launch).toHaveBeenCalledWith('mock-1');
    await act(async () => resolve());
    await waitFor(() => expect(play.disabled).toBe(false));
  });

  it('shows the core status only after the event, never ahead of it', async () => {
    const { api, row } = await setup();
    const details = within(await select(row));
    fireEvent.click(details.getByRole('button', { name: 'Spielen' }));
    expect(screen.queryByText('Startet …')).toBeNull();
    act(() => api.patchGame('mock-1', { status: 'launching' }));
    expect(await screen.findByRole('button', { name: 'Startet …' })).toBeTruthy();
  });

  it('a rejected launch shows the catalog text inline and Details reveals the code', async () => {
    const { row, launch } = await setup();
    launch.mockImplementationOnce(() => reject('LAUNCHER_NOT_FOUND'));
    const details = within(await select(row));
    fireEvent.click(details.getByRole('button', { name: 'Spielen' }));
    expect(await details.findByText('Steam wurde nicht gefunden. Ist er installiert?')).toBeTruthy();
    expect(details.queryByText(/LAUNCHER_NOT_FOUND/)).toBeNull();
    fireEvent.click(details.getByRole('button', { name: 'Details' }));
    expect(details.getByText('Fehlercode: LAUNCHER_NOT_FOUND')).toBeTruthy();
    launch.mockResolvedValueOnce();
    fireEvent.click(details.getByRole('button', { name: /Erneut versuchen/ }));
    await waitFor(() => expect(details.queryByText(/nicht gefunden/)).toBeNull());
  });

  it('GAME_BUSY becomes the lock toast and changes nothing else', async () => {
    const { row, launch } = await setup();
    launch.mockImplementationOnce(() => reject('GAME_BUSY'));
    fireEvent.click(within(await select(row)).getByRole('button', { name: 'Spielen' }));
    expect(await screen.findByText('Nicht möglich, solange das Spiel startet oder läuft.')).toBeTruthy();
    expect(screen.queryByText(/Start fehlgeschlagen/)).toBeNull();
  });

  it('keeps the source error in a toast when the selected game disappears on reload', async () => {
    const { api, row, launch } = await setup();
    const details = within(await select(row));
    const play = details.getByRole('button', { name: 'Spielen' });
    const text = launchErrorText('SOURCE_NOT_CONFIGURED', 'Steam');
    launch.mockImplementationOnce(() => reject('SOURCE_NOT_CONFIGURED'));
    vi.spyOn(api, 'libraryList').mockResolvedValueOnce([]);

    fireEvent.click(play);
    await waitFor(() => expect(row.isConnected).toBe(false));
    const message = await screen.findByText(text, { selector: '.toast span' });

    await act(async () => api.push({ sources: [mockSource({ localEnabled: false })] }));
    expect(screen.getByRole('heading', { name: 'Keine Quelle aktiv' })).toBeTruthy();
    expect(screen.getByText(text)).toBe(message);
  });

  it('LAUNCH_NOT_SUPPORTED shows nothing', async () => {
    vi.spyOn(console, 'warn').mockImplementation(() => {});
    const { row, launch } = await setup();
    launch.mockImplementationOnce(() => reject('LAUNCH_NOT_SUPPORTED'));
    const details = within(await select(row));
    fireEvent.click(details.getByRole('button', { name: 'Spielen' }));
    await waitFor(() => expect((details.getByRole('button', { name: 'Spielen' }) as HTMLButtonElement).disabled).toBe(false));
    expect(screen.queryByText(/./, { selector: '.toast, .error' })).toBeNull();
  });
});

describe('quick start (AK-LS13, K1b)', () => {
  it('double click and Ctrl+Enter start a ready game, plain Enter only selects', async () => {
    const { row, launch } = await setup();
    fireEvent.keyDown(row, { key: 'Enter' });
    expect(launch).not.toHaveBeenCalled();
    fireEvent.click(row, { detail: 1 });
    fireEvent.click(row, { detail: 2 });
    fireEvent.doubleClick(row);
    await waitFor(() => expect(launch).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(launch).toHaveBeenCalledTimes(1));
    fireEvent.keyDown(row, { key: 'Enter', ctrlKey: true });
    await waitFor(() => expect(launch).toHaveBeenCalledTimes(2));
  });

  it('hover play button: starts a ready game once, outside the tab order and the accessibility tree', async () => {
    const { row, launch } = await setup();
    const play = row.closest('li')!.querySelector<HTMLButtonElement>('button.card-play')!;
    expect(play.tabIndex).toBe(-1);
    expect(play.getAttribute('aria-hidden')).toBe('true');
    fireEvent.click(play);
    await waitFor(() => expect(launch).toHaveBeenCalledWith('mock-1'));
    expect(launch).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole('region', { name: 'Alpha' })).toBeNull(); // a start, not a selection
  });

  it.each([
    { status: 'launching' }, { status: 'running', origin: 'ichi_launch', runningSince: SINCE }, { status: 'error', errorCode: 'LAUNCH_TIMEOUT' },
    { status: 'unavailable' }, { status: 'missing' }, { status: 'notInstalled' },
  ] as const)('no hover play button for %j', async (over) => {
    const { row } = await setup(over);
    expect(row.closest('li')!.querySelector('button.card-play')).toBeNull();
  });

  it('launching: ProgressLine at the cover foot, only while launching', async () => {
    const { api, row } = await setup({ status: 'launching' });
    expect(row.querySelector('.card-media .card-progress')).not.toBeNull();
    act(() => api.patchGame('mock-1', { status: 'running', origin: 'ichi_launch', runningSince: SINCE }));
    await waitFor(() => expect(row.querySelector('.card-progress')).toBeNull());
    expect(row.textContent).toContain('Läuft');
  });

  it('running: switches to the game and never launches a second time', async () => {
    const { row, launch, focus } = await setup({ status: 'running', origin: 'ichi_launch', runningSince: SINCE });
    fireEvent.doubleClick(row);
    await waitFor(() => expect(focus).toHaveBeenCalledWith('mock-1'));
    fireEvent.keyDown(row, { key: 'Enter', ctrlKey: true });
    await waitFor(() => expect(focus).toHaveBeenCalledTimes(2));
    expect(launch).not.toHaveBeenCalled();
  });

  it.each(['launching', 'error', 'unavailable', 'missing'] as const)('%s: quick start does nothing', async (status) => {
    const { row, launch, focus } = await setup({ status });
    fireEvent.doubleClick(row);
    fireEvent.keyDown(row, { key: 'Enter', ctrlKey: true });
    await new Promise((r) => setTimeout(r, 20));
    expect(launch).not.toHaveBeenCalled();
    expect(focus).not.toHaveBeenCalled();
  });

  it('a failed quick start explains itself in a toast with a link to the details', async () => {
    const { row, launch } = await setup();
    launch.mockImplementationOnce(() => reject('URI_HANDLER_FAILED'));
    fireEvent.doubleClick(row);
    const toast = (await screen.findByText('Steam konnte nicht geöffnet werden.')).closest('.toast') as HTMLElement;
    fireEvent.click(within(toast).getByRole('button', { name: 'Details' }));
    expect(await screen.findByRole('region', { name: 'Alpha' })).toBeTruthy();
  });
});

describe('Zum Spiel wechseln (AK-LS7, AK-LS8)', () => {
  const running = { status: 'running', origin: 'ichi_launch', runningSince: SINCE } as const;

  it('success shows nothing', async () => {
    const { row, focus } = await setup(running);
    fireEvent.click(within(await select(row)).getByRole('button', { name: 'Zum Spiel wechseln' }));
    await waitFor(() => expect(focus).toHaveBeenCalledTimes(1));
    expect(screen.queryByText(focusFailedText())).toBeNull();
  });

  it('FOCUS_WINDOW_FAILED: text under the button without code, no automatic second try, a new click is a new try', async () => {
    const { row, focus } = await setup(running);
    focus.mockImplementation(() => reject('FOCUS_WINDOW_FAILED'));
    const details = within(await select(row));
    fireEvent.click(details.getByRole('button', { name: 'Zum Spiel wechseln' }));
    expect(await details.findByText(focusFailedText())).toBeTruthy();
    expect(details.queryByText(/FOCUS_WINDOW_FAILED/)).toBeNull();
    await new Promise((r) => setTimeout(r, 30));
    expect(focus).toHaveBeenCalledTimes(1);
    fireEvent.click(details.getByRole('button', { name: 'Zum Spiel wechseln' }));
    await waitFor(() => expect(focus).toHaveBeenCalledTimes(2));
  });

  it('the hint disappears with the status change', async () => {
    const { api, row, focus } = await setup(running);
    focus.mockImplementation(() => reject('FOCUS_WINDOW_FAILED'));
    const details = within(await select(row));
    fireEvent.click(details.getByRole('button', { name: 'Zum Spiel wechseln' }));
    await details.findByText(focusFailedText());
    act(() => api.patchGame('mock-1', { status: 'ready', runningSince: null, origin: null }));
    await waitFor(() => expect(screen.queryByText(focusFailedText())).toBeNull());
  });

  it('from the context menu the same text is a toast', async () => {
    const { row, focus } = await setup(running);
    focus.mockImplementation(() => reject('FOCUS_WINDOW_FAILED'));
    fireEvent.contextMenu(row, { clientX: 10, clientY: 10 });
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Zum Spiel wechseln' }));
    expect(await screen.findByText(focusFailedText())).toBeTruthy();
  });
});

describe('context menu (AK-LS13)', () => {
  it.each([
    [{}, 'Spielen', false],
    [{ status: 'launching' }, 'Startet …', true],
    [{ status: 'running', origin: 'ichi_launch', runningSince: SINCE }, 'Zum Spiel wechseln', false],
    [{ status: 'error', errorCode: 'INTERNAL' }, 'Erneut versuchen', false],
    [{ status: 'unavailable' }, 'Spielen', true],
  ] as const)('first entry follows the primary action: %j', async (over, label, disabled) => {
    const { row } = await setup(over as Partial<GameDto>);
    fireEvent.contextMenu(row, { clientX: 5, clientY: 5 });
    const item = await screen.findByRole('menuitem', { name: label });
    expect(item.getAttribute('aria-disabled') === 'true').toBe(disabled);
  });

  it.each([{ status: 'missing' }, { status: 'notInstalled' }] as const)('no menu for %j', async (over) => {
    const { row } = await setup(over);
    fireEvent.contextMenu(row, { clientX: 5, clientY: 5 });
    expect(screen.queryByRole('menu')).toBeNull();
  });

  it('opens from the keyboard (no pointer position), runs the action and Escape returns the focus', async () => {
    const { row, launch } = await setup();
    fireEvent.contextMenu(row, { clientX: 0, clientY: 0 });
    const item = await screen.findByRole('menuitem', { name: 'Spielen' });
    await waitFor(() => expect(document.activeElement).toBe(item));
    fireEvent.keyDown(item, { key: 'Escape' });
    expect(screen.queryByRole('menu')).toBeNull();
    expect(document.activeElement).toBe(row);
    expect(launch).not.toHaveBeenCalled();
    fireEvent.contextMenu(row, { clientX: 0, clientY: 0 });
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Spielen' }));
    await waitFor(() => expect(launch).toHaveBeenCalledTimes(1));
  });

  it('a disabled entry does nothing', async () => {
    const { row, launch } = await setup({ status: 'launching' });
    fireEvent.contextMenu(row, { clientX: 5, clientY: 5 });
    fireEvent.click(await screen.findByRole('menuitem'));
    expect(launch).not.toHaveBeenCalled();
  });
});

describe('Gespielt toast and announcements (AK-LS5, AK-LS9)', () => {
  const two = [game(), game({ gameId: 'g2', displayTitle: 'Beta' })];

  it('shows the toast with the session duration and announces it', async () => {
    const { api } = await setup();
    act(() => api.emitSessionEnded({ gameId: 'mock-1', durationMinutes: 43 }));
    expect(await screen.findByText('Gespielt: 43 min')).toBeTruthy();
    expect(screen.getByText('Alpha wurde beendet. Gespielt: 43 min.')).toBeTruthy();
  });

  it('waits for window focus (O-LS4)', async () => {
    const { api } = await setup();
    hasFocus.mockReturnValue(false);
    act(() => api.emitSessionEnded({ gameId: 'mock-1', durationMinutes: 5 }));
    expect(screen.queryByText('Gespielt: 5 min')).toBeNull();
    hasFocus.mockReturnValue(true);
    act(() => void window.dispatchEvent(new Event('focus')));
    expect(await screen.findByText('Gespielt: 5 min')).toBeTruthy();
  });

  it('one toast per game, at most three, then "und n weitere"', async () => {
    const games = ['a', 'b', 'c', 'd', 'e'].map((id) => game({ gameId: id, displayTitle: `Spiel ${id}` }));
    const api = createMockApi({ games });
    renderLibrary(<App api={api} />);
    await screen.findAllByRole('button', { name: /Spiel/ });
    hasFocus.mockReturnValue(false);
    act(() => games.forEach((g, i) => api.emitSessionEnded({ gameId: g.gameId, durationMinutes: i + 1 })));
    hasFocus.mockReturnValue(true);
    act(() => void window.dispatchEvent(new Event('focus')));
    expect(await screen.findByText('Spiel a: Gespielt: 1 min')).toBeTruthy();
    expect(screen.getByText('Spiel c: Gespielt: 3 min')).toBeTruthy();
    expect(document.querySelector('.toasts')!.textContent).not.toContain('Spiel d');
    expect(screen.getByText('und 2 weitere')).toBeTruthy();
  });

  it('no toast without a session_ended event (read-only database)', async () => {
    const { api } = await setup({ status: 'running', origin: 'ichi_launch', runningSince: SINCE });
    act(() => api.patchGame('mock-1', { status: 'ready', runningSince: null, origin: null }));
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.queryByText(/Gespielt/)).toBeNull();
  });

  it('announces status changes in a status region and stays quiet on the first load', async () => {
    const api = createMockApi({ games: two });
    renderLibrary(<App api={api} />);
    await screen.findAllByRole('button', { name: /Alpha|Beta/ });
    const region = () => document.querySelector('.sr-only[role="status"]')!.textContent;
    expect(region()).toBe('');
    act(() => api.patchGame('mock-1', { status: 'launching' }));
    await waitFor(() => expect(region()).toBe('Alpha startet.'));
    act(() => api.patchGame('mock-1', { status: 'running', origin: 'ichi_launch', runningSince: SINCE }));
    await waitFor(() => expect(region()).toBe('Alpha läuft.'));
    act(() => api.patchGame('g2', { status: 'error', errorCode: 'INTERNAL' }));
    await waitFor(() => expect(region()).toBe('Beta konnte nicht gestartet werden.'));
  });
});

describe('focus after the game ends (AK-LS9)', () => {
  const running = { status: 'running', origin: 'ichi_launch', runningSince: SINCE } as const;
  const end = (api: ReturnType<typeof createMockApi>) => act(() => api.patchGame('mock-1', { status: 'ready', runningSince: null, origin: null }));

  it('details open: the primary button gets the focus back', async () => {
    const { api, row } = await setup(running);
    await select(row);
    (document.activeElement as HTMLElement).blur();
    end(api);
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Spielen' })));
  });

  it('details closed: the entry gets the focus', async () => {
    const { api, row } = await setup(running);
    (document.activeElement as HTMLElement).blur();
    end(api);
    await waitFor(() => expect(document.activeElement).toBe(row));
  });

  it('the user is elsewhere in ICHI: the focus stays', async () => {
    const api = createMockApi({ games: [game(running), game({ gameId: 'g2', displayTitle: 'Beta' })] });
    renderLibrary(<App api={api} />);
    const other = await screen.findByRole('button', { name: /Beta/ });
    other.focus();
    end(api);
    await new Promise((r) => setTimeout(r, 20));
    expect(document.activeElement).toBe(other);
  });
});

describe('start errors are shown once', () => {
  const text = 'Steam wurde nicht gefunden. Ist er installiert?';
  const failedByCore = { status: 'error', errorCode: 'LAUNCHER_NOT_FOUND' } as const;

  it('command error plus status error: one text in the details, no toast', async () => {
    const { api, row, launch } = await setup();
    launch.mockImplementationOnce(async () => {
      api.patchGame('mock-1', failedByCore);
      return reject('LAUNCHER_NOT_FOUND');
    });
    const details = within(await select(row));
    fireEvent.click(details.getByRole('button', { name: 'Spielen' }));
    await details.findByText(text);
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.getAllByText(text)).toHaveLength(1);
  });

  it('quick start of a game whose details are closed: one toast, and the details show nothing extra', async () => {
    const { api, row, launch } = await setup();
    launch.mockImplementationOnce(async () => {
      api.patchGame('mock-1', failedByCore);
      return reject('LAUNCHER_NOT_FOUND');
    });
    fireEvent.keyDown(row, { key: 'Enter', ctrlKey: true });
    await screen.findByText(text);
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.getAllByText(text)).toHaveLength(1);
    fireEvent.click(row);
    await screen.findByRole('region', { name: 'Alpha' });
  });
});

describe('language catalog DE/EN', () => {
  const codes: ErrorCode[] = ['LAUNCH_TIMEOUT', 'LAUNCHER_NOT_FOUND', 'URI_HANDLER_FAILED', 'INTERNAL', 'NOT_FOUND', 'LAUNCH_NOT_SUPPORTED', 'FOCUS_WINDOW_FAILED', 'GAME_BUSY', 'NOT_INSTALLED', 'EXE_NOT_FOUND', 'SPAWN_FAILED', 'SOURCE_NOT_CONFIGURED'];
  it('every new code resolves to a text in both languages, none contains the code', () => {
    for (const lang of ['de', 'en'] as const) {
      for (const code of codes) {
        const text = launchErrorText(code, 'Steam', lang);
        expect(text.length).toBeGreaterThan(5);
        expect(text).not.toContain(code);
      }
      expect(focusFailedText(lang)).not.toBe(focusFailedText(lang === 'de' ? 'en' : 'de'));
      expect(busyText(lang).length).toBeGreaterThan(5);
    }
    expect(busyText('de')).toBe('Nicht möglich, solange das Spiel startet oder läuft.');
    expect(launchErrorText('LAUNCH_TIMEOUT', 'Steam', 'en')).toBe('No game process found. Steam may still be working.');
  });

  it('NOT_INSTALLED, NOT_FOUND, EXE_NOT_FOUND and SPAWN_FAILED have their own catalog text in DE and EN', () => {
    const expected: Record<string, [string, string]> = {
      NOT_INSTALLED: ['Das Spiel ist nicht installiert.', 'The game is not installed.'],
      NOT_FOUND: ['Installation nicht gefunden.', 'Installation not found.'],
      EXE_NOT_FOUND: ['Die Spieldatei wurde nicht gefunden.', 'The game file was not found.'],
      SPAWN_FAILED: ['Das Spiel konnte nicht gestartet werden.', 'The game could not be started.'],
    };
    for (const [code, [de, en]] of Object.entries(expected)) {
      expect(launchErrorText(code, null, 'de')).toBe(de);
      expect(launchErrorText(code, 'Steam', 'en')).toBe(en);
    }
    // Only real codes get specific texts; the removed LOCAL_LAUNCH_FAILED is no longer known.
    expect(launchErrorText('NOT_INSTALLED', null)).not.toBe(launchErrorText('UNKNOWN', null));
    expect(launchErrorText('LOCAL_LAUNCH_FAILED', null)).toBe(launchErrorText('UNKNOWN', null));
  });

  it('local games drop the launcher sentence', () => {
    expect(launchErrorText('LAUNCH_TIMEOUT', null)).toBe('Kein Spielprozess gefunden.');
  });

  it('durations follow the catalog format', () => {
    expect([0, 43, 60, 72].map(formatDuration)).toEqual(['< 1 min', '43 min', '1 h 0 min', '1 h 12 min']);
  });
});
