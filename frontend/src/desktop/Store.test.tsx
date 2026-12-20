import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { StoreDetails, StoreItem } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { App } from './App';

afterEach(cleanup);

const item = (appId: number, name: string, over: Partial<StoreItem> = {}): StoreItem => ({
  appId, name, discountPercent: 50, originalPrice: 2000, finalPrice: 1000, currency: 'EUR', image: null, ...over,
});
const details: StoreDetails = {
  appId: 7, name: 'Store Game', shortDescription: 'Ein Abenteuer.', developers: ['Dev'], publishers: ['Pub'], genres: ['Action'],
  features: ['Einzelspieler'], releaseDate: '1. Jan. 2020', comingSoon: false, metacritic: 88, recommendations: 1200,
  headerImage: null, background: null, screenshots: [], isFree: false, price: '9,99 €', discountPercent: 0, website: null,
};
const featured = {
  // Store Game is a top seller and a deal at once; Start shows the deals and links to the other lists.
  specials: [item(1, 'Deal A'), item(2, 'Deal B'), item(3, 'Deal C'), item(7, 'Store Game', { discountPercent: 0, finalPrice: 0 })],
  topSellers: [item(7, 'Store Game', { discountPercent: 0, finalPrice: 0 })],
  newReleases: [], comingSoon: [item(9, 'Bald da')],
};

it('starts with Weiterspielen and ends with Entdecken, each Steam app only once', async () => {
  render(<App api={createMockApi({ featured, storeDetails: details, games: [
    mockGame({ gameId: 'played', displayTitle: 'Gespielt', lastPlayedAt: '2026-12-10T12:00:00Z' }),
    mockGame({ gameId: 'other', displayTitle: 'Nie gespielt' }),
  ] })} />);
  const hero = within(await screen.findByRole('region', { name: 'Weiterspielen' }));
  expect(hero.getByRole('heading', { name: 'Gespielt' })).toBeTruthy();
  // The stage stays calm (no description); the Steam text belongs to the "Für dich" pick of a game never started.
  expect(hero.queryByText('Ein Abenteuer.')).toBeNull();
  const forYou = within(screen.getByRole('region', { name: 'Für dich' }));
  expect(within(forYou.getByRole('article', { name: 'Nie gespielt' })).getByText('Schon in deiner Bibliothek · nie gestartet')).toBeTruthy();
  expect(await forYou.findByText('Ein Abenteuer.')).toBeTruthy();
  expect(screen.queryByRole('list', { name: 'Alle Spiele' })).toBeNull();

  const discover = within(screen.getByRole('region', { name: 'Entdecken' }));
  const deals = within(discover.getByRole('region', { name: 'Angebote' }));
  expect(deals.getAllByRole('button', { name: /Deal/ })).toHaveLength(3);
  expect(within(deals.getByRole('button', { name: /Store Game/ })).getByText('Kostenlos')).toBeTruthy();
  expect(discover.getAllByText('Store Game')).toHaveLength(1);
  // The other lists are links into Discover; an empty list gets none, and nothing of them is shown on Start.
  const links = within(discover.getByRole('navigation', { name: 'Mehr im Steam Store' }));
  expect(links.getAllByRole('button').map(button => button.textContent)).toEqual(['Topseller', 'Demnächst']);
  expect(discover.queryByText('Bald da')).toBeNull();
});

it('keeps Start usable without the Store module and asks the Store nothing', async () => {
  const api = createMockApi({
    featured, storeDetails: details, games: [mockGame({ displayTitle: 'Gespielt', lastPlayedAt: '2026-12-10T12:00:00Z' })],
    settings: { preferences: { ...defaultPreferences, showStore: false }, version: '0.1.0', fullscreen: false },
  });
  const details$ = vi.spyOn(api.store, 'details');
  const featured$ = vi.spyOn(api.store, 'featured');
  render(<App api={api} />);
  expect(within(await screen.findByRole('region', { name: 'Weiterspielen' })).getByRole('heading', { name: 'Gespielt' })).toBeTruthy();
  expect(screen.queryByRole('region', { name: 'Entdecken' })).toBeNull();
  expect(details$).not.toHaveBeenCalled();
  expect(featured$).not.toHaveBeenCalled();
});

it('opens a store app page and hands the purchase to the Steam client', async () => {
  const api = createMockApi({ featured, storeDetails: details, games: [mockGame({ lastPlayedAt: '2026-12-10T12:00:00Z' })] });
  const open = vi.spyOn(api.store, 'open');
  render(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: /Deal B/ }));
  const page = within(await screen.findByRole('region', { name: 'Store Game' }));
  expect(page.getByText('Metacritic')).toBeTruthy();
  expect(page.getByText('Dev')).toBeTruthy();
  fireEvent.click(page.getAllByRole('button', { name: 'Im Steam Store öffnen' })[0]);
  expect(open).toHaveBeenCalledWith(2);
  fireEvent.click(page.getByRole('button', { name: 'Zurück' }));
  // Opened on Start, so the way back leads to Start (shared history, M1).
  expect(await screen.findByRole('region', { name: 'Weiterspielen' })).toBeTruthy();
});

it('adds Steam store facts to a library game page', async () => {
  render(<App api={createMockApi({ storeDetails: details, games: [mockGame({ displayTitle: 'Store Game', lastPlayedAt: '2026-12-10T12:00:00Z' })] })} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Zur Spielseite' }));
  const about = within(await screen.findByRole('region', { name: 'Über das Spiel' }));
  expect(about.getByText('Ein Abenteuer.')).toBeTruthy();
  expect(about.getByText('Action')).toBeTruthy();
  expect(about.getByText('Einzelspieler')).toBeTruthy();
});

it('puts screenshots into their own section on the game page and keeps the store facts after them', async () => {
  const shots = { ...details, screenshots: ['https://example.invalid/1.jpg', 'https://example.invalid/2.jpg'] };
  render(<App api={createMockApi({ storeDetails: shots, games: [mockGame({ displayTitle: 'Store Game', lastPlayedAt: '2026-12-10T12:00:00Z' })] })} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Zur Spielseite' }));
  const media = within(await screen.findByRole('region', { name: 'Screenshots' }));
  expect(media.getByRole('img', { name: 'Screenshot 1 von 2: Store Game' })).toBeTruthy();
  fireEvent.click(media.getByRole('button', { name: 'Screenshot 2' }));
  expect(media.getByRole('img', { name: 'Screenshot 2 von 2: Store Game' })).toBeTruthy();
  const about = await screen.findByRole('region', { name: 'Über das Spiel' });
  expect(within(about).queryByRole('button', { name: 'Screenshot 1' })).toBeNull();
  // Default order (ADR-0022 sections): screenshots before the store facts.
  expect(screen.getByRole('region', { name: 'Screenshots' }).compareDocumentPosition(about) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});
