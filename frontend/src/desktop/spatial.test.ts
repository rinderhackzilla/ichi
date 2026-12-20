import { describe, expect, it } from 'vitest';
import { PAD, padActions, pickNext, type Box } from './spatial';

const box = (left: number, top: number, width = 100, height = 100): Box => ({ left, top, right: left + width, bottom: top + height });

describe('pickNext', () => {
  const from = box(100, 100);
  const candidates = [box(220, 100), box(400, 100), box(220, 400), box(100, 220), box(0, 0, 50, 50)];
  it('takes the nearest aligned neighbour', () => {
    expect(pickNext(from, candidates, 'right')).toBe(0);
    expect(pickNext(from, candidates, 'down')).toBe(3);
  });
  it('falls back to an unaligned candidate and returns -1 when nothing lies ahead', () => {
    expect(pickNext(from, candidates, 'up')).toBe(4);
    expect(pickNext(box(500, 500), candidates, 'right')).toBe(-1);
  });
});

describe('padActions', () => {
  const pad = (pressed: number[], axes: number[] = [0, 0]) => ({
    buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), touched: false, value: pressed.includes(i) ? 1 : 0 })),
    axes,
  });
  it('maps buttons and the left stick beyond the dead zone', () => {
    expect([...padActions(pad([PAD.a, PAD.rb]))].sort()).toEqual(['confirm', 'nextTab']);
    expect([...padActions(pad([], [0.9, -0.2]))]).toEqual(['right']);
    expect([...padActions(pad([], [0.3, 0.3]))]).toEqual([]);
    expect([...padActions(pad([PAD.b, PAD.start]))].sort()).toEqual(['back', 'menu']);
    // X opens the focused game's page, Y searches (Big Picture Home legend).
    expect([...padActions(pad([PAD.x, PAD.y]))].sort()).toEqual(['details', 'search']);
  });
});
