import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { StoreDetails, StoreFeatured, StoreItem } from '../shared/ipc/api';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { App } from './App';
import { ownedByTitle } from './Discover';
import { clearDetailCache, FEEDBACK_KEY } from './discoverData';

afterEach(() => {
  cleanup();
  clearDetailCache();
  localStorage.clear();
  vi.restoreAllMocks();
});

const item = (appId: number, name: string, over: Partial<StoreItem> = {}): StoreItem => ({
  appId, name, discountPercent: 0, originalPrice: 2000, finalPrice: 2000, currency: 'EUR', image: `https://example.invalid/${appId}.jpg`, ...over,
});
const details = (appId: number, name: string, genres: string[], over: Partial<StoreDetails> = {}): StoreDetails => ({
  appId, name, shortDescription: `Über ${name}.`, developers: ['Studio'], publishers: ['Verlag'], genres,
  features: [], releaseDate: '1. Dez. 2026', comingSoon: false, metacritic: null, recommendations: null,
  headerImage: null, background: null, screenshots: [`https://example.invalid/${appId}-shot.jpg`], isFree: false, price: '20,00 €',
  discountPercent: 0, website: null, ...over,
});
const giveaway = { id: 42, title: 'Gratis Abenteuer', worth: '$19.99', stores: ['Epic Games Store'], endsAt: '2026-12-24T23:59:00Z' };

// The library: Hades long played and a favourite, a farming game played a while. Their Steam pages carry the genres.
const library = [
  mockGame({ gameId: 'hades', displayTitle: 'Hades', playtimeMinutes: 60 * 50, favorite: true, lastPlayedAt: '2026-12-10T12:00:00Z' }),
  mockGame({ gameId: 'farm', displayTitle: 'Hofleben', playtimeMinutes: 60 * 7 }),
];
const catalog: Record<string, StoreDetails | null> = {
  'game:hades': details(1145360, 'Hades', ['Action', 'Indie', 'RPG'], { developers: ['Supergiant Games'] }),
  'game:farm': details(413150, 'Hofleben', ['Simulation', 'Indie'], { developers: ['Kleinstudio'] }),
  'app:10': details(10, 'Zellen', ['Action', 'Indie', 'RPG'], { metacritic: 89, recommendations: 40_000 }),
  'app:11': details(11, 'Klingen', ['Action', 'RPG']),
  'app:12': details(12, 'Gartenjahr', ['Simulation', 'Indie']),
  'app:13': details(13, 'Rennfieber', ['Racing', 'Sports'], { recommendations: 50_000 }),
  'app:14': details(14, 'Bald Action', ['Action', 'Indie'], { comingSoon: true, releaseDate: 'März 2027' }),
  'app:15': details(15, 'Mähdrescher', ['Simulation', 'Indie']),
  'app:16': details(16, 'Gratis Abenteuer', ['Adventure']),
  'app:17': details(17, 'Schatten', ['Action', 'Indie']),
  'app:18': details(18, 'Traktorliebe', ['Simulation', 'Indie']),
  'app:19': details(19, 'Kuhstall', ['Simulation', 'Indie']),
  'app:20': details(20, 'Dolche', ['Action', 'Indie', 'RPG']),
  'app:21': details(21, 'Pfeile', ['Action', 'Indie']),
  'app:22': details(22, 'Feldherr', ['Strategy']),
};
const featured: StoreFeatured = {
  newReleases: [item(10, 'Zellen'), item(12, 'Gartenjahr'), item(15, 'Mähdrescher'), item(18, 'Traktorliebe'), item(19, 'Kuhstall'), item(20, 'Dolche'), item(21, 'Pfeile')],
  specials: [item(11, 'Klingen', { discountPercent: 40, finalPrice: 1200 }), item(16, 'Gratis Abenteuer', { discountPercent: 90, finalPrice: 200 }),
    item(1145360, 'Hades', { discountPercent: 50, finalPrice: 1000 }), item(17, 'Schatten', { discountPercent: 20, finalPrice: 1600 }),
    item(22, 'Feldherr', { discountPercent: 60, finalPrice: 800 })],
  topSellers: [item(13, 'Rennfieber'), item(1145360, 'Hades')],
  comingSoon: [item(14, 'Bald Action')],
};

const openDiscover = async () => {
  fireEvent.click(within(await screen.findByRole('navigation', { name: 'Hauptnavigation' })).getByRole('button', { name: 'Entdecken' }));
  return within(await screen.findByRole('heading', { name: 'Entdecken', level: 1 }).then(heading => heading.closest('.discover-page') as HTMLElement));
};
const personalApi = (over: Parameters<typeof createMockApi>[0] = {}) => createMockApi({
  featured, storeCatalog: catalog, games: library, freeGames: { enabled: true, items: [giveaway] },
  settings: { preferences: { ...defaultPreferences, freeGames: true }, version: '0.1.0', fullscreen: false }, ...over,
});

