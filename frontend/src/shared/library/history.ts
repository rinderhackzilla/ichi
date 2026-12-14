// Play history from ICHI's own sessions (ADR-0007): minutes per local day and per-game summaries.
import type { PlaySession } from '../ipc/types';

export interface DayMinutes {
  /** Local calendar day, YYYY-MM-DD. */
  day: string;
  minutes: number;
}

const localDay = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;

/**
 * Minutes played on each of the last `days` local days, oldest first, today last. A session counts on the day it
 * started (sessions past midnight are rare and splitting them would need the end, which open sessions lack).
 */
export function dailyMinutes(sessions: PlaySession[], days: number, now: Date): DayMinutes[] {
  const result: DayMinutes[] = [];
  const index = new Map<string, number>();
  for (let offset = days - 1; offset >= 0; offset--) {
    const date = new Date(now.getFullYear(), now.getMonth(), now.getDate() - offset);
    index.set(localDay(date), result.length);
    result.push({ day: localDay(date), minutes: 0 });
  }
  for (const session of sessions) {
    const at = index.get(localDay(new Date(session.startedAt)));
    if (at !== undefined) result[at].minutes += session.minutes;
  }
  return result;
}

/** Total minutes, number of sessions and the longest session. */
export function summarize(sessions: PlaySession[]) {
  return {
    minutes: sessions.reduce((sum, session) => sum + session.minutes, 0),
    count: sessions.length,
    longest: sessions.reduce((max, session) => Math.max(max, session.minutes), 0),
  };
}
