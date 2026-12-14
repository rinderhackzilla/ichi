import type { Api, StoreTarget } from '../shared/ipc/api';
import { useLanguage, useTranslation } from '../shared/locale';
import { useStoreValue } from './Store';

/** Formats cents of `currency` for the UI language. */
export function formatMoney(cents: number, currency: string, language: string) {
  return new Intl.NumberFormat(language, { style: 'currency', currency }).format(cents / 100);
}

/**
 * SteamDB-style market data (ADR-0019): current Steam players and the best current prices with the historic low.
 * Renders nothing while loading, when switched off, or when neither value is known.
 */
export function MarketPanel({ api, target }: { api: Api; target: StoreTarget }) {
  const t = useTranslation();
  const language = useLanguage();
  const info = useStoreValue(() => api.store.market(target), `market:${JSON.stringify(target)}`);
  if (!info || !info.enabled || (info.currentPlayers == null && !info.prices)) return null;
  const prices = info.prices;
  const best = prices?.deals[0];
  const money = (cents: number) => formatMoney(cents, prices?.currency ?? 'USD', language);
  const date = prices?.historicLowAt ? new Intl.DateTimeFormat(language, { dateStyle: 'medium' }).format(new Date(prices.historicLowAt)) : null;

  return (
    <section className="market" aria-label={t('Marktdaten', 'Market data')}>
      <h2>{t('Marktdaten', 'Market data')}</h2>
      <div className="market-tiles">
        {info.currentPlayers != null && (
          <div className="market-tile">
            <span className="market-label">{t('Spieler gerade', 'Playing right now')}</span>
            <strong className="market-value">{info.currentPlayers.toLocaleString(language)}</strong>
            <span className="market-note">{t('auf Steam', 'on Steam')}</span>
          </div>
        )}
        {best && (
          <div className="market-tile market-best">
            <span className="market-label">{t('Bester Preis', 'Best price')}</span>
            <strong className="market-value">{money(best.priceCents)}</strong>
            <span className="market-note">
              {best.store}{best.savingsPercent > 0 && <> · <span className="market-saving">−{best.savingsPercent} %</span></>}
            </span>
          </div>
        )}
        {prices?.historicLowCents != null && (
          <div className="market-tile">
            <span className="market-label">{t('Historisches Tief', 'Historic low')}</span>
            <strong className="market-value">{money(prices.historicLowCents)}</strong>
            {date && <span className="market-note">{date}</span>}
          </div>
        )}
      </div>
      {prices && prices.deals.length > 1 && (
        <table className="market-deals">
          <caption className="sr-only">{t('Aktuelle Angebote', 'Current deals')}</caption>
          <thead><tr><th scope="col">{t('Shop', 'Store')}</th><th scope="col">{t('Preis', 'Price')}</th><th scope="col">{t('Normal', 'Regular')}</th><th scope="col">{t('Rabatt', 'Discount')}</th></tr></thead>
          <tbody>
            {prices.deals.map(deal => (
              <tr key={deal.store}>
                <th scope="row">{deal.store}</th>
                <td>{money(deal.priceCents)}</td>
                <td>{deal.retailCents > deal.priceCents ? <s>{money(deal.retailCents)}</s> : money(deal.retailCents)}</td>
                <td>{deal.savingsPercent > 0 ? `−${deal.savingsPercent} %` : '–'}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <p className="market-source">{prices
        ? t(`Preise in ${prices.currency} laut CheapShark, ohne Gewähr. Spielerzahl von Steam.`, `Prices in ${prices.currency} from CheapShark, without guarantee. Player count from Steam.`)
        : t('Spielerzahl von Steam.', 'Player count from Steam.')}</p>
    </section>
  );
}
