// Built-in modules (ADR-0021): free games, collections and their shelves.
// Each module is switched in Settings → Module; nothing here loads third-party code.
import { useEffect, useState, type FormEvent } from 'react';
import type { Api, Collection, CollectionSave, GameDto, Giveaway, Platform } from '../shared/ipc/api';
import { useI18n } from '../shared/i18n';
import { useLanguage, useTranslation } from '../shared/locale';
import { GameShelf } from './GameGrid';
import { Icon } from './Icons';
import { PlatformLogo } from './PlatformLogo';
import { useStoreValue } from './Store';
import type { useGameActions } from './useGameActions';

type Actions = ReturnType<typeof useGameActions>;

/**
 * The user's collections. `revision` is the library data: collection changes emit a library change,
 * the library reloads, and with it the collections.
 */
export function useCollections(api: Api, revision: unknown): Collection[] {
  const [collections, setCollections] = useState<Collection[]>([]);
  useEffect(() => {
    let live = true;
    api.modules.collections().then(list => live && setCollections(list), error => console.error(error));
    return () => { live = false; };
  }, [api, revision]);
  return collections;
}

/** Text for a refused collection name; null when it was saved. */
export function useCollectionProblem() {
  const t = useTranslation();
  return (save: CollectionSave) => save.problem === 'nameTaken' ? t('Eine Sammlung mit diesem Namen gibt es schon.', 'A collection with this name already exists.')
    : save.problem === 'invalidName' ? t('Der Name muss 1 bis 60 Zeichen lang sein.', 'The name must be 1 to 60 characters long.')
      : null;
}

/**
 * Current free PC games from GamerPower (inspired by the Free Loader Decky plugin, BSD-3; idea only).
 * GamerPower's terms ask for a visible credit, so the section names it.
 */
export function FreeGames({ api, enabled }: { api: Api; enabled: boolean }) {
  const t = useTranslation();
  const result = useStoreValue(() => enabled ? api.modules.freeGames() : Promise.resolve(null), `free-games:${enabled}`);
  if (!enabled || !result?.enabled || result.items.length === 0) return null;
  return (
    <section className="free-games" aria-label={t('Gerade gratis', 'Free right now')}>
      <div className="shelf-head"><h3>{t('Gerade gratis', 'Free right now')}</h3></div>
      <FreeGameList items={result.items} onOpen={id => void api.modules.openFreeGame(id).catch(console.error)} />
      <p className="free-games-credit">{t('Daten von GamerPower.com · Öffnet die Seite der Aktion im Browser.', 'Data from GamerPower.com · Opens the offer page in your browser.')}</p>
    </section>
  );
}

/** Store groups for "Gerade gratis", in this order; anything else (itch.io, DRM-free, …) goes under "Weitere". */
const FREE_STORES: { platform: Platform; names: string[] }[] = [
  { platform: 'steam', names: ['steam'] },
  { platform: 'epic', names: ['epic games store', 'epic games', 'epic'] },
  { platform: 'gog', names: ['gog', 'gog.com'] },
  { platform: 'ubisoft', names: ['ubisoft', 'ubisoft connect', 'uplay'] },
  { platform: 'ea', names: ['ea app', 'ea', 'origin'] },
  { platform: 'battlenet', names: ['battle.net', 'battlenet'] },
];

export interface FreeGroup { platform: Platform | null; items: Giveaway[] }

/** Groups giveaways by store (Joe, 2026-12-16: "nach Plattform gestaffelt"). Each one counts once, under its first known store. */
export function groupGiveaways(items: Giveaway[]): FreeGroup[] {
  const groups = new Map<Platform | null, Giveaway[]>();
  for (const item of items) {
    const names = item.stores.map(store => store.trim().toLowerCase());
    const platform = FREE_STORES.find(store => names.some(name => store.names.includes(name)))?.platform ?? null;
    groups.set(platform, [...(groups.get(platform) ?? []), item]);
  }
  return [...FREE_STORES.map(store => store.platform), null]
    .filter(platform => groups.has(platform))
    .map(platform => ({ platform, items: groups.get(platform)! }));
}

