import { useCallback, useEffect, useRef, useState } from 'react';
import { useI18n } from '../shared/i18n';
import type { Api, Friend, FriendSource, Friends } from '../shared/ipc/api';
import { useTranslation } from '../shared/locale';
import { Icon } from './Icons';
import { PlatformLogo } from './PlatformLogo';

/** Refresh interval of the friends list while ICHI runs (ADR-0020); Steam's Web API is asked twice per refresh. */
export const FRIENDS_REFRESH_MS = 90_000;

export type FriendsState = {
  data: Friends | null;
  loading: boolean;
  failed: boolean;
  refresh: () => Promise<void>;
};

/** Loads the combined friends list and refreshes it periodically while `active`. Keeps the last result on errors. */
export function useFriends(api: Api, active: boolean): FriendsState {
  const [data, setData] = useState<Friends | null>(null);
  const [loading, setLoading] = useState(false);
  const [failed, setFailed] = useState(false);
  const running = useRef(false);
  const refresh = useCallback(async () => {
    if (running.current) return;
    running.current = true;
    setLoading(true);
    try {
      setData(await api.friendsList());
      setFailed(false);
    } catch (error) {
      console.error(error);
      setFailed(true);
    } finally {
      running.current = false;
      setLoading(false);
    }
  }, [api]);
  useEffect(() => {
    if (!active) return;
    void refresh();
    const timer = window.setInterval(() => void refresh(), FRIENDS_REFRESH_MS);
    return () => window.clearInterval(timer);
  }, [active, refresh]);
  return { data, loading, failed, refresh };
}

export const isOnline = (friend: Friend) => friend.presence !== 'offline';

export function presenceText(friend: Friend, t: ReturnType<typeof useTranslation>, formatAgo: (iso: string) => string) {
  switch (friend.presence) {
    case 'inGame': return friend.game ? t(`Spielt ${friend.game}`, `Playing ${friend.game}`) : t('Im Spiel', 'In game');
    case 'online': return 'Online';
    case 'away': return t('Abwesend', 'Away');
    case 'busy': return t('Beschäftigt', 'Busy');
    default: return friend.lastOnlineAt ? t(`Offline · zuletzt ${formatAgo(friend.lastOnlineAt)}`, `Offline · last seen ${formatAgo(friend.lastOnlineAt)}`) : 'Offline';
  }
}

export function Avatar({ friend, size = 'md' }: { friend: Friend; size?: 'sm' | 'md' | 'lg' }) {
  const [failed, setFailed] = useState(false);
  const initial = Array.from(friend.name.trim())[0]?.toUpperCase() ?? '?';
  return (
    <span className={`avatar avatar-${size}`} data-presence={friend.presence} aria-hidden="true">
      {friend.avatar && !failed
        ? <img src={friend.avatar} alt="" loading="lazy" decoding="async" draggable={false} referrerPolicy="no-referrer" onError={() => setFailed(true)} />
        : <span className="avatar-initial">{initial}</span>}
      <span className="presence-dot" />
    </span>
  );
}

function sourceText(source: FriendSource, name: string, t: ReturnType<typeof useTranslation>) {
  switch (source.state) {
    case 'ok': return t(`${name}: ${source.count} ${source.count === 1 ? 'Freund' : 'Freunde'}`, `${name}: ${source.count} ${source.count === 1 ? 'friend' : 'friends'}`);
    case 'notConnected': return t(`${name}: Konto nicht verbunden`, `${name}: account not connected`);
    case 'failed': return source.error?.code === 'ACCOUNT_PROFILE_PRIVATE'
      ? t(`${name}: Freundesliste ist privat`, `${name}: friends list is private`)
      : t(`${name}: konnte nicht gelesen werden`, `${name}: could not be read`);
    default: return t(`${name}: noch nicht verfügbar`, `${name}: not available yet`);
  }
}