it('prefers the installed copy when a title is in the library twice', () => {
  const owned = ownedByTitle([
    mockGame({ gameId: 'epic', displayTitle: 'Hit', platform: 'epic', installState: 'notInstalled' }),
    mockGame({ gameId: 'steam', displayTitle: 'HIT', platform: 'steam' }),
  ]);
  expect(owned.get('hit')?.gameId).toBe('steam');
});

it('opens with recommendations for the user, each with its reason, and the taste they come from', async () => {
  const api = personalApi();
  render(<App api={api} />);
  const page = await openDiscover();
  // "Für dich": one rail of equal cards, the strongest match first, each with one line why.
  const forYou = within(document.getElementById('discover-for-you')!);
  const first = await forYou.findByRole('button', { name: 'Zellen: Details' });
  const card = within(first.closest('article')!);
  expect(card.getByText('Weil du Hades spielst')).toBeTruthy();
  const rail = within(forYou.getByRole('list', { name: 'Für dich' }));
  expect(rail.getAllByRole('article').length).toBeGreaterThan(1);
  // Never something the user owns, something not out yet, or a giveaway.
  for (const name of ['Hades', 'Bald Action', 'Gratis Abenteuer']) expect(rail.queryByRole('article', { name })).toBeNull();
  fireEvent.click(card.getByRole('button', { name: 'Im Steam Store: Zellen' }));
  expect(api.calls.at(-1)).toEqual(['storeOpen', 10]);

  // The taste waits behind one button beside "Für dich": genres from the Steam pages of the library games.
  expect(page.queryByRole('region', { name: 'Dein Geschmack' })).toBeNull();
  fireEvent.click(page.getByRole('button', { name: 'Geschmack anpassen' }));
  const taste = within(page.getByRole('region', { name: 'Dein Geschmack' }));
  expect([...document.querySelectorAll('.taste-genre-name')].map(entry => entry.textContent)).toEqual(['Indie', 'Action', 'RPG', 'Simulation']);
  expect(taste.getByText('Aus 2 Spielen')).toBeTruthy();

  // Open: Für dich, one "Weil du … spielst", wishlist, deals, free games. The rest waits under "Mehr entdecken".
  expect(page.queryByRole('region', { name: 'Steam-Charts' })).toBeNull();
  expect(page.queryByRole('region', { name: 'Mal was anderes' })).toBeNull();
  fireEvent.click(page.getByRole('button', { name: /Mehr entdecken/ }));
  // "Weil du X spielst" never opens with X itself; the user's genres, something different, new and soon.
  const because = within(page.getByRole('region', { name: 'Weil du Hofleben spielst' }));
  expect(because.queryByRole('article', { name: 'Hofleben' })).toBeNull();
  expect(because.getAllByRole('article').length).toBeGreaterThan(0);
  expect(within(page.getByRole('region', { name: 'Mal was anderes' })).getByText('Neu für dich: Racing und Sports')).toBeTruthy();
  expect(within(page.getByRole('region', { name: 'Erscheint bald' })).getByText('März 2027')).toBeTruthy();
  const charts = within(page.getByRole('region', { name: 'Steam-Charts' }));
  expect(charts.getByText('Allgemein, nicht persönlich')).toBeTruthy();
  expect(within(charts.getByRole('button', { name: /Hades/ })).getByText('In deiner Bibliothek')).toBeTruthy();
  expect(within(charts.getByRole('button', { name: /Rennfieber/ })).getByText('Für dich')).toBeTruthy();

  // Offers: the giveaway stays with the free games, the owned game is not offered.
  const deals = within(within(page.getByRole('region', { name: 'Angebote' })).getByRole('list', { name: 'Steam-Angebote' }));
  expect(deals.getByRole('article', { name: 'Feldherr' })).toBeTruthy();
  expect(deals.getAllByText('−60 %').length).toBeGreaterThan(0);
  expect(deals.queryByRole('article', { name: 'Hades' })).toBeNull();
  expect(deals.queryByRole('article', { name: 'Gratis Abenteuer' })).toBeNull();
  expect(page.getByRole('region', { name: 'Gerade gratis' })).toBeTruthy();

  expect(page.getByRole('button', { name: 'Weniger zeigen' }).getAttribute('aria-expanded')).toBe('true');
  expect(page.getByText(/ICHI verkauft nichts/)).toBeTruthy();
});

