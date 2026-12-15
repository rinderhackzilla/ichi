import { useEffect, useRef, useState } from 'react';
import { useI18n } from '../shared/i18n';
import { useTranslation } from '../shared/locale';
import type { Api, GameDto, SourceDto } from '../shared/ipc/api';
import { defaultVisibility, selectVisibleGames } from '../shared/library/select';
import { ContextMenu, type MenuItem } from './Overlays';
import { PlatformAccount } from './PlatformAccount';
import type { SourceActions } from './useSourceActions';
import { PlatformLogo } from './PlatformLogo';

const counts = (games: GameDto[], platform: string) => ({
  visible: selectVisibleGames(games, defaultVisibility, 'desktop').filter((g) => g.platform === platform).length,
  technical: games.filter((g) => g.platform === platform && g.isTechnical).length,
});

/** Settings › Quellen (sources-and-manual-games.md §3). */
export function SourcesPage({ api, sources, games, actions, onRetry, onShowManual }: { api: Api; sources: SourceDto[] | null; games: GameDto[]; actions: SourceActions; onRetry: () => void; onShowManual: () => void }) {
  const { sources: text, platformName } = useI18n();
  const t = useTranslation();
  if (sources === null) {
    return (
      <div className="banner" role="alert">
        <span aria-hidden="true">⚠</span>
        {text.load}
        <button type="button" onClick={onRetry}>
          {text.retry}
        </button>
      </div>
    );
  }
  const added = sources.filter((s) => s.configured);
  const found = sources.filter((s) => !s.configured && s.suggested && !actions.dismissed.has(s.platform));
  const others = sources.filter((s) => !s.configured && !found.includes(s));
  const manual = counts(games, 'local').visible;

  return (
    <div className="sources">
      {added.length > 0 && (
        <Group title={text.groupAdded}>
          {added.map((s) => (
            <AddedRow key={s.platform} api={api} source={s} games={games} actions={actions} />
          ))}
        </Group>
      )}
      {found.length > 0 && (
        <Group title={text.groupFound}>
          {found.map((s) => (
            <div key={s.platform}>
              <SuggestionRow source={s} actions={actions} withNotNow />
              <AddAccountOnly source={s} actions={actions} />
            </div>
          ))}
        </Group>
      )}
      {others.length > 0 && (
        <Group title={text.groupOthers}>
          {others.map((s) => (
            <div className="source-row" key={s.platform}>
              <div className="head">
                <span className="name"><PlatformLogo platform={s.platform} size={20} />{platformName[s.platform]}</span>
                {s.detectedRoot && <span className="sub">{t('Erkannt', 'Detected')} · {s.detectedRoot}</span>}
                <button type="button" disabled={!actions.canEdit || actions.busy.has(s.platform)} aria-label={`${text.addOther} ${platformName[s.platform]}`} onClick={() => void actions.add(s.platform, Boolean(s.detectedRoot))}>
                  {text.addOther}
                </button>
              </div>
              <AddAccountOnly source={s} actions={actions} />
              <InlineError actions={actions} platform={s.platform} />
            </div>
          ))}
        </Group>
      )}
      <Group title={text.groupManual}>
        <div className="source-row">
          <div className="head">
            <span>{text.games(manual)}</span>
            {manual > 0 && <button type="button" onClick={onShowManual}>{text.showManual}</button>}
          </div>
        </div>
      </Group>
    </div>
  );
}

function AddAccountOnly({ source, actions }: { source: SourceDto; actions: SourceActions }) {
  const t = useTranslation();
  const platform = source.platform;
  if (platform !== 'steam' && platform !== 'epic' && platform !== 'gog') return null;
  return (
    <button type="button" disabled={!actions.canEdit || actions.busy.has(platform)} onClick={() => void actions.addAccountOnly(platform)}>
      {platform === 'steam' ? t('Nur Steam-Konto hinzufügen', 'Add Steam account only') : platform === 'gog' ? t('Nur GOG-Konto hinzufügen', 'Add GOG account only') : t('Nur Epic-Konto hinzufügen', 'Add Epic account only')}
    </button>
  );
}

function Group({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="group" aria-label={title}>
      <h2>{title}</h2>
      {children}
    </section>
  );
}

function InlineError({ actions, platform }: { actions: SourceActions; platform: SourceDto['platform'] }) {
  const message = actions.errors[platform];
  return message ? (
    <p className="inline-error" role="alert">
      {message}
    </p>
  ) : null;
}

