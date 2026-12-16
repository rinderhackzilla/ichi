import { fireEvent, render, screen, within } from '@testing-library/react';
import type { ReactElement } from 'react';

/** Renders the app and opens the library page; the desktop start page no longer lists every game. */
/** Quellen live in Settings since concept A (2026-12-15): settings icon in the top bar, then the "Quellen" category. */
export function openSources() {
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Hauptnavigation' })).getByRole('button', { name: /^Einstellungen/ }));
  fireEvent.click(within(screen.getByRole('navigation', { name: 'Einstellungskategorien' })).getByRole('button', { name: 'Quellen' }));
}

/** The platform filter sits behind the "Plattform" menu of the library controls. */
/** The platforms sit in the library's side column on the monitor; the TV has no menu either. Kept for older tests. */
export function openPlatformFilter() {
  const menu = screen.queryByRole('button', { name: /^Plattform/ });
  if (menu && !screen.queryByRole('group', { name: 'Plattformen' })) fireEvent.click(menu);
}

export function renderLibrary(ui: ReactElement) {
  const result = render(ui);
  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  return result;
}
