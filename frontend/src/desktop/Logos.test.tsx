// ADR-0022: platform logos on covers, filters, settings and the game page, and the other versions of a game.
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { otherVersions, titleKey } from '../shared/library/select';
import { App } from './App';
import { PlatformLogo } from './PlatformLogo';
import { openPlatformFilter, renderLibrary } from './testUtils';

afterEach(cleanup);

it('matches titles across stores regardless of marks, case and punctuation', () => {
  expect(titleKey('DOOM Eternal™')).toBe(titleKey('Doom: Eternal'));
  expect(titleKey('Pokémon')).toBe('pokemon');
  expect(titleKey('™')).toBe('');
});

it('lists the same game from other platforms, installed first, and leaves tools out', () => {
  const steam = mockGame({ gameId: 's', platform: 'steam', displayTitle: 'Hades' });
  const epic = mockGame({ gameId: 'e', platform: 'epic', displayTitle: 'HADES', installState: 'notInstalled' });
  const gog = mockGame({ gameId: 'g', platform: 'gog', displayTitle: 'Hades', installState: 'installed' });
  const tool = mockGame({ gameId: 't', platform: 'ea', displayTitle: 'Hades', isTechnical: true });
  const other = mockGame({ gameId: 'o', platform: 'gog', displayTitle: 'Hades II' });
  expect(otherVersions(steam, [steam, epic, gog, tool, other]).map(g => g.gameId)).toEqual(['g', 'e']);
  expect(otherVersions(tool, [steam, tool])).toEqual([]);
});

it('draws a logo that is decorative next to a name and announced on its own', () => {
  const { container, rerender } = render(<PlatformLogo platform="gog" />);
  expect(container.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
  rerender(<PlatformLogo platform="gog" labelled />);
  expect(screen.getByRole('img', { name: 'GOG' })).toBeTruthy();
});

it('marks covers and filter buttons with the platform and names the version on the game page', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 's', platform: 'steam', displayTitle: 'Hades', installState: 'installed' }),
    mockGame({ gameId: 'e', platform: 'epic', displayTitle: 'Hades', installState: 'installed' }),
  ] });
  const { container } = renderLibrary(<App api={api} />);
  await screen.findAllByRole('button', { name: /Hades/ });
  expect([...container.querySelectorAll('.platform-badge')].map(b => b.getAttribute('data-platform')).sort()).toEqual(['epic', 'steam']);
  openPlatformFilter();
  const filter = screen.getByRole('button', { name: 'Epic Games' });
  expect(filter.querySelector('svg.platform-logo')).toBeTruthy();

  const covers = screen.getAllByRole('button', { name: /Hades/ });
  fireEvent.click(covers.find(c => c.closest('[data-platform=steam]') || c.querySelector('[data-platform=steam]'))!);
  const page = within(await screen.findByRole('region', { name: 'Hades' }));
  expect(page.getByText('Steam-Version')).toBeTruthy();
  expect(page.getByText('Auch in deiner Bibliothek:')).toBeTruthy();
  fireEvent.click(page.getByRole('button', { name: 'Epic Games-Version öffnen' }));
  await waitFor(() => expect(within(screen.getByRole('region', { name: 'Hades' })).getByText('Epic Games-Version')).toBeTruthy());
});

it('hides the cover marks when the appearance switch is off', async () => {
  const api = createMockApi({ games: [mockGame({ gameId: 's', platform: 'steam', displayTitle: 'Hades' })] });
  renderLibrary(<App api={api} />);
  await screen.findAllByRole('button', { name: /Hades/ });
  expect(document.documentElement.dataset.badges).toBeUndefined();
  fireEvent.click(screen.getByRole('button', { name: 'Einstellungen' }));
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Einstellungskategorien' })).getByRole('button', { name: 'Darstellung' }));
  fireEvent.click(screen.getByRole('switch', { name: /Plattform-Logo auf Covern/ }));
  await waitFor(() => expect(document.documentElement.dataset.badges).toBe('off'));
});