function SuggestionRow({ source, actions, withNotNow, status, onAdd }: { source: SourceDto; actions: SourceActions; withNotNow?: boolean; status?: string; onAdd?: () => void }) {
  const { sources: text, platformName } = useI18n();
  const name = platformName[source.platform];
  const busy = actions.busy.has(source.platform);
  return (
    <div className="source-row">
      <div className="head">
        <span className="name"><PlatformLogo platform={source.platform} size={20} />{name}</span>
        <span className="path" dir="auto">
          {source.detectedRoot}
        </span>
        {status ? (
          <span className="sub" role="status">{status}</span>
        ) : (
          <>
            {withNotNow && (
              <button type="button" disabled={busy} onClick={() => actions.notNow(source.platform)}>
                {text.notNow}
              </button>
            )}
            <button
              type="button"
              className="primary"
              disabled={!actions.canEdit || busy}
              aria-label={`${text.add}: ${name}`}
              onClick={() => {
                onAdd?.();
                void actions.add(source.platform, true);
              }}
            >
              {text.add}
            </button>
          </>
        )}
      </div>
      <InlineError actions={actions} platform={source.platform} />
    </div>
  );
}

function AddedRow({ api, source, games, actions }: { api: Api; source: SourceDto; games: GameDto[]; actions: SourceActions }) {
  const { sources: text, platformName, adapterErrorText, formatAgo } = useI18n();
  const name = platformName[source.platform];
  const busy = actions.busy.has(source.platform);
  const { visible, technical } = counts(games, source.platform);
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);
  const [confirm, setConfirm] = useState(false);
  const [hasCredentials, setHasCredentials] = useState(false);
  const more = useRef<HTMLButtonElement>(null);
  const closeMenu = () => {
    more.current?.focus();
    setMenu(null);
  };

  let state: string;
  if (!source.localEnabled) state = text.off;
  else if (source.scanning || busy) state = text.scanning;
  else if (source.adapterState === 'not_installed') state = text.notFound(name);
  else if (source.adapterState === 'error') state = adapterErrorText(name, source.errorCode);
  else state = source.lastSuccessAt ? text.lastScan(formatAgo(source.lastSuccessAt)) : '';

  const items: MenuItem[] = [
    { label: text.rescan, disabled: !source.localEnabled || source.scanning, onSelect: () => void actions.rescan(source.platform) },
    { label: text.changeFolder, onSelect: () => void actions.changeFolder(source.platform) },
    ...(source.rootSource === 'manual' && source.detectedRoot ? [{ label: text.useDetected, onSelect: () => void actions.useDetected(source.platform) }] : []),
    { label: text.remove, onSelect: () => setConfirm(true) },
  ];

  return (
    <div className="source-row" data-platform={source.platform}>
      <div className="head">
        <span className="name"><PlatformLogo platform={source.platform} size={20} />{name}</span>
        <span className="sub">
          {text.games(visible)}
          {technical > 0 && ` · ${text.technical(technical)}`}
        </span>
        <button
          ref={more}
          type="button"
          aria-haspopup="menu"
          aria-label={text.more(name)}
          disabled={!actions.canEdit || busy}
          onClick={(event) => {
            const box = event.currentTarget.getBoundingClientRect();
            setMenu({ x: box.left, y: box.bottom });
          }}
        >
          ⋯
        </button>
      </div>
      <div className="source-local">
      <label className="switch">
        <input type="checkbox" role="switch" aria-label={`${text.detect}: ${name}`} checked={source.localEnabled} disabled={!actions.canEdit || busy} onChange={(event) => void actions.setEnabled(source.platform, event.target.checked)} />
        {text.detect}
      </label>
      {source.root && <p className="sub">{text.folder(source.root, source.rootSource === 'manual')}</p>}
      <p className="sub" role="status">
        {state}
        {source.localEnabled && source.lastSuccessAt && source.adapterState !== 'ok' && ` · ${text.lastScan(formatAgo(source.lastSuccessAt))}`}
        {source.localEnabled && source.adapterState === 'not_installed' && (
          <button type="button" className="link" disabled={!actions.canEdit || busy} onClick={() => void actions.changeFolder(source.platform)}>
            {text.changeFolder}
          </button>
        )}
      </p>
      {source.localEnabled && source.adapterState !== 'not_installed' && (
        <button type="button" className="link" disabled={!actions.canEdit || busy || source.scanning} onClick={() => void actions.rescan(source.platform)}>
          {text.rescan}
        </button>
      )}
      <InlineError actions={actions} platform={source.platform} />
      </div>
      {(source.platform === 'steam' || source.platform === 'epic' || source.platform === 'gog') && (
        <PlatformAccount api={api} platform={source.platform} canEdit={actions.canEdit && !busy} onCredentials={setHasCredentials} />
      )}
      {menu && <ContextMenu x={menu.x} y={menu.y} items={items} onClose={closeMenu} />}
      {confirm && (
        <ConfirmRemove
          name={name}
          count={visible}
          onCancel={() => {
            setConfirm(false);
            more.current?.focus();
          }}
          hasCredentials={hasCredentials || source.accountEnabled}
          onConfirm={(deleteCredentials) => {
            setConfirm(false);
            void actions.remove(source.platform, deleteCredentials);
          }}
        />
      )}
    </div>
  );
}

