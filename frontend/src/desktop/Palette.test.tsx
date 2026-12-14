import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { mockGame } from '../shared/ipc/mock';
import { CommandPalette, matchScore, paletteEntries } from './Palette';

const games = [
  mockGame({ gameId: 'n', displayTitle: 'Nebula Drift' }),
  mockGame({ gameId: 's', displayTitle: 'Neon Saints' }),
  mockGame({ gameId: 'p', displayTitle: 'Hollow Pines' }),
  mockGame({ gameId: 'e', displayTitle: 'Ève Écarlate' }),
];

afterEach(cleanup);

describe('matchScore', () => {
  it('needs every word and ranks a title start highest', () => {
    expect(matchScore('Nebula Drift', 'drift neb')).toBeGreaterThan(0);
    expect(matchScore('Nebula Drift', 'nebula x')).toBe(0);
    expect(matchScore('Nebula Drift', 'neb')).toBeGreaterThan(matchScore('Hollow Pines', 'ne'));
  });
  it('ignores case and accents', () => {
    expect(matchScore('Ève Écarlate', 'eve ecar')).toBeGreaterThan(0);
  });
});

describe('paletteEntries', () => {
  it('lists games before commands', () => {
    const commands = [{ id: 'news', label: 'Neu hinzugefügt', run: () => {} }];
    expect(paletteEntries(games, commands, 'ne').map(e => e.kind === 'game' ? e.game.gameId : e.command.id)).toEqual(['n', 's', 'p', 'news']);
  });
});

describe('CommandPalette', () => {
  it('opens the chosen game with Enter and plays it with Ctrl+Enter', () => {
    const onOpenGame = vi.fn();
    const onPlayGame = vi.fn();
    const onClose = vi.fn();
    const { unmount } = render(<CommandPalette games={games} commands={[]} onOpenGame={onOpenGame} onPlayGame={onPlayGame} onClose={onClose} />);
    const input = screen.getByRole('combobox');
    expect(document.activeElement).toBe(input);
    fireEvent.change(input, { target: { value: 'neon' } });
    fireEvent.keyDown(input, { key: 'Enter' });
    expect(onOpenGame).toHaveBeenCalledWith('s');
    unmount();
    render(<CommandPalette games={games} commands={[]} onOpenGame={onOpenGame} onPlayGame={onPlayGame} onClose={onClose} />);
    const second = screen.getByRole('combobox');
    fireEvent.change(second, { target: { value: 'ne' } });
    fireEvent.keyDown(second, { key: 'ArrowDown' });
    fireEvent.keyDown(second, { key: 'Enter', ctrlKey: true });
    expect(onPlayGame).toHaveBeenCalledWith(games[1]);
    expect(onClose).toHaveBeenCalledTimes(2);
  });
  it('runs a command and closes on Escape', () => {
    const run = vi.fn();
    const onClose = vi.fn();
    render(<CommandPalette games={[]} commands={[{ id: 'stats', label: 'Statistik', run }]} onOpenGame={vi.fn()} onPlayGame={vi.fn()} onClose={onClose} />);
    const input = screen.getByRole('combobox');
    fireEvent.change(input, { target: { value: 'stat' } });
    fireEvent.click(screen.getByRole('option', { name: /Statistik/ }));
    expect(run).toHaveBeenCalled();
    fireEvent.keyDown(input, { key: 'Escape' });
    expect(onClose).toHaveBeenCalledTimes(2);
  });
});
