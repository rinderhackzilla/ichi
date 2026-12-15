import { useEffect, useRef } from 'react';
import { useI18n } from '../shared/i18n';
import type { Toast } from './useGameActions';

export interface MenuItem {
  label: string;
  disabled?: boolean;
  onSelect: () => void;
}

export function ContextMenu(props: { x: number; y: number; items: MenuItem[]; onClose: () => void }) {
  const { onClose } = props;
  const menu = useRef<HTMLDivElement>(null);
  const buttons = () => [...(menu.current?.querySelectorAll<HTMLButtonElement>('button') ?? [])];
  useEffect(() => buttons()[0]?.focus(), []);
  useEffect(() => {
    const away = (event: MouseEvent) => {
      if (!menu.current?.contains(event.target as Node)) onClose();
    };
    document.addEventListener('mousedown', away);
    return () => document.removeEventListener('mousedown', away);
  }, [onClose]);
  return (
    <div
      ref={menu}
      className="menu"
      role="menu"
      style={{ left: props.x, top: props.y }}
      onKeyDown={(event) => {
        if (event.key === 'Escape' || event.key === 'Tab') {
          event.preventDefault();
          onClose();
        } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
          event.preventDefault();
          const all = buttons();
          const next = all.indexOf(document.activeElement as HTMLButtonElement) + (event.key === 'ArrowDown' ? 1 : -1);
          all[(next + all.length) % all.length]?.focus();
        }
      }}
    >
      {props.items.map((item) => (
        <button
          key={item.label}
          type="button"
          role="menuitem"
          aria-disabled={item.disabled || undefined}
          onClick={() => {
            if (!item.disabled) item.onSelect();
            onClose();
          }}
        >
          {item.label}
        </button>
      ))}
    </div>
  );
}

function ToastItem({ toast, dismiss, onDetails }: { toast: Toast; dismiss: (id: number) => void; onDetails: (gameId: string) => void }) {
  const { ui } = useI18n();
  useEffect(() => {
    const timer = setTimeout(() => dismiss(toast.id), 6000);
    return () => clearTimeout(timer);
  }, [toast.id, dismiss]);
  return (
    <div className="toast" aria-hidden={toast.kind === 'played' || undefined}>
      <span>{toast.text}</span>
      {toast.detailsFor && (
        <button type="button" onClick={() => onDetails(toast.detailsFor!)}>
          {ui.details}
        </button>
      )}
      {toast.action && (
        <button
          type="button"
          onClick={() => {
            toast.action!.run();
            dismiss(toast.id);
          }}
        >
          {toast.action.label}
        </button>
      )}
      {toast.kind !== 'played' && (
        <button type="button" aria-label={ui.close} onClick={() => dismiss(toast.id)}>
          ✕
        </button>
      )}
    </div>
  );
}

export function Toasts(props: { toasts: Toast[]; dismiss: (id: number) => void; onDetails: (gameId: string) => void }) {
  return (
    <div className="toasts" role="status">
      {props.toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} dismiss={props.dismiss} onDetails={props.onDetails} />
      ))}
    </div>
  );
}
