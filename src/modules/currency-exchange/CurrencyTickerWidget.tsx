import { GripVertical } from 'lucide-react';
import bundledTooltips from '@data/currency-tooltips.json';
import { useOverlayStore } from '@/lib/store';
import { WidgetFrame } from '@/modules/overlay-shell/WidgetFrame';
import type { CurrencyRate, CurrencyTooltip } from '@/types/contracts';

const FALLBACK_TOOLTIPS = bundledTooltips as Record<string, CurrencyTooltip>;
const DEFAULT_PAIRS: Array<[string, string]> = [
  ['divine', 'exalted'],
  ['chaos', 'exalted'],
];

const SHORT_SYMBOLS: Record<string, string> = {
  divine: 'Div',
  exalted: 'Ex',
  chaos: 'Chaos',
  annul: 'Annul',
  regal: 'Regal',
  alch: 'Alch',
  vaal: 'Vaal',
  mirror: 'Mir',
};

function shortLabel(id: string): string {
  return SHORT_SYMBOLS[id] ?? id.slice(0, 4).toUpperCase();
}

function formatTickerRatio(from: CurrencyRate, to: CurrencyRate): string {
  if (to.exaltedValue <= 0) {
    return '—';
  }
  const ratio = from.exaltedValue / to.exaltedValue;
  return ratio >= 100 ? ratio.toFixed(1) : ratio >= 1 ? ratio.toFixed(2) : ratio.toFixed(3);
}

export function CurrencyTickerWidget() {
  const layout = useOverlayStore((s) => s.layouts.find((w) => w.id === 'currency-ticker'));
  const settings = useOverlayStore((s) => s.settings);
  const currencyRates = useOverlayStore((s) => s.currencyRates);
  const currencyTooltips = useOverlayStore((s) => s.currencyTooltips);
  const simulatedState = useOverlayStore((s) => s.simulatedState);
  const setConverterPair = useOverlayStore((s) => s.setConverterPair);
  const setSimulatedState = useOverlayStore((s) => s.setSimulatedState);

  const editMode = simulatedState === 'edit-layout';
  if (!layout || (!layout.pinned && !editMode)) {
    return null;
  }

  const pairs =
    settings?.tickerPairs && settings.tickerPairs.length > 0
      ? settings.tickerPairs
      : DEFAULT_PAIRS;
  const tooltips =
    Object.keys(currencyTooltips).length > 0 ? currencyTooltips : FALLBACK_TOOLTIPS;
  const isStale = currencyRates.length > 0 && currencyRates.every((r) => r.isStale);

  return (
    <WidgetFrame widgetId="currency-ticker" label="Currency Ticker" editMode={editMode}>
      {({ onDragStart }) => (
        <div
          data-testid="currency-ticker-widget"
          className="poe-panel pointer-events-auto flex items-center gap-1.5 whitespace-nowrap px-2 py-1.5 text-[11px]"
        >
          <button
            type="button"
            onPointerDown={onDragStart}
            aria-label="Drag currency ticker"
            title="Drag to move currency ticker"
            className="flex cursor-grab items-center rounded p-0.5 text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-accent-bright)] active:cursor-grabbing"
            style={{ touchAction: 'none' }}
          >
            <GripVertical className="h-3 w-3" />
          </button>

          {isStale ? (
            <span
              title="Showing cached or fallback rates"
              data-testid="ticker-stale-dot"
              className="h-1.5 w-1.5 shrink-0 rounded-full"
              style={{ backgroundColor: 'var(--poe-warn)' }}
            />
          ) : null}

          <div className="flex items-center gap-1.5">
            {pairs.map(([fromId, toId]) => {
              const from = currencyRates.find((r) => r.id === fromId);
              const to = currencyRates.find((r) => r.id === toId);
              const ratioText = from && to ? formatTickerRatio(from, to) : '—';
              const delta = from?.change7dPct ?? 0;
              const positive = delta >= 0;
              const tooltipText = tooltips[fromId]?.shortSummary ?? `${shortLabel(fromId)} to ${shortLabel(toId)}`;

              return (
                <button
                  key={`${fromId}-${toId}`}
                  type="button"
                  title={tooltipText}
                  onClick={() => {
                    setConverterPair([fromId, toId]);
                    setSimulatedState('currency-exchange');
                  }}
                  className="poe-tabular flex items-center gap-1.5 rounded border border-transparent px-1.5 py-0.5 transition-colors hover:border-[var(--poe-border)] hover:bg-[var(--poe-surface-subtle)]"
                >
                  <span className="font-medium text-[var(--poe-text)]">
                    1 {shortLabel(fromId)}
                  </span>
                  <span className="text-[var(--poe-text-muted)]">=</span>
                  <span className="font-semibold text-[var(--poe-accent-bright)]">
                    {ratioText} {shortLabel(toId)}
                  </span>
                  {from ? (
                    <span
                      className="text-[10px]"
                      style={{ color: positive ? 'var(--poe-good)' : 'var(--poe-bad)' }}
                    >
                      {positive ? '+' : ''}
                      {delta.toFixed(1)}%
                    </span>
                  ) : null}
                </button>
              );
            })}
          </div>
        </div>
      )}
    </WidgetFrame>
  );
}
