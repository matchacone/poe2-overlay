import { useEffect, useState } from 'react';
import { Clock, ExternalLink, Search } from 'lucide-react';
import { openExternalUrl, searchTradeItem } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import type {
  ParsedItem,
  PriceCheckResult,
  PriceFilterSelection,
} from '@/types/contracts';
import { PriceHistogram } from './PriceHistogram';

interface RareFilterPanelProps {
  item: ParsedItem;
  league: string;
  initialFilters: PriceFilterSelection[];
}

export function RareFilterPanel({ item, league, initialFilters }: RareFilterPanelProps) {
  const rateLimit = useOverlayStore((s) => s.rateLimit);
  const setRateLimit = useOverlayStore((s) => s.setRateLimit);
  const setToast = useOverlayStore((s) => s.setToast);

  const [filters, setFilters] = useState<PriceFilterSelection[]>(initialFilters);
  const [searching, setSearching] = useState(false);
  const [result, setResult] = useState<PriceCheckResult | null>(null);
  const [countdownSecs, setCountdownSecs] = useState<number>(0);

  useEffect(() => {
    setFilters(initialFilters);
  }, [initialFilters]);

  useEffect(() => {
    if (!rateLimit || rateLimit.retryAfterMs <= 0) {
      setCountdownSecs(0);
      return;
    }
    const deadline = Date.now() + rateLimit.retryAfterMs;
    const tick = () => {
      const rem = Math.max(0, Math.ceil((deadline - Date.now()) / 1000));
      setCountdownSecs(rem);
      if (rem === 0) {
        setRateLimit(null);
      }
    };
    tick();
    const timer = window.setInterval(tick, 500);
    return () => window.clearInterval(timer);
  }, [rateLimit, setRateLimit]);

  const toggleFilter = (index: number) => {
    setFilters((prev) =>
      prev.map((f, i) => (i === index ? { ...f, enabled: !f.enabled } : f)),
    );
  };

  const updateMin = (index: number, raw: string) => {
    const trimmed = raw.trim();
    const num = trimmed === '' ? null : Number(trimmed);
    setFilters((prev) =>
      prev.map((f, i) =>
        i === index
          ? { ...f, min: num !== null && Number.isFinite(num) ? num : null }
          : f,
      ),
    );
  };

  const handleSearch = async () => {
    if (countdownSecs > 0) {
      return;
    }
    setSearching(true);
    try {
      const res = await searchTradeItem(league, item, filters);
      setResult(res);
    } catch (err: unknown) {
      const msg =
        err instanceof Error
          ? err.message
          : typeof err === 'object' && err !== null && 'message' in err
            ? String((err as { message: unknown }).message)
            : 'Trade search failed.';
      setToast({ level: 'warn', message: msg });
    } finally {
      setSearching(false);
    }
  };

  const medianLabel = result?.medianPrice
    ? `${result.medianPrice.amount.toFixed(1)} ${result.medianPrice.currency === 'divine' ? 'Div' : 'Ex'}`
    : undefined;

  return (
    <div className="space-y-3" data-testid="rare-filter-panel">
      {countdownSecs > 0 ? (
        <div
          data-testid="rate-limit-banner"
          className="poe-tabular flex items-center gap-2 rounded border px-2.5 py-1.5 text-[11px]"
          style={{
            borderColor: 'color-mix(in srgb, var(--poe-warn) 50%, transparent)',
            backgroundColor: 'color-mix(in srgb, var(--poe-warn) 14%, transparent)',
            color: 'var(--poe-warn)',
          }}
        >
          <Clock className="h-3.5 w-3.5 shrink-0" />
          <span>Rate limited — retry available in {countdownSecs}s.</span>
        </div>
      ) : null}

      {filters.length > 0 ? (
        <ul className="space-y-1">
          {filters.map((filter, index) => (
            <li
              key={`${filter.kind}-${filter.label}-${index}`}
              className="flex items-center justify-between gap-2 rounded px-1.5 py-1 text-[11px] hover:bg-[var(--poe-surface-subtle)]"
            >
              <label className="flex min-w-0 flex-1 cursor-pointer items-center gap-2">
                <input
                  type="checkbox"
                  checked={filter.enabled}
                  onChange={() => toggleFilter(index)}
                  className="accent-[var(--poe-accent)]"
                />
                <span className="truncate text-[var(--poe-text)]">{filter.label}</span>
              </label>
              <input
                type="number"
                aria-label={`Min value for ${filter.label}`}
                value={filter.min ?? ''}
                onChange={(e) => updateMin(index, e.target.value)}
                placeholder="min"
                className="poe-tabular w-14 rounded border border-[var(--poe-border)] bg-black/25 px-1.5 py-0.5 text-right text-[10px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
              />
            </li>
          ))}
        </ul>
      ) : (
        <p className="text-[11px] text-[var(--poe-text-muted)]">No trade filters available.</p>
      )}

      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={() => void handleSearch()}
          disabled={searching || countdownSecs > 0}
          className="inline-flex flex-1 items-center justify-center gap-1.5 rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 px-3 py-1.5 text-xs font-medium text-[var(--poe-accent-bright)] transition-colors hover:bg-[var(--poe-accent)]/30 disabled:opacity-50"
        >
          <Search className="h-3.5 w-3.5" />
          <span>{searching ? 'Searching...' : countdownSecs > 0 ? `Wait ${countdownSecs}s` : 'Search Trade'}</span>
        </button>

        {result?.tradeUrl ? (
          <button
            type="button"
            onClick={() => void openExternalUrl(result.tradeUrl!)}
            aria-label="Open on Trade Site"
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2.5 py-1.5 text-[11px] text-[var(--poe-text)] transition-colors hover:bg-[var(--poe-surface-subtle)]"
          >
            <ExternalLink className="h-3.5 w-3.5" />
            <span>Trade</span>
          </button>
        ) : null}
      </div>

      {result ? (
        <div className="space-y-2 border-t border-[var(--poe-border)] pt-2">
          <PriceHistogram
            buckets={result.histogram}
            medianLabel={medianLabel}
            p25Exalted={result.p25Exalted}
            p75Exalted={result.p75Exalted}
          />

          {result.listings.length > 0 ? (
            <ul className="poe-tabular max-h-36 space-y-1 overflow-y-auto text-[10px]">
              {result.listings.slice(0, 10).map((listing, idx) => (
                <li
                  key={`${listing.accountName}-${idx}`}
                  className="flex items-center justify-between rounded bg-[var(--poe-surface-subtle)]/60 px-2 py-1"
                >
                  <span className="truncate text-[var(--poe-text-muted)]">
                    {listing.accountName}
                  </span>
                  <span className="font-semibold text-[var(--poe-accent-bright)]">
                    {listing.price.amount} {listing.price.currency}
                  </span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-[11px] text-[var(--poe-text-muted)]">No matching listings found.</p>
          )}
        </div>
      ) : null}
    </div>
  );
}
