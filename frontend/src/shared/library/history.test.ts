import { expect, it } from 'vitest';
import { dailyMinutes, monthlyMinutes, sessionsByDay, summarize } from './history';

const session = (startedAt: string, minutes: number, gameId = 'g') => ({ gameId, startedAt, endedAt: null, minutes });

it('buckets minutes per local day, oldest first, today last', () => {
  const now = new Date(2026, 11, 14, 22, 0);
  const at = (day: number, hour: number) => new Date(2026, 11, day, hour, 0).toISOString();
  const days = dailyMinutes([session(at(14, 9), 30), session(at(14, 20), 45), session(at(12, 10), 60), session(at(1, 10), 999)], 3, now);
  expect(days).toEqual([
    { day: '2026-12-12', minutes: 60 },
    { day: '2026-12-13', minutes: 0 },
    { day: '2026-12-14', minutes: 75 },
  ]);
});

it('summarizes sessions', () => {
  expect(summarize([session('2026-12-01T10:00:00Z', 20), session('2026-12-02T10:00:00Z', 95)])).toEqual({ minutes: 115, count: 2, longest: 95 });
  expect(summarize([])).toEqual({ minutes: 0, count: 0, longest: 0 });
});

it('sums minutes per local month, oldest first, and leaves older sessions out', () => {
  const at = (iso: string, minutes: number) => ({ gameId: 'a', startedAt: iso, endedAt: iso, minutes });
  const months = monthlyMinutes([at('2026-12-02T12:00:00', 30), at('2026-12-14T12:00:00', 15), at('2026-10-01T12:00:00', 60), at('2025-11-30T12:00:00', 99)], 3, new Date('2026-12-15T12:00:00'));
  expect(months).toEqual([{ month: '2026-10', minutes: 60 }, { month: '2026-11', minutes: 0 }, { month: '2026-12', minutes: 45 }]);
});

it('groups sessions by start day, newest first', () => {
  const at = (iso: string) => ({ gameId: 'a', startedAt: iso, endedAt: iso, minutes: 1 });
  const groups = sessionsByDay([at('2026-12-13T10:00:00'), at('2026-12-14T09:00:00'), at('2026-12-14T20:00:00')]);
  expect(groups.map(group => [group.day, group.sessions.map(session => session.startedAt)])).toEqual([
    ['2026-12-14', ['2026-12-14T20:00:00', '2026-12-14T09:00:00']],
    ['2026-12-13', ['2026-12-13T10:00:00']],
  ]);
});
