import { expect, it } from 'vitest';
import { dailyMinutes, summarize } from './history';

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
