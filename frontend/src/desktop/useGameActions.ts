import { useCallback, useEffect, useRef, useState } from 'react';
import { formatDuration, sourceName, useI18n } from '../shared/i18n';
import type { Api, ErrorCode, GameDto, SessionEnded } from '../shared/ipc/api';
import { playUiSound } from '../shared/sounds';

export interface Toast {
  id: number;
  text: string;
  /** "played" is announced by the status region instead, so the toast itself is hidden from screen readers. */
  kind: 'info' | 'played';
  detailsFor?: string;
  action?: { label: string; run: () => void };
}

const codeOf = (error: unknown) => (error as { code?: ErrorCode } | null)?.code ?? null;
// GOG games start through GOG Galaxy (S5), so texts name the launcher, not the store.
export const launcherOf = (game: GameDto) => (game.platform === 'local' ? null : game.platform === 'gog' ? 'GOG Galaxy' : sourceName[game.platform]);

/** Platforms whose launcher can show an owned game's page (S: "In … installieren"). ICHI never installs itself. */
export const installablePlatforms: ReadonlySet<GameDto['platform']> = new Set(['steam', 'epic', 'gog']);
export const canOpenInstallPage = (game: GameDto) => game.status === 'notInstalled' && !game.isTechnical && installablePlatforms.has(game.platform);

/** What the primary button (and quick start) does for a game; null = no action. */
export function primaryAction(game: GameDto): 'launch' | 'focus' | 'retry' | null {
  if (game.isTechnical) return null;
  switch (game.status) {
    case 'ready':
      return 'launch';
    case 'running':
      return 'focus';
    case 'error':
      return 'retry';
    default:
      return null;
  }
}

let toastId = 0;

/** AK-LS9: after a game ends, focus its primary button (details open) or its entry, unless the user is elsewhere in ICHI. */
function restoreFocus(gameId: string) {
  const active = document.activeElement;
  const mine = (element: Element | null) => element?.closest(`[data-game-id="${gameId}"]`);
  if (active && active !== document.body && !mine(active)) return;
  const target = document.querySelector<HTMLElement>(`.details[data-game-id="${gameId}"] button.primary`) ?? document.querySelector<HTMLElement>(`button.row[data-game-id="${gameId}"]`);
  target?.focus();
}

