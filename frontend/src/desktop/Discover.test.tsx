import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { StoreDetails, StoreItem } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { App } from './App';
import { ownedByTitle, planDiscover } from './Discover';

afterEach(cleanup);

const item = (appId: number, name: string, over: Partial<StoreItem> = {}): StoreItem => ({
  appId, name, discountPercent: 0, originalPrice: 2000, finalPrice: 2000, currency: 'EUR', image: `https://example.invalid/${appId}.jpg`, ...over,
});
const details = (appId: number, name: string): StoreDetails => ({
  appId, name, shortDescription: `Über ${name}.`, developers: ['Studio'], publishers: ['Verlag'], genres: ['Action', 'RPG'],
  features: [], releaseDate: '1. Dez. 2026', comingSoon: false, metacritic: null, recommendations: null,
  headerImage: null, background: null, screenshots: [`https://example.invalid/${appId}-shot.jpg`], isFree: false, price: '20,00 €',
  discountPercent: 0, website: null,
});
const giveaway = { id: 42, title: 'Gratis Abenteuer', worth: '$19.99', stores: ['Epic Games Store'], endsAt: '2026-12-24T23:59:00Z' };

const featured = {
  // "Neu A" is new and on sale at once, "Hit" a top seller and on sale, "Gratis Abenteuer" a Steam deal and a giveaway.
  newReleases: [item(1, 'Neu A'), item(2, 'Neu B'), item(3, 'Neu C', { image: null })],
  specials: [item(1, 'Neu A', { discountPercent: 25, finalPrice: 1500 }), item(4, 'Deal D', { discountPercent: 50, finalPrice: 1000 }),
    item(5, 'Hit', { discountPercent: 10, finalPrice: 1800 }), item(6, 'Gratis Abenteuer', { discountPercent: 90, finalPrice: 200 })],
  topSellers: [item(5, 'Hit'), item(7, 'Mein Spiel')],
  comingSoon: [item(8, 'Bald da'), item(2, 'Neu B')],
};

it('splits the Steam lists so that every app appears once, keeps the chart order and leaves giveaways to the free games', () => {
  const owned = ownedByTitle([mockGame({ gameId: 'mine', displayTitle: 'Mein Spiel' }), mockGame({ gameId: 'new-a', displayTitle: 'Neu A' })]);
  const plan = planDiscover(featured, owned, [giveaway]);
  expect(plan.topSellers.map(entry => entry.name)).toEqual(['Hit', 'Mein Spiel']);
  // The stage only features games with artwork that are not in the library yet, new releases and deals in turn.
  expect(plan.spotlight.map(spot => [spot.item.name, spot.category])).toEqual([['Neu B', 'newReleases'], ['Deal D', 'specials']]);
  expect(plan.newReleases.map(entry => entry.name)).toEqual(['Neu A', 'Neu C']);
  expect(plan.specials.map(entry => entry.name)).toEqual([]);
  expect(plan.comingSoon.map(entry => entry.name)).toEqual(['Bald da']);
  const all = [...plan.spotlight.map(spot => spot.item), ...plan.topSellers, ...plan.newReleases, ...plan.specials, ...plan.comingSoon];
  expect(new Set(all.map(entry => entry.appId)).size).toBe(all.length);
});

it('prefers the installed copy when a title is in the library twice', () => {
  const owned = ownedByTitle([
    mockGame({ gameId: 'epic', displayTitle: 'Hit', platform: 'epic', installState: 'notInstalled' }),
    mockGame({ gameId: 'steam', displayTitle: 'HIT', platform: 'steam' }),
  ]);
  expect(owned.get('hit')?.gameId).toBe('steam');
});

const openDiscover = async () => {
  fireEvent.click(within(await screen.findByRole('navigation', { name: 'Hauptnavigation' })).getByRole('button', { name: 'Entdecken' }));
  return within(await screen.findByRole('heading', { name: 'Entdecken', level: 1 }).then(heading => heading.closest('.discover-page') as HTMLElement));
};

