import { useEffect, useState } from 'react';
import type { Api, StoreDetails, StoreFeatured, StoreItem, StoreTarget } from '../shared/ipc/api';
import { useLanguage, useTranslation } from '../shared/locale';
import { Icon } from './Icons';
import { MarketPanel } from './Market';

export type StoreCategory = keyof StoreFeatured;

/** Loads once per key; `undefined` while loading, `null` on failure or no result. */
export function useStoreValue<T>(load: () => Promise<T | null>, key: string): T | null | undefined {
  const [state, setState] = useState<{ key: string; value: T | null } | null>(null);
  useEffect(() => {
    let live = true;
    load().then(value => live && setState({ key, value }), error => {
      console.error(error);
      if (live) setState({ key, value: null });
    });
    return () => { live = false; };
    // `key` identifies the request; `load` is a fresh closure on every render.
  }, [key]);
  return state?.key === key ? state.value : undefined;
}

export const useFeatured = (api: Api, enabled = true) => {
  const language = useLanguage();
  return useStoreValue(() => enabled ? api.store.featured(language) : Promise.resolve(null), `featured:${language}:${enabled}`);
};

export const useStoreDetails = (api: Api, target: StoreTarget) => {
  const language = useLanguage();
  return useStoreValue(() => api.store.details(target, language), `${JSON.stringify(target)}:${language}`);
};

function useCategories() {
  const t = useTranslation();
  return [
    ['topSellers', t('Topseller', 'Top sellers')],
    ['newReleases', t('Neuerscheinungen', 'New releases')],
    ['comingSoon', t('Demnächst', 'Coming soon')],
    ['specials', t('Angebote', 'Specials')],
  ] as const satisfies readonly (readonly [StoreCategory, string])[];
}

function Price({ item }: { item: Pick<StoreItem, 'discountPercent' | 'originalPrice' | 'finalPrice' | 'currency'> }) {
  const t = useTranslation();
  const language = useLanguage();
  if (item.finalPrice == null || !item.currency) return null;
  const format = (cents: number) => new Intl.NumberFormat(language, { style: 'currency', currency: item.currency! }).format(cents / 100);
  return (
    <span className="store-price">
      {item.discountPercent > 0 && <span className="store-discount">−{item.discountPercent} %</span>}
      {item.discountPercent > 0 && item.originalPrice != null && <s>{format(item.originalPrice)}</s>}
      <strong>{item.finalPrice === 0 ? t('Kostenlos', 'Free') : format(item.finalPrice)}</strong>
    </span>
  );
}

function StoreCard({ item, onOpen }: { item: StoreItem; onOpen: (appId: number) => void }) {
  return (
    <li>
      <button type="button" className="store-card" data-app-id={item.appId} onClick={() => onOpen(item.appId)}>
        <span className="store-capsule">{item.image && <img src={item.image} alt="" loading="lazy" decoding="async" draggable={false} />}</span>
        <span className="store-card-meta">
          <strong>{item.name}</strong>
          <Price item={item} />
        </span>
      </button>
    </li>
  );
}

/** Three slanted deal tiles, like a shop window. */
export function DealTiles({ featured, onOpen }: { featured: StoreFeatured; onOpen: (appId: number) => void }) {
  const t = useTranslation();
  const deals = featured.specials.slice(0, 3);
  if (deals.length < 3) return null;
  return (
    <section className="deal-tiles" aria-label={t('Steam-Angebote', 'Steam deals')}>
      {deals.map(item => (
        <button key={item.appId} type="button" className="deal-tile" onClick={() => onOpen(item.appId)}>
          {item.image && <img src={item.image} alt="" decoding="async" draggable={false} />}
          <span className="deal-copy">
            <span className="tag">{item.discountPercent > 0 ? `−${item.discountPercent} %` : t('Angebot', 'Deal')}</span>
            <strong>{item.name}</strong>
          </span>
        </button>
      ))}
    </section>
  );
}

/** Tabs for the store categories with one horizontal rail; "Alle anzeigen" opens the store page. */
export function StoreRail({ featured, onOpen, onAll }: { featured: StoreFeatured | null | undefined; onOpen: (appId: number) => void; onAll: (category: StoreCategory) => void }) {
  const t = useTranslation();
  const categories = useCategories();
  const [category, setCategory] = useState<StoreCategory>('topSellers');
  return (
    <section className="store-rail" aria-label="Steam Store">
      <div className="store-tabs" role="tablist" aria-label={t('Store-Kategorien', 'Store categories')}>
        {categories.map(([id, label]) => (
          <button key={id} type="button" role="tab" aria-selected={category === id} onClick={() => setCategory(id)}>{label}</button>
        ))}
        <button type="button" className="store-all" onClick={() => onAll(category)}>{t('Alle anzeigen', 'View all')}</button>
      </div>
      {featured === undefined ? <p className="store-note">{t('Steam Store wird geladen …', 'Loading Steam Store…')}</p>
        : featured === null ? <p className="store-note">{t('Der Steam Store ist gerade nicht erreichbar.', 'The Steam Store is not reachable right now.')}</p>
          : <ul className="store-list" role="tabpanel">{featured[category].map(item => <StoreCard key={item.appId} item={item} onOpen={onOpen} />)}</ul>}
    </section>
  );
}

