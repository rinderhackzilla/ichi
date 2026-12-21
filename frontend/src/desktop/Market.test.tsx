import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { StoreDetails } from '../shared/ipc/api';
import { createMockApi } from '../shared/ipc/mock';
import { MarketPanel } from './Market';

afterEach(cleanup);

const steam = {
  appId: 7, name: 'Game', shortDescription: null, developers: [], publishers: [], genres: [], features: [], releaseDate: null,
  comingSoon: false, metacritic: null, recommendations: null, headerImage: null, background: null, screenshots: [],
  isFree: false, price: '19,99 €', discountPercent: 20, originalPrice: null, finalPrice: null, currency: null, website: null,
} satisfies StoreDetails;

it('shows the Steam price and links every store offer', async () => {
  const api = createMockApi({
    storeDetails: steam,
    market: { enabled: true, steamAppId: 7, currentPlayers: 1200, prices: {
      title: 'Game', currency: 'USD', historicLowCents: 999, historicLowAt: null,
      deals: [
        { store: 'GOG', dealId: 'g%3D', priceCents: 1240, retailCents: 2499, savingsPercent: 50 },
        { store: 'Steam', dealId: 'a1', priceCents: 2499, retailCents: 2499, savingsPercent: 0 },
      ],
    } },
  });
  const openDeal = vi.spyOn(api.store, 'openDeal');
  const openStore = vi.spyOn(api.store, 'open');
  render(<MarketPanel api={api} target={{ gameId: 'g' }} />);
  const panel = within(await screen.findByRole('region', { name: 'Marktdaten' }));
  expect(await panel.findByText('19,99 €')).toBeTruthy();
  fireEvent.click(panel.getByRole('button', { name: 'Im Steam Store öffnen' }));
  expect(openStore).toHaveBeenCalledWith(7);
  fireEvent.click(within(panel.getByRole('table')).getByRole('button', { name: 'GOG' }));
  expect(openDeal).toHaveBeenCalledWith('g%3D');
  fireEvent.click(within(panel.getByRole('table')).getByRole('button', { name: 'Steam' }));
  expect(openDeal).toHaveBeenLastCalledWith('a1');
});