it('shows Discover as one page: a featured game, the sections, the library pick and the Steam credit', async () => {
  const api = createMockApi({
    featured, storeDetails: details(2, 'Neu B'), freeGames: { enabled: true, items: [giveaway] },
    games: [mockGame({ gameId: 'mine', displayTitle: 'Mein Spiel', lastPlayedAt: '2026-12-10T12:00:00Z' })],
    settings: { preferences: { ...defaultPreferences, freeGames: true }, version: '0.1.0', fullscreen: false },
  });
  render(<App api={api} />);
  const page = await openDiscover();

  expect(page.getByText('Charts und Angebote aus dem Steam Store')).toBeTruthy();
  // Featured: new releases and deals in turn, never twice ("Neu A" is both) and never a top seller ("Hit").
  expect(await page.findByRole('heading', { name: 'Neu A', level: 2 })).toBeTruthy();
  expect(page.getByRole('group', { name: 'Vorgestellte Spiele' }).querySelectorAll('button')).toHaveLength(3);
  fireEvent.click(page.getByRole('button', { name: /2 von 3: Neu B/ }));
  expect(page.getByText('Neuerscheinung')).toBeTruthy();
  expect(await page.findByText('Über Neu B.')).toBeTruthy();
  expect(page.getByText('Action, RPG · Studio · 1. Dez. 2026')).toBeTruthy();
  fireEvent.click(page.getByRole('button', { name: 'Im Steam Store öffnen' }));
  expect(api.calls.at(-1)).toEqual(['storeOpen', 2]);
  fireEvent.click(page.getByRole('button', { name: /3 von 3: Deal D/ }));
  expect(page.getByText('Angebot · −50 %')).toBeTruthy();

  const jump = within(page.getByRole('navigation', { name: 'Abschnitte' }));
  expect(jump.getAllByRole('button').map(button => button.textContent)).toEqual(['Neuerscheinungen', 'Topseller', 'Angebote', 'Demnächst']);

  // The chart marks what the user already owns with ICHI's own mark instead of a price.
  const chart = within(page.getByRole('region', { name: 'Topseller' }));
  expect(within(chart.getByRole('button', { name: /Mein Spiel/ })).getByText('In deiner Bibliothek')).toBeTruthy();
  expect(chart.getByLabelText('Platz 1')).toBeTruthy();

  // One offers area: the giveaway stays with the free games and is not offered again as a Steam deal.
  const offers = within(page.getByRole('region', { name: 'Angebote' }));
  expect(offers.getByRole('region', { name: 'Gerade gratis' })).toBeTruthy();
  expect(offers.queryByRole('list', { name: 'Steam-Angebote' })).toBeNull();
  expect(page.getAllByText('Gratis Abenteuer')).toHaveLength(1);
  fireEvent.click(offers.getByRole('button', { name: /Gratis Abenteuer/ }));
  expect(api.calls.at(-1)).toEqual(['openFreeGame', 42]);

  const pick = within(page.getByRole('region', { name: 'Überrasch mich' }));
  expect(pick.getByText('Aus deiner Bibliothek · Überrasch mich')).toBeTruthy();
  expect(pick.getByRole('heading', { name: 'Mein Spiel' })).toBeTruthy();
  expect(page.getByText(/ICHI verkauft nichts/)).toBeTruthy();

  // Every app once (the drawn name on a capsule without artwork is decoration, hidden from screen readers).
  for (const name of ['Deal D', 'Neu C', 'Hit', 'Bald da']) expect(page.getAllByText(name, { ignore: '.capsule-name' })).toHaveLength(1);
});

