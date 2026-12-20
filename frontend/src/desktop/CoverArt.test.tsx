import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { createMockApi, mockGame } from '../shared/ipc/mock';
import { App } from './App';
import { CoverArt, GameTitle, HeroArt } from './CoverArt';
import { renderLibrary } from './testUtils';

afterEach(cleanup);

it('renders a Steam thumbnail and Epic placeholder in the library and on Home', async () => {
  const steam = mockGame({ gameId: 'steam', displayTitle: 'Steam-Spiel', coverId: 'stored-cover' });
  const epic = mockGame({ gameId: 'epic', displayTitle: 'Epic-Spiel', platform: 'epic' });
  renderLibrary(<App api={createMockApi({ games: [steam, epic] })} />);

  const steamRow = await screen.findByRole('button', { name: /Steam-Spiel/ });
  expect(steamRow.querySelector('img')?.getAttribute('src')).toBe('http://ichi-img.localhost/stored-cover/w300');
  expect(screen.getByRole('button', { name: /Epic-Spiel/ }).querySelector('.cover-fallback')).toBeTruthy();

  // Big Picture Home shows wide tiles: a game with only a cover stands on its blurred cover, one without art on a tint.
  fireEvent.click(await screen.findByRole('button', { name: 'Fullscreen' }));
  const row = await screen.findByRole('region', { name: 'Installiert' });
  const steamTile = row.querySelector<HTMLElement>('.bp-tile[data-game-id="steam"]')!;
  expect(steamTile.querySelector('.hero-from-cover img')?.getAttribute('src')).toBe('http://ichi-img.localhost/stored-cover/original');
  const epicTile = row.querySelector<HTMLElement>('.bp-tile[data-game-id="epic"]')!;
  expect(epicTile.querySelector('.hero-fallback')).toBeTruthy();
  expect(epicTile.querySelector('img')).toBeNull();
});

it('falls back after an image error and can load a different cover', () => {
  const { container, rerender } = render(<CoverArt coverId="missing" />);
  fireEvent.error(container.querySelector('img')!);
  expect(container.querySelector('img')?.getAttribute('src')).toBe('http://ichi-img.localhost/missing/original');
  fireEvent.error(container.querySelector('img')!);
  expect(container.querySelector('.cover-fallback')).toBeTruthy();
  expect(container.querySelector('img')).toBeNull();
  rerender(<CoverArt coverId="replacement" />);
  expect(container.querySelector('img')?.getAttribute('src')).toBe('http://ichi-img.localhost/replacement/w300');
});

it('uses a stored cover after the backdrop fails and falls back to a gradient if neither loads', () => {
  const { container } = render(<HeroArt heroId="backdrop" coverId="cover" />);
  fireEvent.error(container.querySelector('img')!);
  fireEvent.error(container.querySelector('img')!);
  const cover = container.querySelector('.hero-from-cover img');
  expect(cover?.getAttribute('src')).toBe('http://ichi-img.localhost/cover/original');
  fireEvent.error(cover!);
  fireEvent.error(container.querySelector('img')!);
  expect(container.querySelector('.hero-fallback')).toBeTruthy();
  expect(container.querySelector('img')).toBeNull();
});

it('replaces the visible heading with its logo and retains the accessible game title', () => {
  const { rerender } = render(<GameTitle title="Testspiel" logoId="wordmark" as="h2" />);
  const heading = screen.getByRole('heading', { name: 'Testspiel' });
  const image = heading.querySelector('img')!;
  expect(image.getAttribute('src')).toBe('http://ichi-img.localhost/wordmark/original');
  expect(image.hidden).toBe(true);
  fireEvent.load(image);
  expect(image.hidden).toBe(false);
  expect(heading.querySelector('.sr-only')?.textContent).toBe('Testspiel');
  expect(screen.getByRole('heading', { name: 'Testspiel' })).toBe(heading);
  rerender(<GameTitle title="Testspiel" logoId="missing" as="h2" />);
  fireEvent.error(heading.querySelector('img')!);
  expect(heading.querySelector('img')).toBeNull();
  expect(heading.querySelector('.sr-only')).toBeNull();
  expect(heading.textContent).toBe('Testspiel');
});
