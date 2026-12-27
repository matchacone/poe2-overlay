import type { PriceHistogramBucket } from '@/types/contracts';

interface PriceHistogramProps {
  buckets: PriceHistogramBucket[];
  medianLabel?: string;
  p25Exalted?: number | null;
  p75Exalted?: number | null;
}

export function PriceHistogram({
  buckets,
  medianLabel,
  p25Exalted,
  p75Exalted,
}: PriceHistogramProps) {
  if (buckets.length === 0) {
    return null;
  }

  const maxCount = Math.max(1, ...buckets.map((b) => b.count));

  return (
    <div
      data-testid="price-histogram"
      className="rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)]/50 p-2.5"
    >
      <div className="poe-tabular mb-2 flex items-baseline justify-between text-[11px]">
        <span className="font-medium text-[var(--poe-accent-bright)]">
          Median: {medianLabel ?? '—'}
        </span>
        {p25Exalted !== null && p25Exalted !== undefined && p75Exalted !== null && p75Exalted !== undefined ? (
          <span className="text-[10px] text-[var(--poe-text-muted)]">
            p25–p75: {p25Exalted.toFixed(1)}–{p75Exalted.toFixed(1)} Ex
          </span>
        ) : null}
      </div>

      <div className="flex h-16 items-end gap-1.5" role="list" aria-label="Price distribution histogram">
        {buckets.map((bucket) => {
          const pct = Math.max(8, Math.round((bucket.count / maxCount) * 100));
          return (
            <div
              key={`${bucket.label}-${bucket.minExalted}`}
              role="listitem"
              title={`${bucket.label} Ex: ${bucket.count} listings`}
              className="flex flex-1 flex-col items-center gap-1"
            >
              <span className="poe-tabular text-[9px] text-[var(--poe-text-muted)]">
                {bucket.count}
              </span>
              <div
                data-testid="histogram-bar"
                className="w-full rounded-t"
                style={{
                  height: `${pct}%`,
                  minHeight: '4px',
                  backgroundColor: 'var(--poe-accent)',
                  opacity: bucket.count > 0 ? 0.85 : 0.25,
                }}
              />
              <span className="poe-tabular truncate text-[9px] text-[var(--poe-text-muted)]">
                {bucket.label}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