it('rolls another library game for "Überrasch mich" and starts it through its launcher', async () => {
  const api = createMockApi({
    featured, storeDetails: null,
    games: [mockGame({ gameId: 'a', displayTitle: 'Alpha', lastPlayedAt: '2026-12-10T12:00:00Z' }), mockGame({ gameId: 'b', displayTitle: 'Beta' })],
  });
  const launch = vi.spyOn(api, 'gameLaunch');
  render(<App api={api} />);
  const page = await openDiscover();
  const pick = within(page.getByRole('region', { name: 'Überrasch mich' }));
  const first = pick.getByRole('heading', { level: 2 }).textContent;
  fireEvent.click(pick.getByRole('button', { name: 'Anderes Spiel' }));
  await waitFor(() => expect(pick.getByRole('heading', { level: 2 }).textContent).not.toBe(first));
  fireEvent.click(pick.getByRole('button', { name: 'Spielen' }));
  await waitFor(() => expect(launch).toHaveBeenCalled());
});

it('tells when the Steam Store is not reachable and asks again on request', async () => {
  const api = createMockApi({ featured, games: [mockGame({ lastPlayedAt: '2026-12-10T12:00:00Z' })] });
  const load = vi.spyOn(api.store, 'featured').mockRejectedValue(new Error('offline'));
  vi.spyOn(console, 'error').mockImplementation(() => {});
  render(<App api={api} />);
  const page = await openDiscover();
  const retry = await page.findByRole('button', { name: 'Erneut versuchen' });
  expect(page.getByText(/Deine Bibliothek ist davon nicht betroffen/)).toBeTruthy();
  load.mockResolvedValue(featured);
  fireEvent.click(retry);
  expect(await page.findByRole('region', { name: 'Topseller' })).toBeTruthy();
  expect(load.mock.calls.length).toBeGreaterThanOrEqual(2);
});

it('leads from a store app the user owns to its game page and back to Discover', async () => {
  const api = createMockApi({
    featured, storeDetails: details(7, 'Mein Spiel'),
    games: [mockGame({ gameId: 'mine', displayTitle: 'Mein Spiel', lastPlayedAt: '2026-12-10T12:00:00Z' })],
  });
  render(<App api={api} />);
  const page = await openDiscover();
  fireEvent.click(within(page.getByRole('region', { name: 'Topseller' })).getByRole('button', { name: /Mein Spiel/ }));
  const app = within(await screen.findByRole('region', { name: 'Mein Spiel' }));
  expect(app.getByText('Aus dem Steam Store')).toBeTruthy();
  fireEvent.click(app.getByRole('button', { name: 'Zur Spielseite' }));
  expect((await screen.findAllByRole('button', { name: 'Spielen' })).length).toBeGreaterThan(0);
  fireEvent.click(screen.getAllByRole('button', { name: 'Zurück' })[0]);
  expect(await screen.findByRole('region', { name: 'Mein Spiel' })).toBeTruthy();
  fireEvent.click(within(screen.getByRole('region', { name: 'Mein Spiel' })).getByRole('button', { name: 'Zurück' }));
  expect(await screen.findByRole('heading', { name: 'Entdecken', level: 1 })).toBeTruthy();
});

it('gives the TV its own layout: rails only, the top sellers as numbered tiles, no jump row', async () => {
  const api = createMockApi({
    featured, storeDetails: null, freeGames: { enabled: true, items: [giveaway] },
    games: [mockGame({ gameId: 'mine', displayTitle: 'Mein Spiel', lastPlayedAt: '2026-12-10T12:00:00Z' })],
    settings: { preferences: { ...defaultPreferences, freeGames: true }, version: '0.1.0', fullscreen: true },
  });
  render(<App api={api} />);
  await waitFor(() => expect(document.querySelector('.fullscreen-shell')).toBeTruthy());
  await screen.findAllByText('Mein Spiel');
  const page = await openDiscover();
  expect(page.queryByRole('navigation', { name: 'Abschnitte' })).toBeNull();
  const top = within(page.getByRole('region', { name: 'Topseller' }));
  expect(top.getByRole('button', { name: /Platz 1.*Hit/ })).toBeTruthy();
  expect(within(top.getByRole('button', { name: /Mein Spiel/ })).getByText('In deiner Bibliothek')).toBeTruthy();
  expect(document.querySelector('.discover-page')?.getAttribute('data-layout')).toBe('tv');
  expect(document.querySelector('.discover-chart')).toBeNull();
});