export function StorePage({ api, category, onCategory, onOpen }: { api: Api; category: StoreCategory; onCategory: (category: StoreCategory) => void; onOpen: (appId: number) => void }) {
  const t = useTranslation();
  const featured = useFeatured(api);
  const categories = useCategories();
  return (
    <section className="store-page" aria-label="Steam Store">
      <div className="page-heading"><h1>Steam Store</h1></div>
      <div className="store-tabs" role="tablist" aria-label={t('Store-Kategorien', 'Store categories')}>
        {categories.map(([id, label]) => (
          <button key={id} type="button" role="tab" aria-selected={category === id} onClick={() => onCategory(id)}>{label}</button>
        ))}
      </div>
      {featured === undefined ? <p className="store-note">{t('Steam Store wird geladen …', 'Loading Steam Store…')}</p>
        : featured === null ? <p className="store-note">{t('Der Steam Store ist gerade nicht erreichbar.', 'The Steam Store is not reachable right now.')}</p>
          : <ul className="store-grid" role="tabpanel">{featured[category].map(item => <StoreCard key={item.appId} item={item} onOpen={onOpen} />)}</ul>}
    </section>
  );
}

/** Store facts, description and screenshots; used by game pages and store app pages. */
export function StoreInfo({ details, api }: { details: StoreDetails; api: Api }) {
  const t = useTranslation();
  const language = useLanguage();
  const [shot, setShot] = useState(0);
  const facts: [string, string | null][] = [
    [t('Entwickler', 'Developer'), details.developers.join(', ') || null],
    [t('Publisher', 'Publisher'), details.publishers.join(', ') || null],
    [t('Erscheinungsdatum', 'Release date'), details.releaseDate],
    [t('Genres', 'Genres'), details.genres.join(', ') || null],
    [t('Preis', 'Price'), details.isFree ? t('Kostenlos', 'Free') : details.price && (details.discountPercent ? `${details.price} (−${details.discountPercent} %)` : details.price)],
  ];
  return (
    <section className="store-info" aria-label={t('Über das Spiel', 'About the game')}>
      <div className="store-about">
        <h2>{t('Über das Spiel', 'About the game')}</h2>
        {details.shortDescription && <p className="store-description">{details.shortDescription}</p>}
        {details.screenshots.length > 0 && (
          <div className="store-gallery">
            <img className="store-shot" src={details.screenshots[shot]} alt={t(`Screenshot ${shot + 1} von ${details.name}`, `Screenshot ${shot + 1} of ${details.name}`)} decoding="async" />
            <div className="store-thumbs">
              {details.screenshots.map((src, index) => (
                <button key={src} type="button" aria-label={t(`Screenshot ${index + 1}`, `Screenshot ${index + 1}`)} aria-pressed={index === shot} onClick={() => setShot(index)}>
                  <img src={src} alt="" loading="lazy" decoding="async" draggable={false} />
                </button>
              ))}
            </div>
          </div>
        )}
      </div>
      <aside className="store-side">
        {(details.metacritic != null || details.recommendations != null) && (
          <div className="store-score">
            {details.metacritic != null && <span className="score-badge" aria-label={`Metacritic ${details.metacritic}`}>{details.metacritic}</span>}
            <span>
              <strong>{details.metacritic != null ? 'Metacritic' : t('Steam-Rezensionen', 'Steam reviews')}</strong>
              {details.recommendations != null && <span>{t(`${details.recommendations.toLocaleString(language)} Empfehlungen`, `${details.recommendations.toLocaleString(language)} recommendations`)}</span>}
            </span>
          </div>
        )}
        <dl className="store-facts">
          {facts.filter(([, value]) => value).map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}
        </dl>
        {details.features.length > 0 && <ul className="store-features" aria-label={t('Funktionen', 'Features')}>{details.features.slice(0, 10).map(f => <li key={f}>{f}</li>)}</ul>}
        <button type="button" className="stage-button" onClick={() => void api.store.open(details.appId).catch(console.error)}>
          <Icon name="external" />{t('Im Steam Store öffnen', 'Open in Steam Store')}
        </button>
      </aside>
    </section>
  );
}

/** A store app outside the library. */
export function StoreAppPage({ api, appId, onBack }: { api: Api; appId: number; onBack: () => void }) {
  const t = useTranslation();
  const details = useStoreDetails(api, { appId });
  return (
    <section className="details store-app" aria-label={details?.name ?? 'Steam Store'}>
      <div className="game-stage detail-stage">
        <span className="hero-art" aria-hidden="true">{details?.background && <img src={details.background} alt="" decoding="async" />}</span>
        <button type="button" className="stage-button detail-back" onClick={onBack}><Icon name="back" />{t('Zurück', 'Back')}</button>
        <div className="stage-content">
          <div className="detail-heading">
            {details?.headerImage && <img className="store-header" src={details.headerImage} alt="" decoding="async" />}
            <div>
              <h1 className="stage-title">{details?.name ?? (details === null ? t('Nicht verfügbar', 'Not available') : t('Wird geladen …', 'Loading…'))}</h1>
              <p className="stage-meta">Steam Store{details?.price && ` · ${details.price}`}{details?.isFree && ` · ${t('Kostenlos', 'Free')}`}</p>
            </div>
          </div>
          <div className="detail-actions">
            <button type="button" className="primary" onClick={() => void api.store.open(appId).catch(console.error)}>{t('Im Steam Store öffnen', 'Open in Steam Store')}</button>
          </div>
        </div>
      </div>
      <MarketPanel api={api} target={{ appId }} />
      {details && <StoreInfo details={details} api={api} />}
      {details === null && <p className="store-note">{t('Zu diesem Titel liefert Steam gerade keine Details.', 'Steam returns no details for this title right now.')}</p>}
    </section>
  );
}

/** Steam store section of a library game page; renders nothing without a Steam match. */
export function GameStoreInfo({ api, gameId }: { api: Api; gameId: string }) {
  const details = useStoreDetails(api, { gameId });
  return details ? <StoreInfo details={details} api={api} /> : null;
}
