import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { StoreDetails, StoreItem } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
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
  specials: [item(1, 'Deal A'), item(2, 'Deal B'), item(3, 'Deal C')],
  topSellers: [item(7, 'Store Game', { discountPercent: 0, finalPrice: 0 })],
  newReleases: [], comingSoon: [],
};

it('starts with recent games and Steam deals instead of the whole library', async () => {
  render(<App api={createMockApi({ featured, storeDetails: details, games: [
    mockGame({ gameId: 'played', displayTitle: 'Gespielt', lastPlayedAt: '2026-12-10T12:00:00Z' }),
    mockGame({ gameId: 'other', displayTitle: 'Nie gespielt' }),
  ] })} />);
  const hero = within(await screen.findByRole('region', { name: 'Hervorgehobenes Spiel' }));
  expect(hero.getByRole('heading', { name: 'Gespielt' })).toBeTruthy();
  expect(await hero.findByText('Ein Abenteuer.')).toBeTruthy();
  expect(screen.queryByRole('list', { name: 'Alle Spiele' })).toBeNull();
  expect(within(screen.getByRole('region', { name: 'Steam-Angebote' })).getAllByRole('button')).toHaveLength(3);

  const store = within(screen.getByRole('region', { name: 'Steam Store' }));
  expect(store.getByText('Kostenlos')).toBeTruthy();
  fireEvent.click(store.getByRole('tab', { name: 'Angebote' }));
  expect(store.getByText('Deal A')).toBeTruthy();
  fireEvent.click(store.getByRole('tab', { name: 'Demnächst' }));
  expect(store.queryByText('Store Game')).toBeNull();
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
  expect(await screen.findByRole('heading', { name: 'Steam Store' })).toBeTruthy();
});

it('adds Steam store facts to a library game page', async () => {
  render(<App api={createMockApi({ storeDetails: details, games: [mockGame({ displayTitle: 'Store Game', lastPlayedAt: '2026-12-10T12:00:00Z' })] })} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Details' }));
  const about = within(await screen.findByRole('region', { name: 'Über das Spiel' }));
  expect(about.getByText('Ein Abenteuer.')).toBeTruthy();
  expect(about.getByText('Action')).toBeTruthy();
  expect(about.getByText('Einzelspieler')).toBeTruthy();
});