export function useGameActions(api: Api, games: GameDto[], reload: () => Promise<void>, select: (gameId: string) => void, selectedId: string | null) {
  const { busyText, focusFailedText, launchErrorText, ui } = useI18n();
  const [busy, setBusy] = useState<ReadonlySet<string>>(new Set());
  const [errors, setErrors] = useState<Record<string, ErrorCode>>({});
  const [focusFailed, setFocusFailed] = useState<string | null>(null);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [announcement, setAnnouncement] = useState('');
  const gamesRef = useRef(games);
  gamesRef.current = games;
  const selectedRef = useRef(selectedId);
  selectedRef.current = selectedId;
  const pendingPlayed = useRef<SessionEnded[]>([]);

  const toast = useCallback((text: string, kind: Toast['kind'] = 'info', detailsFor?: string, action?: Toast['action']) => {
    setToasts((current) => [...current, { id: ++toastId, text, kind, detailsFor, action }]);
    playUiSound('toast');
  }, []);
  const dismiss = useCallback((id: number) => setToasts((current) => current.filter((t) => t.id !== id)), []);
  const setBusyFor = (gameId: string, on: boolean) =>
    setBusy((current) => {
      const next = new Set(current);
      if (on) next.add(gameId);
      else next.delete(gameId);
      return next;
    });

  const launch = useCallback(
    async (game: GameDto, fromDetails: boolean) => {
      setBusyFor(game.gameId, true);
      setErrors((current) => {
        const next = { ...current };
        delete next[game.gameId];
        return next;
      });
      playUiSound('launch');
      try {
        await api.gameLaunch(game.gameId);
      } catch (error) {
        const code = codeOf(error);
        if (code === 'GAME_BUSY') toast(busyText());
        else if (code === 'SOURCE_NOT_CONFIGURED') toast(launchErrorText(code, launcherOf(game)));
        else if (code === 'LAUNCH_NOT_SUPPORTED') console.warn('launch not supported', game.gameId);
        else {
          setErrors((current) => ({ ...current, [game.gameId]: code ?? 'INTERNAL' }));
          // One message: with the details open the text is already inline there.
          if (!fromDetails && selectedRef.current !== game.gameId) toast(launchErrorText(code, launcherOf(game)), 'info', game.gameId);
        }
      } finally {
        setBusyFor(game.gameId, false);
        void reload(); // picks up an error status the core may have set
      }
    },
    [api, busyText, launchErrorText, reload, toast],
  );

  const focus = useCallback(
    async (game: GameDto, fromDetails: boolean) => {
      setBusyFor(game.gameId, true);
      setFocusFailed(null);
      try {
        await api.gameFocusWindow(game.gameId); // one attempt, never repeated automatically
      } catch (error) {
        if (codeOf(error) === 'FOCUS_WINDOW_FAILED') {
          if (fromDetails) setFocusFailed(game.gameId);
          else toast(focusFailedText());
        } else console.error(error);
      } finally {
        setBusyFor(game.gameId, false);
      }
    },
    [api, focusFailedText, toast],
  );

  /** Not installed: opens the game's page in its launcher, where the user installs it. One attempt, errors as toast. */
  const openInstallPage = useCallback(
    async (game: GameDto) => {
      setBusyFor(game.gameId, true);
      try {
        await api.gameOpenInstallPage(game.gameId);
      } catch (error) {
        const code = codeOf(error);
        const launcher = launcherOf(game) ?? '';
        if (code === 'LAUNCHER_NOT_FOUND') toast(launchErrorText(code, launcher));
        else if (code === 'LAUNCH_NOT_SUPPORTED') toast(ui.installPageMissing(launcher));
        else toast(ui.installPageFailed(launcher));
      } finally {
        setBusyFor(game.gameId, false);
      }
    },
    [api, launchErrorText, toast, ui],
  );

  /** The primary action from the context menu. */
  const run = useCallback(
    (game: GameDto) => {
      const action = primaryAction(game);
      if (busy.has(game.gameId)) return;
      if (action === 'launch' || action === 'retry') void launch(game, false);
      else if (action === 'focus') void focus(game, false);
    },
    [busy, launch, focus],
  );
  /** Quick start (double click, Ctrl+Enter): launch or switch, never retry. */
  const quick = useCallback((game: GameDto) => primaryAction(game) !== 'retry' && run(game), [run]);

  // The focus hint belongs to one running state.
  useEffect(() => {
    if (focusFailed && games.find((g) => g.gameId === focusFailed)?.status !== 'running') setFocusFailed(null);
  }, [games, focusFailed]);

  // Status announcements (screen readers); the first load announces nothing.
  const previous = useRef<Map<string, string> | null>(null);
  useEffect(() => {
    const messages: string[] = [];
    let ended: string | null = null;
    for (const game of games) {
      const before = previous.current?.get(game.gameId);
      if (before === undefined || before === game.status) continue;
      if (before === 'running') ended ??= game.gameId;
      if (game.status === 'launching') messages.push(ui.announceStarting(game.displayTitle));
      else if (game.status === 'running') messages.push(ui.announceRunning(game.displayTitle));
      else if (game.status === 'error') messages.push(ui.announceFailed(game.displayTitle));
    }
    previous.current = new Map(games.map((g) => [g.gameId, g.status]));
    if (messages.length) setAnnouncement(messages.join(' '));
    if (ended) restoreFocus(ended);
  }, [games, ui]);

  // "Gespielt" toasts wait until the window has focus (O-LS4); at most three, then "and n more".
  const flushPlayed = useCallback(() => {
    if (!document.hasFocus() || pendingPlayed.current.length === 0) return;
    const ended = pendingPlayed.current.splice(0);
    const title = (id: string) => gamesRef.current.find((g) => g.gameId === id)?.displayTitle ?? '';
    if (ended.length === 1) toast(ui.played(formatDuration(ended[0].durationMinutes)), 'played');
    else {
      ended.slice(0, 3).forEach((e) => toast(ui.playedTitled(title(e.gameId), formatDuration(e.durationMinutes)), 'played'));
      if (ended.length > 3) toast(ui.moreGames(ended.length - 3), 'played');
    }
  }, [toast, ui]);

  useEffect(() => {
    const subscription = api.onSessionEnded((event) => {
      const title = gamesRef.current.find((g) => g.gameId === event.gameId)?.displayTitle ?? '';
      setAnnouncement(ui.announceEnded(title, formatDuration(event.durationMinutes)));
      pendingPlayed.current.push(event);
      flushPlayed();
    });
    window.addEventListener('focus', flushPlayed);
    return () => {
      window.removeEventListener('focus', flushPlayed);
      subscription.then((unlisten) => unlisten(), () => {});
    };
  }, [api, flushPlayed, ui]);

  return {
    busy,
    launchError: (game: GameDto) => (game.status === 'ready' ? errors[game.gameId] ?? null : null),
    focusFailed,
    toasts,
    dismiss,
    announcement,
    announce: setAnnouncement,
    toast,
    launch,
    focus,
    openInstallPage,
    run,
    quick,
    showDetails: select,
  };
}