it('learns from the answers: not interested removes, the wishlist keeps, a genre can be muted, and it lasts', async () => {
  const api = personalApi();
  const { unmount } = render(<App api={api} />);
  const page = await openDiscover();
  const forYou = within(document.getElementById('discover-for-you')!);
  await forYou.findByRole('button', { name: 'Zellen: Details' });
  // The answers sit on the artwork and keep their place; pressing one only changes its state.
  const interested = page.getAllByRole('button', { name: 'Interessiert mich: Zellen' })[0];
  fireEvent.click(interested);
  await waitFor(() => expect(page.getAllByRole('button', { name: 'Interessiert mich: Zellen' })[0].getAttribute('aria-pressed')).toBe('true'));

  fireEvent.click(page.getAllByRole('button', { name: 'Nicht interessiert: Zellen' })[0]);
  await waitFor(() => expect(page.queryAllByRole('article', { name: 'Zellen' })).toHaveLength(0));
  expect(page.getByRole('button', { name: '1 ausgeblendet · wieder zeigen' })).toBeTruthy();
  fireEvent.click(page.getByRole('button', { name: 'Geschmack anpassen' }));

  const next = forYou.getAllByRole('article')[0].getAttribute('aria-label')!;
  fireEvent.click(forYou.getByRole('button', { name: `Wunschliste: ${next}` }));
  const wish = within(page.getByRole('region', { name: 'Deine Wunschliste' }));
  expect(await wish.findByRole('article', { name: next })).toBeTruthy();
  expect(wish.getByText('Steam-Konto nicht verbunden, nur ICHI')).toBeTruthy();

  fireEvent.click(page.getByRole('button', { name: /Mehr entdecken/ }));
  const simulation = page.getByRole('button', { name: /^Simulation: normal/ });
  fireEvent.click(simulation);
  fireEvent.click(page.getByRole('button', { name: /^Simulation: mehr davon/ }));
  await waitFor(() => expect(page.getByRole('button', { name: /^Simulation: weniger/ })).toBeTruthy());
  expect(document.querySelector('.taste-chip[data-adjusted=less] .taste-genre-name')?.textContent).toBe('Simulation');

  const stored = JSON.parse(localStorage.getItem(FEEDBACK_KEY)!);
  expect(stored).toMatchObject({ dismissed: [10], less: ['Simulation'] });
  expect(stored.wishlist.map((entry: { name: string }) => entry.name)).toEqual([next]);

  // A new visit remembers it; the restore button brings the dismissed game back.
  unmount();
  render(<App api={api} />);
  const again = await openDiscover();
  expect(await within(again.getByRole('region', { name: 'Deine Wunschliste' })).findByRole('article', { name: next })).toBeTruthy();
  fireEvent.click(await again.findByRole('button', { name: '1 ausgeblendet · wieder zeigen' }));
  expect((await again.findAllByRole('article', { name: 'Zellen' })).length).toBeGreaterThan(0);
});

it('shows the Steam wishlist beside the ICHI one and says when it is private', async () => {
  const api = personalApi({ steamWishlist: [{ appId: 22, priority: 1, addedAt: null }] });
  render(<App api={api} />);
  const page = await openDiscover();
  const wish = within(page.getByRole('region', { name: 'Deine Wunschliste' }));
  const card = within(await wish.findByRole('article', { name: 'Feldherr' }));
  expect(card.getByText('Steam')).toBeTruthy();
  expect(wish.getByText('Steam und in ICHI gemerkt')).toBeTruthy();
  // A wished game is not recommended again.
  await within(document.getElementById('discover-for-you')!).findByRole('button', { name: 'Zellen: Details' });
  expect(page.getAllByRole('article', { name: 'Feldherr' })).toHaveLength(1);
  cleanup();

  const hidden = personalApi({ steamWishlist: Object.assign(new Error('private'), { code: 'ACCOUNT_PROFILE_PRIVATE', params: {} }) });
  vi.spyOn(console, 'error').mockImplementation(() => {});
  render(<App api={hidden} />);
  const other = await openDiscover();
  expect(await other.findByText('Steam-Wunschliste privat, daher nicht lesbar')).toBeTruthy();
});

it('says plainly when there is no taste yet and still shows what is new and the charts', async () => {
  const api = personalApi({ games: [mockGame({ gameId: 'fresh', displayTitle: 'Nie gespielt' })] });
  render(<App api={api} />);
  const page = await openDiscover();
  expect(await page.findByRole('heading', { name: 'Noch kein Geschmacksprofil' })).toBeTruthy();
  expect(page.getByText(/markiere Favoriten/)).toBeTruthy();
  expect(page.queryByRole('button', { name: 'Geschmack anpassen' })).toBeNull();
  expect(page.queryByText(/Weil du/)).toBeNull();
  fireEvent.click(await page.findByRole('button', { name: /Mehr entdecken/ }));
  expect(await page.findByRole('region', { name: 'Neu bei Steam' })).toBeTruthy();
  expect(page.getByRole('region', { name: 'Steam-Charts' })).toBeTruthy();
});

