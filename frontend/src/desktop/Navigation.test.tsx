import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { StoreDetails, StoreItem } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { App } from './App';

afterEach(cleanup);

const item = (appId: number, name: string): StoreItem => ({
  appId, name, discountPercent: 50, originalPrice: 2000, finalPrice: 1000, currency: 'EUR', image: null,
});
const details: StoreDetails = {
  appId: 2, name: 'Store Game', shortDescription: 'Ein Abenteuer.', developers: ['Dev'], publishers: ['Pub'], genres: ['Action'],
  features: [], releaseDate: '1. Jan. 2020', comingSoon: false, metacritic: null, recommendations: null,
  headerImage: null, background: null, screenshots: [], isFree: false, price: '9,99 €', discountPercent: 0, website: null,
};
const featured = { specials: [item(1, 'Deal A'), item(2, 'Deal B'), item(3, 'Deal C')], topSellers: [], newReleases: [], comingSoon: [] };
const played = mockGame({ gameId: 'played', displayTitle: 'Gespielt', lastPlayedAt: '2026-12-10T12:00:00Z' });
const mouseBack = () => fireEvent.mouseUp(document.body, { button: 3 });

it('the mouse back button returns from a store page opened on Start to Start, not to Discover', async () => {
  render(<App api={createMockApi({ featured, storeDetails: details, games: [played] })} />);
  const deal = await screen.findByRole('button', { name: /Deal B/ });
  deal.focus(); // a real click focuses the button; fireEvent.click does not
  fireEvent.click(deal);
  await screen.findByRole('region', { name: 'Store Game' });
  mouseBack();
  expect(await screen.findByRole('region', { name: 'Weiterspielen' })).toBeTruthy();
  expect(screen.queryByRole('heading', { name: 'Entdecken', level: 1 })).toBeNull();
  // The card that opened the page has the focus again.
  await waitFor(() => expect((document.activeElement as HTMLElement | null)?.closest('[data-app-id]')?.getAttribute('data-app-id')).toBe('2'));
});

it('"Alle anzeigen" on Start leads to Discover and back to Start; the back button of a store page walks the same way', async () => {
  render(<App api={createMockApi({ featured, storeDetails: details, games: [played] })} />);
  const shelf = within(await screen.findByRole('region', { name: 'Angebote' }));
  fireEvent.click(shelf.getByRole('button', { name: 'Alle anzeigen' }));
  expect(await screen.findByRole('heading', { name: 'Entdecken', level: 1 })).toBeTruthy();
  fireEvent.keyDown(document.body, { key: 'Escape' });
  expect(await screen.findByRole('region', { name: 'Weiterspielen' })).toBeTruthy();

  // Start → store page → its back button.
  fireEvent.click(screen.getByRole('button', { name: /Deal B/ }));
  const page = within(await screen.findByRole('region', { name: 'Store Game' }));
  fireEvent.click(page.getByRole('button', { name: 'Zurück' }));
  expect(await screen.findByRole('region', { name: 'Weiterspielen' })).toBeTruthy();
});

it('walks back from a game page to the game page it was opened from', async () => {
  render(<App api={createMockApi({ games: [
    mockGame({ gameId: 'a', displayTitle: 'Same Game', lastPlayedAt: '2026-12-10T12:00:00Z' }),
    mockGame({ gameId: 'b', displayTitle: 'Same Game', platform: 'epic' }),
  ] })} />);
  fireEvent.click((await screen.findAllByRole('button', { name: 'Zur Spielseite' }))[0]);
  const first = within(await screen.findByRole('region', { name: 'Same Game' }));
  fireEvent.click(first.getByRole('button', { name: 'Epic Games-Version öffnen' }));
  await waitFor(() => expect(document.querySelector('.details')?.getAttribute('data-game-id')).toBe('b'));
  mouseBack();
  await waitFor(() => expect(document.querySelector('.details')?.getAttribute('data-game-id')).toBe('a'));
  mouseBack();
  await waitFor(() => expect(document.querySelector('.details')).toBeNull());
});

it('opens the launcher page of a game that is not installed; ICHI installs nothing itself', async () => {
  const api = createMockApi({ games: [mockGame({ gameId: 'owned', displayTitle: 'Owned', platform: 'gog', status: 'notInstalled', installState: 'missing' })] });
  const open = vi.spyOn(api, 'gameOpenInstallPage');
  const launch = vi.spyOn(api, 'gameLaunch');
  render(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Bibliothek' }));
  fireEvent.click(await screen.findByRole('button', { name: /Owned/ }));
  const page = within(await screen.findByRole('region', { name: 'Owned' }));
  fireEvent.click(page.getByRole('button', { name: 'In GOG Galaxy installieren' }));
  await waitFor(() => expect(open).toHaveBeenCalledWith('owned'));
  expect(launch).not.toHaveBeenCalled();
});

it('names the launcher when it is missing and keeps the hint for platforms without such a page', async () => {
  const api = createMockApi({ games: [
    mockGame({ gameId: 'steam', displayTitle: 'Steam Owned', status: 'notInstalled', installState: 'missing' }),
    mockGame({ gameId: 'ubi', displayTitle: 'Ubi Owned', platform: 'ubisoft', status: 'notInstalled', installState: 'missing' }),
  ] });
  vi.spyOn(api, 'gameOpenInstallPage').mockRejectedValue({ code: 'LAUNCHER_NOT_FOUND' });
  render(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Bibliothek' }));
  fireEvent.click(await screen.findByRole('button', { name: /Steam Owned/ }));
  fireEvent.click(within(await screen.findByRole('region', { name: 'Steam Owned' })).getByRole('button', { name: 'In Steam installieren' }));
  expect(await screen.findByText('Steam wurde nicht gefunden. Ist er installiert?')).toBeTruthy();

  fireEvent.keyDown(document.body, { key: 'Escape' });
  fireEvent.click(await screen.findByRole('button', { name: /Ubi Owned/ }));
  const ubi = within(await screen.findByRole('region', { name: 'Ubi Owned' }));
  expect(ubi.queryByRole('button', { name: /installieren/ })).toBeNull();
  expect(ubi.getByText('Nicht installiert. Installiere es über Ubisoft Connect.')).toBeTruthy();
});
