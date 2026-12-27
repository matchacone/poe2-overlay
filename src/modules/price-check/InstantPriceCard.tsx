import { ExternalLink } from 'lucide-react';
import { openExternalUrl } from '@/lib/ipc';
import { Sparkline } from '@/modules/currency-exchange';
import type { CurrencyAmount, PriceCheckResult } from '@/types/contracts';

function formatPrice(price: CurrencyAmount | null): string {
  if (!price) {
    return '—';
  }
  const unit =
    price.currency === 'divine'
      ? 'Div'
      : price.currency === 'exalted'
        ? 'Ex'
        : price.currency;
  const formatted = price.amount >= 100 ? price.amount.toFixed(1) : price.amount.toFixed(2);
  return `${formatted} ${unit}`;
}

export function InstantPriceCard({ result }: { result: PriceCheckResult }) {
  const positive = (result.change7dPct ?? 0) >= 0;

  const handleOpenTrade = () => {
    if (result.tradeUrl) {
      void openExternalUrl(result.tradeUrl);
    }
  };

  return (
    <div data-testid="instant-price-card" className="space-y-3">
      <div className="poe-tabular flex items-center justify-between rounded bg-[var(--poe-surface-subtle)] px-3 py-2.5">
        <div>
          <p className="text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
            Median Value
          </p>
          <p className="text-xl font-semibold text-[var(--poe-accent-bright)]">
            {formatPrice(result.medianPrice)}
          </p>
        </div>
        <div className="flex flex-col items-end gap-1">
          {result.isStale ? (
            <span
              data-testid="instant-stale-badge"
              className="rounded border px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wider"
              style={{
                borderColor: 'color-mix(in srgb, var(--poe-warn) 50%, transparent)',
                backgroundColor: 'color-mix(in srgb, var(--poe-warn) 14%, transparent)',
                color: 'var(--poe-warn)',
              }}
            >
              Stale
            </span>
          ) : (
            <span className="text-[10px] uppercase tracking-wider text-[var(--poe-good)]">
              Cached
            </span>
          )}
          <span className="text-[11px] text-[var(--poe-text-muted)]">
            Min: {formatPrice(result.minPrice)}
          </span>
        </div>
      </div>

      {result.sparkline7d.length > 0 ? (
        <div className="flex items-center justify-between rounded border border-[var(--poe-border)] px-3 py-2">
          <div>
            <p className="text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
              7d Trend
            </p>
            {result.change7dPct !== null ? (
              <p
                className="poe-tabular text-xs font-semibold"
                style={{ color: positive ? 'var(--poe-good)' : 'var(--poe-bad)' }}
              >
                {positive ? '+' : ''}
                {result.change7dPct.toFixed(1)}%
              </p>
            ) : null}
          </div>
          <Sparkline data={result.sparkline7d} changePct={result.change7dPct ?? 0} width={110} height={28} />
        </div>
      ) : null}

      <div className="poe-tabular flex items-center justify-between text-[11px] text-[var(--poe-text-muted)]">
        <span>
          Liquidity: <strong className="text-[var(--poe-text)]">{result.liquidity?.toFixed(0) ?? '—'}</strong>
        </span>
        {result.p25Exalted !== null && result.p75Exalted !== null ? (
          <span>
            Range: {result.p25Exalted.toFixed(1)}–{result.p75Exalted.toFixed(1)} Ex
          </span>
        ) : null}
      </div>

      {result.tradeUrl ? (
        <button
          type="button"
          onClick={handleOpenTrade}
          className="inline-flex w-full items-center justify-center gap-1.5 rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/15 px-3 py-1.5 text-xs font-medium text-[var(--poe-accent-bright)] transition-colors hover:bg-[var(--poe-accent)]/25"
        >
          <ExternalLink className="h-3.5 w-3.5" />
          <span>Open on Trade Site</span>
        </button>
      ) : null}
    </div>
  );
}
