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

export interface MonthMinutes {
  /** Local month, YYYY-MM. */
  month: string;
  minutes: number;
}

/** Minutes played in each of the last `months` local months (current month last), counted by session start. */
export function monthlyMinutes(sessions: PlaySession[], months: number, now: Date): MonthMinutes[] {
  const key = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}`;
  const result: MonthMinutes[] = [];
  const index = new Map<string, number>();
  for (let offset = months - 1; offset >= 0; offset--) {
    const month = key(new Date(now.getFullYear(), now.getMonth() - offset, 1));
    index.set(month, result.length);
    result.push({ month, minutes: 0 });
  }
  for (const session of sessions) {
    const at = index.get(key(new Date(session.startedAt)));
    if (at !== undefined) result[at].minutes += session.minutes;
  }
  return result;
}

/** Sessions grouped by local start day, newest day and newest session first. */
export function sessionsByDay(sessions: PlaySession[]): { day: string; sessions: PlaySession[] }[] {
  const groups = new Map<string, PlaySession[]>();
  for (const session of [...sessions].sort((a, b) => b.startedAt.localeCompare(a.startedAt))) {
    const day = localDay(new Date(session.startedAt));
    groups.set(day, [...(groups.get(day) ?? []), session]);
  }
  return [...groups].map(([day, list]) => ({ day, sessions: list }));
}
