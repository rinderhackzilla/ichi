import { useEffect, useRef, type RefObject } from 'react';

/**
 * Fullscreen ("Big Picture") navigation (ADR-0017): arrow keys move focus to the nearest control in that direction,
 * and a gamepad drives the same keys. Lists that handle arrows themselves (game grids) call preventDefault first.
 */
export type Direction = 'left' | 'right' | 'up' | 'down';
export type Box = { left: number; top: number; right: number; bottom: number };

const KEYS: Record<string, Direction> = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down' };

/** Index of the best candidate in `direction` from `from`, or -1. Prefers overlap on the cross axis, then distance. */
export function pickNext(from: Box, candidates: Box[], direction: Direction): number {
  const fromX = (from.left + from.right) / 2;
  const fromY = (from.top + from.bottom) / 2;
  let best = -1;
  let bestScore = Infinity;
  candidates.forEach((box, index) => {
    const x = (box.left + box.right) / 2;
    const y = (box.top + box.bottom) / 2;
    const horizontal = direction === 'left' || direction === 'right';
    // Must lie beyond the current box in the direction (a little overlap is allowed).
    const ahead = direction === 'left' ? box.right <= from.left + 4 && x < fromX
      : direction === 'right' ? box.left >= from.right - 4 && x > fromX
        : direction === 'up' ? box.bottom <= from.top + 4 && y < fromY
          : box.top >= from.bottom - 4 && y > fromY;
    if (!ahead) return;
    const main = horizontal ? Math.abs(x - fromX) : Math.abs(y - fromY);
    const overlap = horizontal
      ? Math.min(from.bottom, box.bottom) - Math.max(from.top, box.top)
      : Math.min(from.right, box.right) - Math.max(from.left, box.left);
    const cross = horizontal ? Math.abs(y - fromY) : Math.abs(x - fromX);
    // Aligned candidates win clearly; otherwise the cross distance weighs double.
    const score = overlap > 0 ? main + cross * 0.1 : main + cross * 2 + 10_000;
    if (score < bestScore) {
      bestScore = score;
      best = index;
    }
  });
  return best;
}

const FOCUSABLE = 'button:not([disabled]):not([tabindex="-1"]), a[href], input:not([disabled]):not([type=hidden]), select:not([disabled]), [tabindex="0"]';

function visible(element: HTMLElement) {
  if (element.closest('[hidden], [aria-hidden=true], .sr-only')) return false;
  const box = element.getBoundingClientRect();
  return box.width > 0 && box.height > 0;
}

/** Moves focus from the active element (or the first control) inside `root`. Returns whether focus moved. */
export function moveSpatialFocus(root: HTMLElement, direction: Direction): boolean {
  const dialog = root.querySelector<HTMLElement>('dialog[open], [role=dialog]');
  const scope = dialog ?? root;
  const candidates = Array.from(scope.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(visible);
  if (!candidates.length) return false;
  const active = document.activeElement instanceof HTMLElement && scope.contains(document.activeElement) ? document.activeElement : null;
  if (!active) {
    candidates[0].focus();
    return true;
  }
  const others = candidates.filter(element => element !== active);
  const index = pickNext(active.getBoundingClientRect(), others.map(element => element.getBoundingClientRect()), direction);
  if (index < 0) return false;
  others[index].focus();
  others[index].scrollIntoView?.({ block: 'nearest', inline: 'nearest', behavior: 'smooth' });
  return true;
}

const typing = (target: EventTarget | null) => target instanceof HTMLElement
  && (target.matches('input:not([type=checkbox]):not([type=radio]), textarea, select, [contenteditable=true]'));

/** Arrow keys move focus spatially inside `root` while `enabled`. */
export function useSpatialNavigation(root: RefObject<HTMLElement | null>, enabled: boolean) {
  useEffect(() => {
    if (!enabled) return;
    const keydown = (event: KeyboardEvent) => {
      const direction = KEYS[event.key];
      if (!direction || event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || typing(event.target)) return;
      if (root.current && moveSpatialFocus(root.current, direction)) event.preventDefault();
    };
    window.addEventListener('keydown', keydown);
    return () => window.removeEventListener('keydown', keydown);
  }, [root, enabled]);
}

/** Standard gamepad mapping (W3C): buttons and axes ICHI uses. */
export const PAD = { a: 0, b: 1, x: 2, y: 3, lb: 4, rb: 5, back: 8, start: 9, up: 12, down: 13, left: 14, right: 15 } as const;
export type PadAction = 'up' | 'down' | 'left' | 'right' | 'confirm' | 'back' | 'details' | 'search' | 'previousTab' | 'nextTab' | 'menu';

const BUTTON_ACTIONS: [number, PadAction][] = [
  [PAD.up, 'up'], [PAD.down, 'down'], [PAD.left, 'left'], [PAD.right, 'right'],
  [PAD.a, 'confirm'], [PAD.b, 'back'], [PAD.x, 'details'], [PAD.y, 'search'], [PAD.lb, 'previousTab'], [PAD.rb, 'nextTab'], [PAD.start, 'menu'],
];

/** Pressed actions of one gamepad snapshot (buttons and the left stick beyond a dead zone). */
export function padActions(pad: Pick<Gamepad, 'buttons' | 'axes'>): Set<PadAction> {
  const actions = new Set<PadAction>();
  for (const [button, action] of BUTTON_ACTIONS) if (pad.buttons[button]?.pressed) actions.add(action);
  const [x = 0, y = 0] = pad.axes;
  if (x < -0.6) actions.add('left');
  if (x > 0.6) actions.add('right');
  if (y < -0.6) actions.add('up');
  if (y > 0.6) actions.add('down');
  return actions;
}

const REPEAT_DELAY = 380;
const REPEAT_RATE = 110;

/**
 * Polls connected gamepads while `enabled` and calls `onAction` on press, repeating held directions.
 * Directions and confirm/back are translated into the keys the UI already understands.
 */
export function useGamepad(enabled: boolean, onAction: (action: PadAction) => void) {
  const callback = useRef(onAction);
  callback.current = onAction;
  useEffect(() => {
    if (!enabled || typeof navigator === 'undefined' || !navigator.getGamepads) return;
    let frame = 0;
    const held = new Map<PadAction, number>();
    const poll = (now: number) => {
      const pressed = new Set<PadAction>();
      for (const pad of navigator.getGamepads()) if (pad?.connected) padActions(pad).forEach(action => pressed.add(action));
      for (const action of pressed) {
        const since = held.get(action);
        const repeats = action === 'up' || action === 'down' || action === 'left' || action === 'right';
        if (since === undefined) {
          held.set(action, now);
          if (document.hasFocus()) callback.current(action);
        } else if (repeats && now - since > REPEAT_DELAY) {
          held.set(action, now - REPEAT_DELAY + REPEAT_RATE);
          if (document.hasFocus()) callback.current(action);
        }
      }
      for (const action of held.keys()) if (!pressed.has(action)) held.delete(action);
      frame = requestAnimationFrame(poll);
    };
    frame = requestAnimationFrame(poll);
    return () => cancelAnimationFrame(frame);
  }, [enabled]);
}

/** Sends a key to the focused element, as if typed, so existing keyboard handling applies. */
export function sendKey(key: string) {
  const target = document.activeElement instanceof HTMLElement ? document.activeElement : document.body;
  target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
}
