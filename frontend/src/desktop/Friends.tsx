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
    case 'ok': return t(`${name} · ${source.count} ${source.count === 1 ? 'Freund' : 'Freunde'}`, `${name} · ${source.count} ${source.count === 1 ? 'friend' : 'friends'}`);
    case 'notConnected': return t(`${name}: nicht verbunden`, `${name}: not connected`);
    case 'failed': return source.error?.code === 'ACCOUNT_PROFILE_PRIVATE'
      ? t(`${name}: Freundesliste ist privat`, `${name}: friends list is private`)
      : t(`${name}: konnte nicht gelesen werden`, `${name}: could not be read`);
    default: return t(`${name}: noch ohne Freundesliste`, `${name}: no friends list yet`);
  }
}

const isPrivate = (source: FriendSource) => source.state === 'failed' && source.error?.code === 'ACCOUNT_PROFILE_PRIVATE';

function FriendCard({ friend, size, onOpenGame }: { friend: Friend; size: 'lg' | 'md' | 'sm'; onOpenGame: (gameId: string) => void }) {
  const t = useTranslation();
  const { formatAgo, sourceName } = useI18n();
  return (
    <div className="friend-card" data-presence={friend.presence} data-size={size}>
      <Avatar friend={friend} size={size} />
      <span className="friend-copy">
        <strong dir="auto">{friend.name}</strong>
        <span className="friend-status">{presenceText(friend, t, formatAgo)}</span>
        {size !== 'sm' && <span className="friend-platform" data-platform={friend.platform}><PlatformLogo platform={friend.platform} size={12} />{sourceName[friend.platform]}</span>}
      </span>
      {friend.libraryGameId && (
        <button type="button" className="stage-button" onClick={() => onOpenGame(friend.libraryGameId!)}>
          <Icon name="library" />{t('Zum Spiel', 'Open game')}
        </button>
      )}
    </div>
  );
}

function FriendList({ items, size, onOpenGame }: { items: Friend[]; size: 'lg' | 'md' | 'sm'; onOpenGame: (gameId: string) => void }) {
  return (
    <ul className="friend-grid" data-size={size}>
      {items.map(friend => <li key={`${friend.platform}:${friend.id}`}><FriendCard friend={friend} size={size} onOpenGame={onOpenGame} /></li>)}
    </ul>
  );
}

/** The combined friends page (desktop and fullscreen): who plays right now comes first and largest, who is
 *  online follows smaller, offline friends wait folded. Platform states sit in one quiet line. */
