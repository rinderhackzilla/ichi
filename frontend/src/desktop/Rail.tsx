// One horizontal rail for every shelf (Joe, 2026-12-16: "drag-and-pull und Pfeile links und rechts"): the list scrolls
// by wheel, keys and focus as before, by dragging with the mouse, and by two arrow buttons at its edges that appear only
// where there is more to see. A drag never opens the card it started on.
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react';
import { useTranslation } from '../shared/locale';

/** Pixels the pointer has to travel before a press counts as a drag (a click stays a click). */
const DRAG_START = 6;

export function Rail({ className = '', label, children }: { className?: string; label?: string; children: ReactNode }) {
  const t = useTranslation();
  const track = useRef<HTMLUListElement>(null);
  const [edges, setEdges] = useState({ start: false, end: false });
  const [dragging, setDragging] = useState(false);

  const measure = useCallback(() => {
    const list = track.current;
    if (!list) return;
    const max = list.scrollWidth - list.clientWidth;
    const start = list.scrollLeft > 2;
    const end = max - list.scrollLeft > 2;
    setEdges(current => current.start === start && current.end === end ? current : { start, end });
  }, []);

  useLayoutEffect(measure, [measure, children]);
  useEffect(() => {
    const list = track.current;
    if (!list || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(list);
    return () => observer.disconnect();
  }, [measure]);

  const page = (direction: 1 | -1) => {
    const list = track.current;
    if (!list) return;
    const smooth = !window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    list.scrollBy?.({ left: direction * Math.max(240, list.clientWidth * 0.85), behavior: smooth ? 'smooth' : 'auto' });
  };

  // Drag to scroll, mouse only (touch and pens scroll natively). Listeners live on the window while the button is down,
  // so the drag goes on outside the rail; a drag swallows the click that ends it.
  const press = (event: ReactPointerEvent<HTMLUListElement>) => {
    const list = track.current;
    if (!list || event.pointerType !== 'mouse' || event.button !== 0) return;
    const originX = event.clientX;
    const originLeft = list.scrollLeft;
    let moved = false;
    const move = (next: PointerEvent) => {
      const distance = next.clientX - originX;
      if (!moved && Math.abs(distance) < DRAG_START) return;
      if (!moved) {
        moved = true;
        setDragging(true);
      }
      list.scrollLeft = originLeft - distance;
    };
    const release = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', release);
      window.removeEventListener('pointercancel', release);
      if (!moved) return;
      setDragging(false);
      const swallow = (click: MouseEvent) => {
        click.preventDefault();
        click.stopPropagation();
      };
      window.addEventListener('click', swallow, { capture: true, once: true });
      // A release outside any element sends no click; do not swallow the next real one.
      window.setTimeout(() => window.removeEventListener('click', swallow, { capture: true }), 0);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', release);
    window.addEventListener('pointercancel', release);
  };

  return (
    <div className="rail" data-start={edges.start || undefined} data-end={edges.end || undefined} data-dragging={dragging || undefined}>
      {/* The arrows are a pointer shortcut; keyboards and screen readers move through the list itself. */}
      <button type="button" className="rail-arrow rail-prev" tabIndex={-1} aria-hidden="true" title={t('Zurück', 'Back')}
        hidden={!edges.start} onClick={() => page(-1)}><span className="rail-chevron" /></button>
      <ul ref={track} className={`rail-track ${className}`.trim()} aria-label={label} onScroll={measure} onPointerDown={press}>
        {children}
      </ul>
      <button type="button" className="rail-arrow rail-next" tabIndex={-1} aria-hidden="true" title={t('Weiter', 'More')}
        hidden={!edges.end} onClick={() => page(1)}><span className="rail-chevron" /></button>
    </div>
  );
}
