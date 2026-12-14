import { useEffect, useRef, useState } from 'react';
import type { AccountStatusChanged, AccountStatusDto, Api } from '../shared/ipc/api';
import { useI18n } from '../shared/i18n';
import { useTranslation } from '../shared/locale';

export function PlatformAccount({ api, platform, canEdit, onCredentials }: { api: Api; platform: 'steam' | 'epic' | 'gog'; canEdit: boolean; onCredentials: (hasCredentials: boolean) => void }) {
  const { platformName, formatDateTime } = useI18n();
  const t = useTranslation();
  const name = platformName[platform];
  const accountName = platform === 'steam' ? t('Steam-Konto', 'Steam account') : platform === 'gog' ? t('GOG-Konto', 'GOG account') : t('Epic-Konto', 'Epic account');
  const keyInput = useRef<HTMLInputElement>(null);
  const [account, setAccount] = useState<AccountStatusDto | null>(null);
  const [live, setLive] = useState<AccountStatusChanged | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState<'connect' | 'sync' | 'change' | null>(null);
  const [confirm, setConfirm] = useState(false);
  const running = useRef(false);

  function message(code: string | null | undefined) {
    if (!code) return null;
    const errorText: Partial<Record<string, string>> = {
      AUTH_REQUIRED: t(`Bitte bei ${name} anmelden.`, `Sign in to ${name}.`),
      AUTH_EXPIRED: t(`Die Sitzung bei ${name} ist abgelaufen. Bitte erneut anmelden.`, `Your ${name} session expired. Sign in again.`),
      AUTH_CANCELLED: t('Vorgang abgebrochen.', 'Action canceled.'),
      AUTH_TIMEOUT: t(`Die Anmeldung bei ${name} hat zu lange gedauert.`, `Signing in to ${name} timed out.`),
      ACCOUNT_RATE_LIMITED: t(`${name} begrenzt derzeit die Anfragen. Bitte später erneut versuchen.`, `${name} is limiting requests. Try again later.`),
      ACCOUNT_UNREACHABLE: t(`Die Synchronisierung mit ${name} konnte nicht abgeschlossen werden.`, `Could not finish syncing with ${name}.`),
      ACCOUNT_FORMAT_CHANGED: t(`${name} hat eine unerwartete Antwort geliefert.`, `${name} returned an unexpected response.`),
      ACCOUNT_PROFILE_PRIVATE: t('Das Steam-Profil oder seine Spieldetails sind privat.', 'The Steam profile or its game details are private.'),
      INVALID_INPUT: t('Prüfe den eingegebenen Steam-API-Key.', 'Check your Steam API key.'),
    };
    return errorText[code] ?? t(`Der Vorgang für das ${accountName} ist fehlgeschlagen.`, `The action for your ${accountName} failed.`);
  }

  useEffect(() => {
    let active = true;
    const read = () => api.accountStatusList()
      .then(list => { if (active) setAccount(list.find(account => account.platform === platform) ?? null); })
      .catch(() => { if (active) setError(t('Der Kontostatus konnte nicht geladen werden.', 'Could not load the account status.')); });
    const subscription = api.onAccountStatusChanged(event => {
      if (active && event.platform === platform) {
        setLive(event);
        if (event.state !== 'connecting' && event.state !== 'syncing') void read();
      }
    });
    void subscription.then(read, read);
    return () => {
      active = false;
      void subscription.then((unlisten) => unlisten(), () => {});
    };
  }, [api, platform, t]);

  useEffect(() => {
    onCredentials(Boolean(account?.authKind || account?.apiKeyConfigured));
  }, [account?.authKind, account?.apiKeyConfigured, onCredentials]);

  async function run(kind: NonNullable<typeof pending>, action: () => Promise<void>) {
    if (running.current) return;
    running.current = true;
    setPending(kind);
    setError(null);
    try {
      await action();
    } catch (failure) {
      setError(message((failure as { code?: string } | null)?.code ?? 'INTERNAL'));
    } finally {
      try {
        const list = await api.accountStatusList();
        setAccount(list.find(account => account.platform === platform) ?? null);
      } catch {
        setError(t('Der Kontostatus konnte nicht geladen werden.', 'Could not load the account status.'));
      }
      setPending(null);
      running.current = false;
    }
  }

  const state = live?.state ?? account?.state;
  const progress = state === 'syncing' ? live?.progress : null;
  const connecting = state === 'connecting' || pending === 'connect';
  const syncing = state === 'syncing' || pending === 'sync';
  const disabled = !canEdit || connecting || syncing || pending !== null;
  const lastSync = live?.lastSyncAt ?? account?.lastSyncAt;
  const issue = error ?? message(live?.errorCode ?? account?.errorCode);
  const cancel = async (action: () => Promise<void>) => {
    try {
      await action();
    } catch (failure) {
      setError(message((failure as { code?: string } | null)?.code ?? 'INTERNAL'));
    }
  };

  return (
    <div className="source-account" role="group" aria-label={accountName}>
      <p className="sub" role="status">
        {syncing ? progress?.completed
          ? (platform === 'epic' ? t(`${progress.completed} Seiten der Bestellhistorie gelesen`, `${progress.completed} order history pages read`) : platform === 'gog' ? t(`${progress.completed} von ${progress.total} Seiten der Bibliothek gelesen`, `${progress.completed} of ${progress.total} library pages read`) : t(`${progress.completed} von ${progress.total} Spielen verarbeitet`, `${progress.completed} of ${progress.total} games processed`))
          : t(`${name} wird synchronisiert …`, `Syncing with ${name} …`)
          : connecting ? t(`Anmeldung bei ${name} läuft …`, `Signing in to ${name} …`)
          : account?.authKind ? `${t(`${accountName} verbunden`, `${accountName} connected`)}${account.accountLabel ? ` · ${account.accountLabel}` : ''}`
          : t(`${accountName} getrennt`, `${accountName} disconnected`)}
        {!syncing && lastSync && ` · ${t('Letzter Sync', 'Last sync')}: ${formatDateTime(lastSync)}`}
      </p>
      {issue && <p className="inline-error" role="alert">{issue}</p>}
      {platform === 'steam' && (
        <form onSubmit={event => {
          event.preventDefault();
          const input = keyInput.current;
          if (!input || disabled) return;
          const key = input.value.trim();
          input.value = '';
          if (key) void run('change', () => api.accountSetApiKey(platform, key));
        }}>
          <label>{t('Steam-API-Key', 'Steam API key')} <input ref={keyInput} type="password" autoComplete="off" disabled={disabled} required /></label>
          <button type="submit" disabled={disabled}>{t('API-Key speichern', 'Save API key')}</button>
          {account?.apiKeyConfigured && <span className="sub">{t('API-Key gespeichert', 'API key saved')}</span>}
        </form>
      )}
      {connecting && <button type="button" disabled={!canEdit} onClick={() => void cancel(() => api.accountConnectCancel(platform))}>{t('Anmeldung abbrechen', 'Cancel sign-in')}</button>}
      {syncing && <button type="button" disabled={!canEdit} onClick={() => void cancel(() => api.accountSyncCancel(platform))}>{t('Synchronisierung abbrechen', 'Cancel sync')}</button>}
      {(!account?.authKind || state === 'auth_expired') && (
        <button type="button" disabled={disabled || (platform === 'steam' && !account?.apiKeyConfigured)} onClick={() => void run('connect', () => api.accountConnect(platform))}>{t(`Mit ${name} anmelden`, `Sign in with ${name}`)}</button>
      )}
      {account?.authKind && (
        <>
          <label className="switch">
            <input type="checkbox" role="switch" checked={account.accountEnabled} disabled={disabled} onChange={(event) => {
              const checked = event.target.checked;
              void run('change', () => api.sourceSetEnabled(platform, 'account', checked));
            }} />
            {t(`${accountName} für die Synchronisierung aktivieren`, `Enable sync for ${accountName}`)}
          </label>
          <button type="button" disabled={disabled || !account.accountEnabled || state === 'auth_expired'} onClick={() => void run('sync', () => api.accountSync(platform))}>{t('Jetzt synchronisieren', 'Sync now')}</button>
        </>
      )}
      {(account?.authKind || account?.apiKeyConfigured) && (
        <>
          {confirm ? (
            <div>
              <p>{t(`Die Anmeldedaten für ${name} werden gelöscht. Synchronisierte Bibliotheksdaten bleiben gespeichert.`, `This deletes your ${name} credentials and keeps your synced library data.`)}</p>
              <button type="button" onClick={() => setConfirm(false)}>{t('Abbrechen', 'Cancel')}</button>
              <button type="button" disabled={disabled} onClick={() => {
                setConfirm(false);
                void run('change', () => api.accountDisconnect(platform));
              }}>{t('Trennen bestätigen', 'Confirm disconnection')}</button>
            </div>
          ) : <button type="button" disabled={disabled} onClick={() => setConfirm(true)}>{t(`${accountName} trennen`, `Disconnect ${accountName}`)}</button>}
        </>
      )}
    </div>
  );
}
