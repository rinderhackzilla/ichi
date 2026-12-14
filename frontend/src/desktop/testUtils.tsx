import { fireEvent, render, screen } from '@testing-library/react';
import type { ReactElement } from 'react';

/** Renders the app and opens the library page; the desktop start page no longer lists every game. */
export function renderLibrary(ui: ReactElement) {
  const result = render(ui);
  fireEvent.click(screen.getByRole('button', { name: 'Bibliothek' }));
  return result;
}
