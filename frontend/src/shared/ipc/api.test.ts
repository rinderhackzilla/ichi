import { emit } from '@tauri-apps/api/event';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, expect, it } from 'vitest';
import { api } from './api';

afterEach(() => clearMocks());

it('calls the generated commands and unwraps data and errors', async () => {
  const called: unknown[] = [];
  mockIPC((command, args) => {
    called.push([command, args]);
    if (command === 'app_status' || command === 'game_focus_window') return Promise.reject({ code: 'INTERNAL', params: null });
    return command === 'game_launch' ? null : [];
  });
  await expect(api.libraryList()).resolves.toEqual([]);
  await expect(api.adapterStatusList()).resolves.toEqual([]);
  await expect(api.appStatus()).rejects.toEqual({ code: 'INTERNAL', params: null });
  await expect(api.gameLaunch('g1')).resolves.toBeUndefined();
  await expect(api.gameFocusWindow('g1')).rejects.toEqual({ code: 'INTERNAL', params: null });
  expect(called).toEqual([
    ['library_list', {}],
    ['adapter_status_list', {}],
    ['app_status', {}],
    ['game_launch', { gameId: 'g1' }],
    ['game_focus_window', { gameId: 'g1' }],
  ]);
});

it('uses the generated source and onboarding commands with explicit nullable references', async () => {
  const called: unknown[] = [];
  mockIPC((command, args) => {
    called.push([command, args]);
    switch (command) {
      case 'source_list':
        return [];
      case 'source_suggestions':
        return [{ platform: 'steam', detectedRoot: 'D:/Steam' }];
      case 'onboarding_done':
        return true;
      case 'source_rescan':
        return Promise.reject({ code: 'SOURCE_NOT_CONFIGURED', params: null });
      default:
        return null;
    }
  });
  await expect(api.sourceList()).resolves.toEqual([]);
  await expect(api.sourceSuggestions()).resolves.toEqual([{ platform: 'steam', detectedRoot: 'D:/Steam' }]);
  await expect(api.sourcePickFolder('steam')).resolves.toBeNull();
  await api.sourceAdd('steam', 'local', null);
  await api.sourceAdd('steam', 'local', 'folder-ref');
  await api.sourceSetRoot('steam', 'folder-ref');
  await api.sourceSetRoot('steam', null);
  await api.sourceSetEnabled('steam', 'local', false);
  await api.sourceSetEnabled('steam', 'local', true);
  await expect(api.sourceRescan('steam')).rejects.toEqual({ code: 'SOURCE_NOT_CONFIGURED', params: null });
  await api.sourceRemove('steam', false);
  await api.onboardingComplete();
  await expect(api.onboardingDone()).resolves.toBe(true);
  expect(called).toEqual([
    ['source_list', {}],
    ['source_suggestions', {}],
    ['source_pick_folder', { platform: 'steam' }],
    ['source_add', { platform: 'steam', mode: 'local', pickRef: null }],
    ['source_add', { platform: 'steam', mode: 'local', pickRef: 'folder-ref' }],
    ['source_set_root', { platform: 'steam', pickRef: 'folder-ref' }],
    ['source_set_root', { platform: 'steam', pickRef: null }],
    ['source_set_enabled', { platform: 'steam', part: 'local', on: false }],
    ['source_set_enabled', { platform: 'steam', part: 'local', on: true }],
    ['source_rescan', { platform: 'steam' }],
    ['source_remove', { platform: 'steam', deleteCredentials: false }],
    ['onboarding_complete', {}],
    ['onboarding_done', {}],
  ]);
});

it('listens to and unsubscribes from the generated source and library events', async () => {
  mockIPC(() => null, { shouldMockEvents: true });
  const received: string[] = [];
  const unlistenSource = await api.onSourceChanged(() => received.push('source'));
  const unlistenLibrary = await api.onLibraryChanged(() => received.push('library'));
  await emit('source_changed', { platform: 'steam' });
  await emit('library_changed', { gameIds: ['game-1'] });
  await unlistenSource();
  await unlistenLibrary();
  await emit('source_changed', { platform: 'steam' });
  await emit('library_changed', { gameIds: ['game-1'] });
  expect(received).toEqual(['source', 'library']);
});
