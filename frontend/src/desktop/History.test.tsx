import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import type { Achievement } from '../shared/ipc/api';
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
  fireEvent.click(within(screen.getByRole('region', { name: 'Alpha' })).getByRole('button', { name: 'Weitere Aktionen' }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'Ausblenden' }));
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
  expect(within(activity).getByText(/^2 h an 2 Tagen/)).toBeTruthy();
  expect(activity.querySelectorAll('.activity-chart li')).toHaveLength(28);
  expect(activity.querySelectorAll('.activity-bar:not([data-empty])')).toHaveLength(2);
});

it('shows synced achievements with progress, newest unlocked first and hidden ones without spoilers', async () => {
  const achievement = (key: string, over: Partial<Achievement> = {}): Achievement => ({ key, name: key, description: `Beschreibung ${key}`, hidden: false, unlockedAt: null, rarity: null, ...over });
  const api = createMockApi({
    games: [mockGame({ gameId: 'a', displayTitle: 'Alpha' })],
    achievements: { a: [
      achievement('Erster Schritt', { unlockedAt: '2026-12-01T10:00:00Z' }),
      achievement('Meister', { unlockedAt: '2026-12-10T10:00:00Z', rarity: 3.5 }),
      achievement('Geheim', { hidden: true }),
      achievement('Sammler'),
    ] },
  });
  renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: /Alpha/ }));
  const section = within(await screen.findByRole('region', { name: 'Erfolge' }));
  expect(section.getByText('2 von 4 · 50 %')).toBeTruthy();
  expect(section.getByRole('progressbar').getAttribute('aria-valuenow')).toBe('2');
  const names = section.getAllByRole('listitem').map(item => item.querySelector('strong')?.textContent);
  expect(names).toEqual(['Meister', 'Erster Schritt', 'Verborgener Erfolg', 'Sammler']);
  expect(section.queryByText('Beschreibung Geheim')).toBeNull();
  expect(section.getByText(/3,5 % der Spieler/)).toBeTruthy();
});

it('leaves out achievements without synced data', async () => {
  renderLibrary(<App api={createMockApi({ games: [mockGame({ gameId: 'a', displayTitle: 'Alpha' })] })} />);
  fireEvent.click(await screen.findByRole('button', { name: /Alpha/ }));
  await screen.findByRole('button', { name: 'Zurück' });
  expect(screen.queryByRole('region', { name: 'Erfolge' })).toBeNull();
});

it('shows totals, a 12-month view, the history by day, the most played game and achievements on the statistics page', async () => {
  const api = createMockApi({
    games: [
      mockGame({ gameId: 'a', displayTitle: 'Alpha', playtimeMinutes: 600 }),
      mockGame({ gameId: 'b', displayTitle: 'Beta', playtimeMinutes: 90 }),
      mockGame({ gameId: 'c', displayTitle: 'Gamma', status: 'notInstalled', installState: 'notInstalled' }),
    ],
    sessions: [session('a', 30, 60), session('b', 60, 45), session('a', 24 * 40, 120)],
    achievements: { a: [
      { key: 'x', name: 'Erster Sieg', description: null, hidden: false, unlockedAt: '2026-12-01T10:00:00Z', rarity: null },
      { key: 'y', name: 'Profi', description: null, hidden: false, unlockedAt: null, rarity: null },
    ] },
  });
  renderLibrary(<App api={api} />);
  await screen.findAllByRole('listitem');
  fireEvent.click(screen.getByRole('button', { name: 'Statistik' }));
  const totals = await screen.findByText('Angespielt');
  expect(totals.nextElementSibling?.textContent).toBe('2');

  const activity = await screen.findByRole('region', { name: 'Letzte 28 Tage' });
  fireEvent.click(within(activity).getByRole('button', { name: '12 Monate' }));
  const months = screen.getByRole('region', { name: 'Letzte 12 Monate' });
  expect(months.querySelectorAll('.activity-chart li')).toHaveLength(12);

  const top = within(screen.getByRole('region', { name: 'Am meisten gespielt' }));
  expect(top.getAllByRole('button')[0].textContent).toContain('Alpha');

  // Newest day first; the session 40 days ago is in its own, older day group.
  const history = within(screen.getByRole('region', { name: 'Verlauf' }));
  expect(history.getAllByRole('heading', { level: 3 }).length).toBeGreaterThanOrEqual(2);
  expect(history.getAllByRole('button', { name: /Alpha|Beta/ }).map(button => button.querySelector('.stats-name')?.firstChild?.textContent)).toEqual(['Alpha', 'Beta', 'Alpha']);
  expect(history.getAllByText('1 h')).toBeTruthy();

  const achievements = within(await screen.findByRole('region', { name: 'Erfolge' }));
  expect(achievements.getByText('1 von 2 · 50 %')).toBeTruthy();
  expect(achievements.getByText('Erster Sieg')).toBeTruthy();
});

it('merges several sessions of one game on one day into a single history row', async () => {
  const api = createMockApi({
    games: [mockGame({ gameId: 'a', displayTitle: 'Alpha', playtimeMinutes: 60 })],
    sessions: [session('a', 3, 10), session('a', 2, 20), session('a', 1, 5)],
  });
  renderLibrary(<App api={api} />);
  await screen.findAllByRole('listitem');
  fireEvent.click(screen.getByRole('button', { name: 'Statistik' }));
  const history = within(await screen.findByRole('region', { name: 'Verlauf' }));
  const rows = history.getAllByRole('button', { name: /Alpha/ });
  // All three sessions are within the last hours; across midnight they would form two day groups.
  // Three sessions in at most two day groups: at least one row stands for several sessions.
  expect(rows.length).toBeLessThanOrEqual(2);
  expect(rows.some(row => /\d Sitzungen/.test(row.textContent ?? ''))).toBe(true);
});

it('leads the statistics with the total and folds the secondary views', async () => {
  const api = createMockApi({
    games: [mockGame({ gameId: 'a', displayTitle: 'Alpha', playtimeMinutes: 600, favorite: true })],
  });
  renderLibrary(<App api={api} />);
  await screen.findAllByRole('listitem');
  fireEvent.click(screen.getByRole('button', { name: 'Statistik' }));
  const total = await screen.findByText('Gespielt insgesamt');
  expect(total.parentElement?.getAttribute('data-weight')).toBe('lead');
  expect(screen.getByText(/installiert · 1 Favorit$/)).toBeTruthy();
  const more = screen.getByText('Mehr Statistik', { selector: 'summary' }).closest('details')!;
  expect(more.open).toBe(false);
  expect(within(more).getByRole('heading', { name: 'Nach Plattform' })).toBeTruthy();
});
