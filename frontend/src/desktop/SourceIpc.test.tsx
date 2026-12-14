import { emit } from '@tauri-apps/api/event';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { act, cleanup, fireEvent, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { api } from '../shared/ipc/api';
import { mockGame, mockOtherSource, mockSource } from '../shared/ipc/mock';
import { defaultPreferences } from '../shared/settings';
import { App } from './App';
import { renderLibrary } from './testUtils';

afterEach(async () => {
  await act(async () => cleanup());
  clearMocks();
});

it('loads source suggestions, persists onboarding, and reloads through both Tauri events', async () => {
  const calls: string[] = [];
  let onboardingDone = false;
  let source = mockOtherSource('steam', { suggested: true, detectedRoot: 'D:/Steam' });
  let games = [mockGame({ playtimeMinutes: 7, playtimeSource: 'ichi' })];
  mockIPC((command, args) => {
    calls.push(command);
    switch (command) {
      case 'source_list':
        return [source];
      case 'source_suggestions':
        return source.suggested ? [{ platform: 'steam', detectedRoot: 'D:/Steam' }] : [];
      case 'source_add':
        expect(args).toEqual({ platform: 'steam', mode: 'local', pickRef: null });
        source = mockSource();
        return null;
      case 'source_rescan':
        return Promise.reject({ code: 'SOURCE_NOT_CONFIGURED', params: null });
      case 'adapter_status_list':
        return [];
      case 'library_list':
        return source.localEnabled ? games : [];
      case 'app_status':
        return { dbReadOnly: false, dbReadOnlyReason: null };
      case 'settings_get':
        return { preferences: defaultPreferences, version: '0.1.0', fullscreen: false };
      case 'onboarding_done':
        return onboardingDone;
      case 'onboarding_complete':
        onboardingDone = true;
        return null;
      default:
        throw new Error(`Unexpected IPC command: ${command}`);
    }
  }, { shouldMockEvents: true });

  const first = renderLibrary(<App api={api} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Hinzufügen: Steam' }));
  expect(await screen.findByText('hinzugefügt · 1 Spiel')).toBeTruthy();
  expect(calls).toContain('source_suggestions');
  fireEvent.click(screen.getByRole('button', { name: 'Weiter zur Bibliothek' }));
  fireEvent.click(await screen.findByRole('button', { name: /Beispielspiel/ }));
  expect(screen.getByText('7 min · in ICHI erfasst')).toBeTruthy();
  expect(screen.queryByText(/laut Steam/)).toBeNull();

  games = [mockGame({ playtimeMinutes: 0, playtimeSource: 'platform', playtimePlatform: null })];
  await act(() => emit('library_changed', { gameIds: ['mock-1'] }));
  expect(await screen.findByText('0 Min')).toBeTruthy();
  expect(screen.queryByText(/laut Steam/)).toBeNull();

  games = [mockGame({ playtimeMinutes: 0, playtimeSource: 'platform', playtimePlatform: 'steam' })];
  await act(() => emit('library_changed', { gameIds: ['mock-1'] }));
  expect(await screen.findByText('0 Min · laut Steam')).toBeTruthy();
  expect(screen.queryByText(/in ICHI erfasst/)).toBeNull();

  fireEvent.click(screen.getByRole('button', { name: 'Quellen' }));
  fireEvent.click(within(screen.getByRole('region', { name: 'Hinzugefügt' })).getByRole('button', { name: 'Erneut einlesen' }));
  expect(await screen.findByText(/Steam ist nicht als aktive Quelle eingerichtet/)).toBeTruthy();
  source = mockSource({ localEnabled: false });
  await act(() => emit('source_changed', { platform: 'steam' }));
  expect(await screen.findByText('Ausgeschaltet')).toBeTruthy();

  first.unmount();
  renderLibrary(<App api={api} />);
  await screen.findByRole('heading', { name: 'Keine Quelle aktiv' });
  expect(screen.queryByText('Willkommen bei ICHI')).toBeNull();
});