/** GamerPower titles often carry "(Steam) Giveaway"; the group heading already says that. */
export function giveawayTitle(title: string): string {
  return title.replace(/\s*\((?:steam|epic games|epic|gog|ubisoft|ea|battle\.net|itch\.io|drm-free)\)\s*/i, ' ').replace(/\s+giveaway$/i, '').trim() || title;
}

/**
 * The giveaways of "Gerade gratis" (Start and Discover share them). Joe, 2026-12-16: the cards looked like
 * "AI slop", so this is a plain list: one column per store side by side, one quiet row per game
 * (title left, end date right, the usual price struck under the title). No pills, glows or gradients.
 */
export function FreeGameList({ items, onOpen }: { items: Giveaway[]; onOpen: (id: number) => void }) {
  const t = useTranslation();
  const language = useLanguage();
  const { sourceName } = useI18n();
  const date = new Intl.DateTimeFormat(language, { day: 'numeric', month: 'short' });
  return (
    <div className="free-groups">
      {groupGiveaways(items).map(group => {
        const name = group.platform ? sourceName[group.platform] : t('Weitere Stores', 'Other stores');
        return (
          <section key={group.platform ?? 'other'} className="free-group" data-platform={group.platform ?? 'other'} aria-label={name}>
            <h4 className="free-group-head">
              {group.platform && <PlatformLogo platform={group.platform} size={16} />}
              <span>{name}</span>
            </h4>
            <ul className="free-list">
              {group.items.map(item => {
                const left = item.endsAt ? daysLeft(item.endsAt) : null;
                const soon = left !== null && left <= 2;
                return (
                  <li key={item.id}>
                    <button type="button" className="free-game" onClick={() => onOpen(item.id)}>
                      <span className="free-game-title">
                        <strong>{giveawayTitle(item.title)}</strong>
                        {(item.worth || (group.platform === null && item.stores.length > 0)) && (
                          <span className="free-game-meta">
                            {item.worth && <s aria-label={t(`Sonst ${item.worth}`, `Usually ${item.worth}`)}>{item.worth}</s>}
                            {group.platform === null && item.stores.length > 0 && <span>{item.stores.join(', ')}</span>}
                          </span>
                        )}
                      </span>
                      <span className="free-game-end" data-soon={soon || undefined}>
                        {item.endsAt
                          ? soon
                            ? t(left <= 0 ? 'endet heute' : left === 1 ? 'endet morgen' : 'noch 2 Tage', left <= 0 ? 'ends today' : left === 1 ? 'ends tomorrow' : '2 days left')
                            : t(`bis ${date.format(new Date(item.endsAt))}`, `until ${date.format(new Date(item.endsAt))}`)
                          : t('ohne Enddatum', 'no end date')}
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
          </section>
        );
      })}
    </div>
  );
}

/** Whole calendar days until `iso`, from today. */
function daysLeft(iso: string, now = new Date()): number {
  const end = new Date(iso);
  const day = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate());
  return Math.round((day(end) - day(now)) / 86_400_000);
}

/** One shelf per collection that holds visible games (inspired by TabMaster and Deck-Shelves; ideas only). */
export function CollectionShelves({ collections, games, onSelect, actions }: { collections: Collection[]; games: GameDto[]; onSelect: (id: string) => void; actions: Actions }) {
  const byId = new Map(games.map(game => [game.gameId, game]));
  return (
    <>
      {collections.map(collection => {
        const members = collection.gameIds.map(id => byId.get(id)).filter((game): game is GameDto => !!game);
        return <GameShelf key={collection.id} title={collection.name} games={members} onSelect={onSelect} actions={actions} />;
      })}
    </>
  );
}

/** "Sammlungen" on the game page: tick the collections the game belongs to, or start a new one. */
export function CollectionPicker({ api, game, collections, canEdit, onError }: { api: Api; game: GameDto; collections: Collection[]; canEdit: boolean; onError: (text: string) => void }) {
  const t = useTranslation();
  const problemText = useCollectionProblem();
  const [name, setName] = useState('');
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const member = collections.filter(collection => collection.gameIds.includes(game.gameId));
  const toggle = async (collection: Collection, checked: boolean) => {
    setBusy(true);
    try {
      await api.modules.setCollectionGame(collection.id, game.gameId, checked);
    } catch (error) {
      console.error(error);
      onError(t('Die Sammlung konnte nicht gespeichert werden.', 'The collection could not be saved.'));
    } finally {
      setBusy(false);
    }
  };
  const create = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    try {
      const saved = await api.modules.createCollection(name);
      const text = problemText(saved);
      setProblem(text);
      if (!text && saved.id) {
        await api.modules.setCollectionGame(saved.id, game.gameId, true);
        setName('');
      }
    } catch (error) {
      console.error(error);
      onError(t('Die Sammlung konnte nicht gespeichert werden.', 'The collection could not be saved.'));
    } finally {
      setBusy(false);
    }
  };
  return (
    <details className="collection-picker">
      <summary>
        <Icon name="library" />{t('Sammlungen', 'Collections')}{member.length > 0 && <span className="count"> · {member.map(collection => collection.name).join(', ')}</span>}
      </summary>
      <fieldset disabled={!canEdit || busy}>
        <legend className="sr-only">{t('Sammlungen dieses Spiels', 'Collections of this game')}</legend>
        {collections.length === 0 && <p className="hint">{t('Noch keine Sammlungen. Leg unten die erste an.', 'No collections yet. Create the first one below.')}</p>}
        {collections.map(collection => (
          <label key={collection.id}>
            <input type="checkbox" checked={collection.gameIds.includes(game.gameId)} onChange={event => void toggle(collection, event.target.checked)} /> {collection.name}
          </label>
        ))}
        <form onSubmit={event => void create(event)}>
          <input aria-label={t('Neue Sammlung', 'New collection')} placeholder={t('Neue Sammlung', 'New collection')} value={name} maxLength={60} onChange={event => setName(event.target.value)} />
          <button type="submit" disabled={!name.trim()}>{t('Anlegen', 'Create')}</button>
        </form>
        {problem && <p className="error" role="alert">{problem}</p>}
      </fieldset>
    </details>
  );
}

/** Rename and delete collections (Settings → Module). */
export function CollectionManager({ api, collections, writable }: { api: Api; collections: Collection[]; writable: boolean }) {
  const t = useTranslation();
  const problemText = useCollectionProblem();
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const run = async (task: () => Promise<CollectionSave | void>) => {
    setBusy(true);
    try {
      const saved = await task();
      setProblem(saved ? problemText(saved) : null);
    } catch (error) {
      console.error(error);
      setProblem(t('Die Änderung konnte nicht gespeichert werden.', 'The change could not be saved.'));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="settings-group collection-manager" aria-label={t('Sammlungen verwalten', 'Manage collections')}>
      <h3>{t('Sammlungen verwalten', 'Manage collections')}</h3>
      {collections.length === 0 ? <p className="hint">{t('Noch keine Sammlungen.', 'No collections yet.')}</p> : (
        <fieldset className="settings-card" disabled={!writable || busy}>
          <legend className="sr-only">{t('Sammlungen', 'Collections')}</legend>
          {collections.map(collection => {
            const draft = drafts[collection.id] ?? collection.name;
            return (
              <form key={collection.id} className="settings-row" onSubmit={event => {
                event.preventDefault();
                void run(() => api.modules.renameCollection(collection.id, draft));
              }}>
                <input aria-label={t(`Name von ${collection.name}`, `Name of ${collection.name}`)} value={draft} maxLength={60} onChange={event => setDrafts({ ...drafts, [collection.id]: event.target.value })} />
                <span className="hint">{t(`${collection.gameIds.length} Spiele`, `${collection.gameIds.length} games`)}</span>
                <button type="submit" disabled={draft.trim() === collection.name}>{t('Umbenennen', 'Rename')}</button>
                <button type="button" aria-label={t(`${collection.name} löschen`, `Delete ${collection.name}`)} onClick={() => void run(() => api.modules.deleteCollection(collection.id))}>{t('Löschen', 'Delete')}</button>
              </form>
            );
          })}
        </fieldset>
      )}
      {problem && <p className="error" role="alert">{problem}</p>}
      <p className="settings-note">{t('Spiele fügst du auf ihrer Spielseite einer Sammlung hinzu.', 'Add games to a collection on their game page.')}</p>
    </section>
  );
}
