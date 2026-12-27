import { useCallback, useEffect, useMemo, useState } from 'react';
import { ArrowLeftRight, ArrowRightLeft, HelpCircle, RefreshCw } from 'lucide-react';
import bundledTooltips from '@data/currency-tooltips.json';
import { getCurrencyRates } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import type { CurrencyRate, CurrencyTooltip } from '@/types/contracts';
import { Sparkline } from './Sparkline';

const FALLBACK_TOOLTIPS = bundledTooltips as Record<string, CurrencyTooltip>;

function formatNumber(value: number): string {
  if (!Number.isFinite(value)) {
    return '0';
  }
  if (value === 0) {
    return '0';
  }
  if (value >= 100) {
    return value.toFixed(1);
  }
  if (value >= 1) {
    return value.toFixed(2);
  }
  return value.toFixed(4);
}

function formatShortLabel(rate: CurrencyRate | undefined, fallbackId: string): string {
  if (!rate) {
    return fallbackId;
  }
  return rate.name;
}

export function CurrencyConverterPopup() {
  const settings = useOverlayStore((s) => s.settings);
  const currencyRates = useOverlayStore((s) => s.currencyRates);
  const currencyTooltips = useOverlayStore((s) => s.currencyTooltips);
  const converterPair = useOverlayStore((s) => s.converterPair);
  const setCurrencyRates = useOverlayStore((s) => s.setCurrencyRates);
  const setConverterPair = useOverlayStore((s) => s.setConverterPair);
  const setToast = useOverlayStore((s) => s.setToast);

  const [amountInput, setAmountInput] = useState<string>('1');
  const [loading, setLoading] = useState(false);
  const [selectedTooltipId, setSelectedTooltipId] = useState<string | null>(null);

  const activeLeague = settings?.league ?? 'Standard';
  const tooltips =
    Object.keys(currencyTooltips).length > 0 ? currencyTooltips : FALLBACK_TOOLTIPS;

  const refreshRates = useCallback(
    async (forceRefresh = false) => {
      setLoading(true);
      try {
        const next = await getCurrencyRates(activeLeague, forceRefresh);
        if (next.length > 0) {
          setCurrencyRates(next);
        }
      } catch (err: unknown) {
        setToast({
          level: 'warn',
          message: err instanceof Error ? err.message : 'Failed to refresh currency rates.',
        });
      } finally {
        setLoading(false);
      }
    },
    [activeLeague, setCurrencyRates, setToast],
  );

  useEffect(() => {
    if (currencyRates.length === 0) {
      void refreshRates(false);
    }
  }, [currencyRates.length, refreshRates]);

  const [fromId, toId] = converterPair;

  const fromRate = useMemo(
    () => currencyRates.find((r) => r.id === fromId) ?? currencyRates[0],
    [currencyRates, fromId],
  );
  const toRate = useMemo(
    () =>
      currencyRates.find((r) => r.id === toId) ??
      currencyRates.find((r) => r.id === 'exalted') ??
      currencyRates[0],
    [currencyRates, toId],
  );

  const parsedAmount = useMemo(() => {
    const trimmed = amountInput.trim();
    if (!trimmed) {
      return 0;
    }
    const n = Number(trimmed);
    return Number.isFinite(n) && n >= 0 ? n : 0;
  }, [amountInput]);

  const unitRate =
    fromRate && toRate && toRate.exaltedValue > 0
      ? fromRate.exaltedValue / toRate.exaltedValue
      : 0;
  const inverseRate = unitRate > 0 ? 1 / unitRate : 0;
  const convertedAmount = parsedAmount * unitRate;
  const isStale = Boolean(fromRate?.isStale || toRate?.isStale);

  const activeTooltip =
    (selectedTooltipId && tooltips[selectedTooltipId]) ||
    (fromRate && tooltips[fromRate.id]) ||
    null;

  const handleSwap = () => {
    if (!fromRate || !toRate) {
      return;
    }
    setConverterPair([toRate.id, fromRate.id]);
  };

  return (
    <section
      className="poe-panel poe-panel-elevated pointer-events-auto max-h-[82vh] w-full max-w-md overflow-y-auto p-4 text-xs"
      data-testid="demo-preview-currency-exchange"
      data-hit-rect="currency-converter-popup"
      aria-label="Currency Exchange Converter"
    >
      <header className="mb-3 flex items-center justify-between gap-2 border-b border-[var(--poe-border)] pb-2">
        <div className="flex items-center gap-2">
          <ArrowRightLeft className="h-3.5 w-3.5 text-[var(--poe-accent)]" />
          <div>
            <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
              Currency Exchange
            </h2>
            <p className="text-[10px] text-[var(--poe-text-muted)]">{activeLeague}</p>
          </div>
        </div>
        <div className="flex items-center gap-1.5">
          {isStale ? (
            <span
              data-testid="currency-stale-badge"
              className="rounded border px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wider"
              style={{
                borderColor: 'color-mix(in srgb, var(--poe-warn) 50%, transparent)',
                backgroundColor: 'color-mix(in srgb, var(--poe-warn) 14%, transparent)',
                color: 'var(--poe-warn)',
              }}
            >
              Stale
            </span>
          ) : null}
          <button
            type="button"
            onClick={() => void refreshRates(true)}
            disabled={loading}
            aria-label="Refresh currency rates"
            className="rounded border border-[var(--poe-border)] p-1 text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)] disabled:opacity-50"
          >
            <RefreshCw className={`h-3 w-3 ${loading ? 'animate-spin' : ''}`} />
          </button>
        </div>
      </header>

      {currencyRates.length === 0 ? (
        <p className="py-6 text-center text-[var(--poe-text-muted)]">
          {loading ? 'Loading live currency rates...' : 'No currency rates available.'}
        </p>
      ) : (
        <>
          <div className="grid grid-cols-[1fr_auto_1fr] items-end gap-2">
            <label className="space-y-1">
              <span className="text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
                From
              </span>
              <select
                aria-label="From currency"
                value={fromRate?.id ?? ''}
                onChange={(e) => setConverterPair([e.target.value, toRate?.id ?? 'exalted'])}
                className="w-full rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] px-2 py-1.5 text-xs text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
              >
                {currencyRates.map((rate) => (
                  <option key={rate.id} value={rate.id}>
                    {rate.name}
                  </option>
                ))}
              </select>
            </label>

            <button
              type="button"
              onClick={handleSwap}
              aria-label="Swap currencies"
              title="Swap currencies"
              className="rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] p-1.5 text-[var(--poe-accent-bright)] transition-colors hover:border-[var(--poe-border-strong)]"
            >
              <ArrowLeftRight className="h-3.5 w-3.5" />
            </button>

            <label className="space-y-1">
              <span className="text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
                To
              </span>
              <select
                aria-label="To currency"
                value={toRate?.id ?? ''}
                onChange={(e) => setConverterPair([fromRate?.id ?? 'divine', e.target.value])}
                className="w-full rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] px-2 py-1.5 text-xs text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
              >
                {currencyRates.map((rate) => (
                  <option key={rate.id} value={rate.id}>
                    {rate.name}
                  </option>
                ))}
              </select>
            </label>
          </div>

          <div className="mt-2.5 flex items-center gap-2 rounded bg-[var(--poe-surface-subtle)] px-3 py-2">
            <input
              type="number"
              min="0"
              step="any"
              aria-label="Amount to convert"
              value={amountInput}
              onChange={(e) => setAmountInput(e.target.value)}
              className="poe-tabular w-24 rounded border border-[var(--poe-border)] bg-black/25 px-2 py-1 text-sm font-medium text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
            />
            <span className="text-[var(--poe-text-muted)]">=</span>
            <span
              data-testid="conversion-result"
              className="poe-tabular ml-auto text-right text-base font-semibold text-[var(--poe-accent-bright)]"
            >
              {formatNumber(convertedAmount)} {formatShortLabel(toRate, toId)}
            </span>
          </div>

          {fromRate && toRate && unitRate > 0 ? (
            <div className="poe-tabular mt-1.5 flex items-center justify-between text-[10px] text-[var(--poe-text-muted)]">
              <span>
                1 {fromRate.name} = {formatNumber(unitRate)} {toRate.name}
              </span>
              <span>
                1 {toRate.name} = {formatNumber(inverseRate)} {fromRate.name}
              </span>
            </div>
          ) : null}

          {activeTooltip ? (
            <div
              data-testid="currency-tooltip-card"
              className="mt-3 rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)]/70 p-2.5 text-[11px]"
            >
              <div className="mb-1 flex items-center gap-1.5 text-[var(--poe-accent-bright)]">
                <HelpCircle className="h-3.5 w-3.5 shrink-0" />
                <span className="font-semibold">What does {activeTooltip.name} do?</span>
              </div>
              <p className="text-[var(--poe-text)]">{activeTooltip.shortSummary}</p>
              <p className="mt-1 text-[10px] text-[var(--poe-text-muted)]">
                Tip: {activeTooltip.craftingTip}
              </p>
            </div>
          ) : null}

          <div className="mt-3 border-t border-[var(--poe-border)] pt-2">
            <p className="mb-1.5 text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
              7-Day Trend (Exalted Value)
            </p>
            <ul className="space-y-1">
              {currencyRates.slice(0, 6).map((rate) => {
                const positive = rate.change7dPct >= 0;
                const hasTooltip = Boolean(tooltips[rate.id]);
                return (
                  <li
                    key={rate.id}
                    onMouseEnter={() => {
                      if (hasTooltip) {
                        setSelectedTooltipId(rate.id);
                      }
                    }}
                    className="flex items-center justify-between gap-2 rounded px-1.5 py-1 transition-colors hover:bg-[var(--poe-surface-subtle)]"
                  >
                    <button
                      type="button"
                      onClick={() => {
                        setConverterPair([rate.id, rate.id === 'exalted' ? 'divine' : 'exalted']);
                        if (hasTooltip) {
                          setSelectedTooltipId(rate.id);
                        }
                      }}
                      className="min-w-0 flex-1 truncate text-left text-[11px] text-[var(--poe-text)]"
                    >
                      {rate.name}
                    </button>
                    <Sparkline data={rate.sparkline7d} changePct={rate.change7dPct} />
                    <span className="poe-tabular w-14 text-right text-[11px] font-medium text-[var(--poe-accent-bright)]">
                      {formatNumber(rate.exaltedValue)} Ex
                    </span>
                    <span
                      className="poe-tabular w-12 text-right text-[10px] font-medium"
                      style={{ color: positive ? 'var(--poe-good)' : 'var(--poe-bad)' }}
                    >
                      {positive ? '+' : ''}
                      {rate.change7dPct.toFixed(1)}%
                    </span>
                  </li>
                );
              })}
            </ul>
          </div>
        </>
      )}

      <p className="mt-3 text-[10px] text-[var(--poe-text-muted)]">
        Press Esc to return focus to PoE 2.
      </p>
    </section>
  );
}