/** The combined friends page (desktop and fullscreen). */
export function FriendsPage({ friends, onOpenGame, onOpenAccounts }: {
  friends: FriendsState;
  onOpenGame: (gameId: string) => void;
  onOpenAccounts: () => void;
}) {
  const t = useTranslation();
  const { formatAgo, sourceName } = useI18n();
  const [filter, setFilter] = useState('');
  const { data } = friends;
  const term = filter.trim().toLocaleLowerCase();
  const list = (data?.friends ?? []).filter(friend => !term || friend.name.toLocaleLowerCase().includes(term) || friend.game?.toLocaleLowerCase().includes(term));
  const groups: [string, Friend[]][] = [
    [t('Im Spiel', 'In game'), list.filter(friend => friend.presence === 'inGame')],
    ['Online', list.filter(friend => friend.presence !== 'inGame' && isOnline(friend))],
    ['Offline', list.filter(friend => !isOnline(friend))],
  ];
  const anyConnected = data?.sources.some(source => source.state === 'ok' || source.state === 'failed') ?? false;

  return (
    <div className="friends-page">
      <div className="page-heading">
        <h1>{t('Freunde', 'Friends')}</h1>
        <div className="friends-tools">
          <input type="search" aria-label={t('Freunde durchsuchen', 'Search friends')} placeholder={t('Suchen …', 'Search…')} value={filter} onChange={event => setFilter(event.target.value)} />
          <button type="button" disabled={friends.loading} onClick={() => void friends.refresh()}>{friends.loading ? t('Lädt …', 'Loading…') : t('Aktualisieren', 'Refresh')}</button>
        </div>
      </div>
      {data && (
        <ul className="friend-sources" aria-label={t('Plattformen', 'Platforms')}>
          {data.sources.filter(source => source.state !== 'unsupported').map(source => (
            <li key={source.platform} data-platform={source.platform} data-state={source.state}><PlatformLogo platform={source.platform} size={14} />{sourceText(source, sourceName[source.platform], t)}</li>
          ))}
          {/* Platforms without a friends connector share one quiet note instead of a chip each. */}
          {(() => {
            const names = data.sources.filter(source => source.state === 'unsupported').map(source => sourceName[source.platform]);
            return names.length > 0 && <li data-state="unsupported">{t(`Noch ohne Freundesliste: ${names.join(', ')}`, `No friends list yet: ${names.join(', ')}`)}</li>;
          })()}
        </ul>
      )}
      {friends.failed && <div className="banner" role="alert"><span aria-hidden="true">⚠</span>{t('Die Freundesliste konnte nicht geladen werden.', 'The friends list could not be loaded.')}</div>}
      {data === null && !friends.failed ? (
        <div className="loading" role="status"><div className="progress" aria-hidden="true" />{t('Freunde werden geladen …', 'Loading friends…')}</div>
      ) : data && !anyConnected ? (
        <section className="empty">
          <span className="signet accent" aria-hidden="true" />
          <h2>{t('Noch keine Freunde verbunden', 'No friends connected yet')}</h2>
          <p>{t('Verbinde dein Steam-Konto mit eigenem Web-API-Key, dann erscheinen deine Freunde hier, zusammen mit allen weiteren Plattformen, sobald ICHI sie lesen darf.', 'Connect your Steam account with your own Web API key and your friends appear here, together with other platforms once ICHI may read them.')}</p>
          <button type="button" className="primary" onClick={onOpenAccounts}>{t('Konten verbinden', 'Connect accounts')}</button>
        </section>
      ) : (
        groups.filter(([, items]) => items.length > 0).map(([title, items]) => (
          <section key={title} className="friend-group" aria-label={title}>
            <h2>{title} <span>· {items.length}</span></h2>
            <ul className="friend-grid">
              {items.map(friend => (
                <li key={`${friend.platform}:${friend.id}`}>
                  <div className="friend-card" data-presence={friend.presence}>
                    <Avatar friend={friend} size="lg" />
                    <span className="friend-copy">
                      <strong dir="auto">{friend.name}</strong>
                      <span className="friend-status">{presenceText(friend, t, formatAgo)}</span>
                      <span className="friend-platform" data-platform={friend.platform}><PlatformLogo platform={friend.platform} size={12} />{sourceName[friend.platform]}</span>
                    </span>
                    {friend.libraryGameId && (
                      <button type="button" className="stage-button" onClick={() => onOpenGame(friend.libraryGameId!)}>
                        <Icon name="library" />{t('Zum Spiel', 'Open game')}
                      </button>
                    )}
                  </div>
                </li>
              ))}
            </ul>
          </section>
        ))
      )}
      {data && anyConnected && list.length === 0 && (
        <p className="sub">{term ? t('Kein Freund passt zur Suche.', 'No friend matches the search.') : t('Die verbundenen Konten melden keine Freunde.', 'The connected accounts report no friends.')}</p>
      )}
    </div>
  );
}

/** Desktop sidebar: who is online right now (Steam-like friends dock). */
export function FriendsDock({ friends, onOpen }: { friends: FriendsState; onOpen: () => void }) {
  const t = useTranslation();
  const { formatAgo } = useI18n();
  const online = (friends.data?.friends ?? []).filter(isOnline);
  if (!friends.data || !friends.data.sources.some(source => source.state === 'ok')) return null;
  return (
    <section className="friends-dock" aria-label={t('Freunde online', 'Friends online')}>
      <button type="button" className="friends-dock-head" onClick={onOpen}>
        <span>{t('Freunde', 'Friends')}</span>
        <span className="count">{t(`${online.length} online`, `${online.length} online`)}</span>
      </button>
      <ul>
        {online.slice(0, 8).map(friend => (
          <li key={`${friend.platform}:${friend.id}`} title={`${friend.name} · ${presenceText(friend, t, formatAgo)}`}>
            <Avatar friend={friend} size="sm" />
            <span className="friend-copy">
              <strong dir="auto">{friend.name}</strong>
              <span className="friend-status">{presenceText(friend, t, formatAgo)}</span>
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
