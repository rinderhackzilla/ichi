import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(cleanup);

const hoursAgo = (hours: number) => new Date(Date.now() - hours * 3_600_000).toISOString();
const session = (gameId: string, startHours: number, minutes: number) => ({
  gameId, startedAt: hoursAgo(startHours), endedAt: hoursAgo(startHours - minutes / 60), minutes,
});

it('shows the play history of a game and hides the section without sessions', async () => {
  const api = createMockApi({
    games: [mockGame({ gameId: 'a', displayTitle: 'Alpha', playtimeMinutes: 150, playtimeSource: 'ichi' }), mockGame({ gameId: 'b', displayTitle: 'Beta' })],
    sessions: [session('a', 30, 90), session('a', 80, 60), session('b', 10, 5)],
  });
  renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: /Alpha/ }));
  const history = await screen.findByRole('region', { name: 'Spielverlauf' });
  expect(within(history).getByText(/2 Sitzungen im letzten Jahr · 2 h 30 min · längste 1 h 30 min/)).toBeTruthy();
  expect(within(history).getAllByRole('listitem')).toHaveLength(2);
  fireEvent.click(screen.getByRole('button', { name: 'Zurück' }));
  fireEvent.click(await screen.findByRole('button', { name: /Beta/ }));
  await screen.findByRole('region', { name: 'Beta' });
  await waitFor(() => expect(screen.getAllByRole('region', { name: 'Spielverlauf' })).toHaveLength(1));
});

it('hides a game from its page and undoes it from the notice', async () => {
  const api = createMockApi({ games: [mockGame({ gameId: 'a', displayTitle: 'Alpha' }), mockGame({ gameId: 'b', displayTitle: 'Beta' })] });
  renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: /Alpha/ }));
  fireEvent.click(within(screen.getByRole('region', { name: 'Alpha' })).getByRole('button', { name: 'Ausblenden' }));
  expect(await screen.findByText('Alpha ist ausgeblendet.')).toBeTruthy();
  await waitFor(() => expect(screen.queryByRole('button', { name: /Alpha/ })).toBeNull());
  fireEvent.click(screen.getByRole('button', { name: 'Rückgängig' }));
  expect(await screen.findByRole('button', { name: /Alpha/ })).toBeTruthy();
  expect(api.calls).toEqual([['gameSetHidden', 'a', true], ['gameSetHidden', 'a', false]]);
});

it('charts the last 28 days on the statistics page', async () => {
  const api = createMockApi({
    games: [mockGame({ gameId: 'a', displayTitle: 'Alpha', playtimeMinutes: 120 })],
    sessions: [session('a', 30, 60), session('a', 60, 60), session('a', 24 * 40, 600)],
  });
  renderLibrary(<App api={api} />);
  await screen.findAllByRole('listitem');
  fireEvent.click(screen.getByRole('button', { name: 'Statistik' }));
  const activity = await screen.findByRole('region', { name: 'Letzte 28 Tage' });
  expect(within(activity).getByText(/^2 h 0 min an 2 Tagen/)).toBeTruthy();
  expect(activity.querySelectorAll('.activity-chart li')).toHaveLength(28);
  expect(activity.querySelectorAll('.activity-bar:not([data-empty])')).toHaveLength(2);
});