it('names the library games without a Steam page instead of guessing their genres', async () => {
  const api = personalApi({ storeCatalog: { ...catalog, 'game:farm': null } });
  render(<App api={api} />);
  const page = await openDiscover();
  fireEvent.click(await page.findByRole('button', { name: 'Geschmack anpassen' }));
  const taste = within(page.getByRole('region', { name: 'Dein Geschmack' }));
  const basis = taste.getByText(/1 ohne Steam-Seite/);
  expect(basis.getAttribute('title')).toMatch(/Ohne Steam-Seite: Hofleben/);
  expect([...document.querySelectorAll('.taste-genre-name')].map(entry => entry.textContent)).not.toContain('Simulation');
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
  const api = personalApi();
  const load = vi.spyOn(api.store, 'featured').mockRejectedValue(new Error('offline'));
  vi.spyOn(console, 'error').mockImplementation(() => {});
  render(<App api={api} />);
  const page = await openDiscover();
  const retry = await page.findByRole('button', { name: 'Erneut versuchen' });
  expect(page.getByText(/Deine Bibliothek ist davon nicht betroffen/)).toBeTruthy();
  load.mockResolvedValue(featured);
  fireEvent.click(retry);
  expect(await page.findByRole('region', { name: 'Angebote' })).toBeTruthy();
  expect(load.mock.calls.length).toBeGreaterThanOrEqual(2);
});

it('keeps recommendations off when the Steam Store is switched off, and says why', async () => {
  const api = personalApi({ settings: { preferences: { ...defaultPreferences, showStore: false, freeGames: true }, version: '0.1.0', fullscreen: false } });
  const storeDetails = vi.spyOn(api.store, 'details');
  render(<App api={api} />);
  const page = await openDiscover();
  expect(page.getByText(/Persönliche Empfehlungen brauchen den Steam Store/)).toBeTruthy();
  expect(await page.findByRole('region', { name: 'Gerade gratis' })).toBeTruthy();
  expect(page.getByRole('region', { name: 'Überrasch mich' })).toBeTruthy();
  expect(storeDetails).not.toHaveBeenCalled();
});

it('leads from a store app the user owns to its game page and back to Discover', async () => {
  const api = personalApi({ storeDetails: details(1145360, 'Hades', ['Action']) });
  render(<App api={api} />);
  const page = await openDiscover();
  fireEvent.click(await page.findByRole('button', { name: /Mehr entdecken/ }));
  fireEvent.click(within(await page.findByRole('region', { name: 'Steam-Charts' })).getByRole('button', { name: /Hades/ }));
  const app = within(await screen.findByRole('region', { name: 'Hades' }));
  expect(app.getByText('Aus dem Steam Store')).toBeTruthy();
  fireEvent.click(app.getByRole('button', { name: 'Zur Spielseite' }));
  expect((await screen.findAllByRole('button', { name: 'Spielen' })).length).toBeGreaterThan(0);
  fireEvent.click(screen.getAllByRole('button', { name: 'Zurück' })[0]);
  expect(await screen.findByRole('region', { name: 'Hades' })).toBeTruthy();
  fireEvent.click(within(screen.getByRole('region', { name: 'Hades' })).getByRole('button', { name: 'Zurück' }));
  expect(await screen.findByRole('heading', { name: 'Entdecken', level: 1 })).toBeTruthy();
});

it('gives the TV its own layout: rails and the charts as numbered tiles', async () => {
  const api = personalApi({ settings: { preferences: { ...defaultPreferences, freeGames: true }, version: '0.1.0', fullscreen: true } });
  render(<App api={api} />);
  await waitFor(() => expect(document.querySelector('.fullscreen-shell')).toBeTruthy());
  await screen.findAllByText('Hades');
  const page = await openDiscover();
  fireEvent.click(await page.findByRole('button', { name: /Mehr entdecken/ }));
  const charts = within(await page.findByRole('region', { name: 'Steam-Charts' }));
  expect(charts.getByRole('button', { name: /Platz 1.*Rennfieber/ })).toBeTruthy();
  expect(document.querySelector('.discover-page')?.getAttribute('data-layout')).toBe('tv');
  expect(document.querySelector('.discover-chart-tv')).toBeTruthy();
  expect(document.querySelectorAll('.fullscreen-shell .discover-page .rec-rail').length).toBeGreaterThan(0);
});