/** §3.3: focus starts on [Abbrechen], Esc cancels. */
function ConfirmRemove(props: { name: string; count: number; hasCredentials: boolean; onCancel: () => void; onConfirm: (deleteCredentials: boolean) => void }) {
  const { sources: text } = useI18n();
  const t = useTranslation();
  const [deleteCredentials, setDeleteCredentials] = useState(false);
  const cancel = useRef<HTMLButtonElement>(null);
  const confirm = useRef<HTMLButtonElement>(null);
  useEffect(() => cancel.current?.focus(), []);
  return (
    <div className="backdrop">
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="remove-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape') props.onCancel();
          if (event.key === 'Tab' && event.target === (event.shiftKey ? cancel.current : confirm.current)) {
            event.preventDefault();
            (event.shiftKey ? confirm.current : cancel.current)?.focus();
          }
        }}
      >
        <h2 id="remove-title">{text.removeTitle(props.name)}</h2>
        <p>{text.removeText(props.name, props.count)}</p>
        {props.hasCredentials && (
          <label>
            <input type="checkbox" checked={deleteCredentials} onChange={(event) => setDeleteCredentials(event.target.checked)} />
            {t('Zugangsdaten löschen', 'Delete sign-in credentials')}
          </label>
        )}
        <div className="buttons">
          <button ref={cancel} type="button" onClick={props.onCancel}>
            {text.cancel}
          </button>
          <button ref={confirm} type="button" className="primary" onClick={() => props.onConfirm(props.hasCredentials && deleteCredentials)}>
            {text.removeConfirm}
          </button>
        </div>
      </div>
    </div>
  );
}

/** ES-1. Shown only while the core says onboarding is open; every platform is added by its own click (A2). */
export function Onboarding({ sources, games, actions, onDone, onOpenSources, completionError }: { sources: SourceDto[]; games: GameDto[]; actions: SourceActions; onDone: () => void; onOpenSources: () => void; completionError: string | null }) {
  const { sources: text, onboarding } = useI18n();
  // Rows stay after the click, so the user sees "hinzugefügt · n Spiele" instead of the row vanishing.
  const [touched, setTouched] = useState<ReadonlySet<string>>(new Set());
  const rows = sources.filter((s) => (s.suggested && !s.configured && !actions.dismissed.has(s.platform)) || touched.has(s.platform));
  const first = useRef<HTMLDivElement>(null);
  const next = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    (first.current?.querySelector<HTMLElement>('button.primary:not(:disabled)') ?? next.current)?.focus();
  }, []);

  return (
    <section className="empty onboarding" aria-labelledby="welcome">
      <span className="signet accent" aria-hidden="true" />
      <h2 id="welcome">{onboarding.title}</h2>
      <p>{onboarding.text}</p>
      {rows.length > 0 && (
        <div className="found" ref={first}>
          <h3>{onboarding.found}</h3>
          {rows.map((s) => {
            const status = s.configured ? (s.scanning ? text.scanning : onboarding.added(counts(games, s.platform).visible)) : actions.busy.has(s.platform) ? text.scanning : undefined;
            return (
              <SuggestionRow key={s.platform} source={{ ...s, detectedRoot: s.detectedRoot ?? s.root }} actions={actions} withNotNow status={status} onAdd={() => setTouched((t) => new Set(t).add(s.platform))} />
            );
          })}
        </div>
      )}
      <div className="buttons">
        <button type="button" onClick={onOpenSources}>
          {onboarding.other}
        </button>
      </div>
      <button ref={next} type="button" className="primary next" onClick={onDone}>
        {onboarding.next}
      </button>
      {completionError && <p className="inline-error" role="alert">{completionError}</p>}
    </section>
  );
}