export function FriendsPage({ friends, onOpenGame, onOpenAccounts, onOpenSteamPrivacy }: {
  friends: FriendsState;
  onOpenGame: (gameId: string) => void;
  onOpenAccounts: () => void;
  onOpenSteamPrivacy?: () => void;
}) {
  const t = useTranslation();
  const { sourceName } = useI18n();
  const [filter, setFilter] = useState('');
  const { data } = friends;
  const term = filter.trim().toLocaleLowerCase();
  const list = (data?.friends ?? []).filter(friend => !term || friend.name.toLocaleLowerCase().includes(term) || friend.game?.toLocaleLowerCase().includes(term));
  const playing = list.filter(friend => friend.presence === 'inGame');
  const online = list.filter(friend => friend.presence !== 'inGame' && isOnline(friend));
  const offline = list.filter(friend => !isOnline(friend));
  const sources = data?.sources ?? [];
  const anyConnected = sources.some(source => source.state === 'ok' || source.state === 'failed');
  const privateSteam = sources.find(source => source.platform === 'steam' && isPrivate(source));
  const shown = sources.filter(source => source.state !== 'unsupported' && !(privateSteam && source === privateSteam));
  const unsupported = sources.filter(source => source.state === 'unsupported').map(source => sourceName[source.platform]);
  const summary = [
    playing.length > 0 && t(`${playing.length} im Spiel`, `${playing.length} in game`),
    online.length > 0 && `${online.length} online`,
  ].filter(Boolean).join(' · ');

  return (
    <div className="friends-page">
      <header className="friends-header">
        <div>
          <h1>{t('Freunde', 'Friends')}</h1>
          {summary && <p className="friends-summary">{summary}</p>}
        </div>
        <div className="friends-tools">
          <input type="search" aria-label={t('Freunde durchsuchen', 'Search friends')} placeholder={t('Suchen …', 'Search…')} value={filter} onChange={event => setFilter(event.target.value)} />
          <button type="button" disabled={friends.loading} onClick={() => void friends.refresh()}>{friends.loading ? t('Lädt …', 'Loading…') : t('Aktualisieren', 'Refresh')}</button>
        </div>
      </header>

      {friends.failed && <div className="banner" role="alert"><span aria-hidden="true">⚠</span>{t('Die Freundesliste konnte nicht geladen werden.', 'The friends list could not be loaded.')}</div>}

      {privateSteam && (
        <section className="friends-help" aria-label={t('Steam-Freundesliste ist privat', 'Steam friends list is private')}>
          <PlatformLogo platform="steam" size={22} />
          <div>
            <h2>{t('Deine Steam-Freundesliste ist privat', 'Your Steam friends list is private')}</h2>
            <p>{t('Stell in Steam unter Datenschutz die Freundesliste auf „Öffentlich“, dann erscheinen deine Freunde hier. Damit ICHI auch das laufende Spiel zeigt, braucht es dort zusätzlich die Spieldetails auf „Öffentlich“.', 'In Steam\'s privacy settings, set "Friends List" to Public and your friends appear here. Set "Game details" to Public as well so ICHI can show what they play.')}</p>
          </div>
          {onOpenSteamPrivacy && <button type="button" className="primary" onClick={onOpenSteamPrivacy}>{t('Steam-Datenschutz öffnen', 'Open Steam privacy')}</button>}
        </section>
      )}

      {data === null && !friends.failed ? (
        <div className="loading" role="status"><div className="progress" aria-hidden="true" />{t('Freunde werden geladen …', 'Loading friends…')}</div>
      ) : data && !anyConnected ? (
        <section className="empty">
          <span className="signet accent" aria-hidden="true" />
          <h2>{t('Noch keine Freunde verbunden', 'No friends connected yet')}</h2>
          <p>{t('Verbinde dein Steam-Konto mit eigenem Web-API-Key, dann erscheinen deine Freunde hier.', 'Connect your Steam account with your own Web API key and your friends appear here.')}</p>
          <button type="button" className="primary" onClick={onOpenAccounts}>{t('Konten verbinden', 'Connect accounts')}</button>
        </section>
      ) : (
        <>
          {playing.length > 0 && (
            <section className="friend-group" data-weight="lead" aria-label={t('Im Spiel', 'In game')}>
              <h2>{t('Im Spiel', 'In game')} <span>· {playing.length}</span></h2>
              <FriendList items={playing} size="lg" onOpenGame={onOpenGame} />
            </section>
          )}
          {online.length > 0 && (
            <section className="friend-group" aria-label="Online">
              <h2>Online <span>· {online.length}</span></h2>
              <FriendList items={online} size="md" onOpenGame={onOpenGame} />
            </section>
          )}
          {offline.length > 0 && (
            /* Offline friends are rarely what one looks for, so they wait folded unless a search is running. */
            <details className="friend-group friend-offline" open={term ? true : undefined} key={term ? 'search' : 'browse'}>
              <summary>Offline <span>· {offline.length}</span><Icon name="chevron" /></summary>
              <FriendList items={offline} size="sm" onOpenGame={onOpenGame} />
            </details>
          )}
        </>
      )}
      {data && anyConnected && list.length === 0 && !privateSteam && (
        <p className="sub">{term ? t('Kein Freund passt zur Suche.', 'No friend matches the search.') : t('Die verbundenen Konten melden keine Freunde.', 'The connected accounts report no friends.')}</p>
      )}
      {data && term && list.length === 0 && privateSteam && <p className="sub">{t('Kein Freund passt zur Suche.', 'No friend matches the search.')}</p>}

      {data && (shown.length > 0 || unsupported.length > 0) && (
        <footer className="friends-sources">
          {shown.length > 0 && (
            <ul aria-label={t('Plattformen', 'Platforms')}>
              {shown.map(source => (
                <li key={source.platform} data-platform={source.platform} data-state={source.state}><PlatformLogo platform={source.platform} size={14} />{sourceText(source, sourceName[source.platform], t)}</li>
              ))}
            </ul>
          )}
          {unsupported.length > 0 && (
            <details className="friends-unsupported">
              <summary>{t(`Noch ohne Freundesliste: ${unsupported.join(', ')}`, `No friends list yet: ${unsupported.join(', ')}`)}</summary>
              <p>{t('Diese Plattformen geben ihre Freundeslisten nur an ihre eigenen Launcher heraus. Andere Apps wie GOG Galaxy lesen sie mit den eingebauten Zugangsdaten dieser Launcher, und das macht ICHI bewusst nicht. Sobald eine Plattform einen offiziellen Zugang anbietet, kommt sie hier dazu.', 'These platforms hand their friends lists only to their own launchers. Apps like GOG Galaxy read them with those launchers\' built-in access data, which ICHI deliberately does not do. Once a platform offers official access, it joins here.')}</p>
            </details>
          )}
        </footer>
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
