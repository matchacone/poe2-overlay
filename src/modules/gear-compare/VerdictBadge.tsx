import type { GearDiffResult } from '@/types/contracts';

const VERDICT_META: Record<
  GearDiffResult['verdict'],
  { label: string; colorVar: string }
> = {
  upgrade: { label: 'Upgrade', colorVar: 'var(--poe-good)' },
  sidegrade: { label: 'Sidegrade', colorVar: 'var(--poe-accent)' },
  downgrade: { label: 'Downgrade', colorVar: 'var(--poe-bad)' },
};

export function VerdictBadge({
  verdict,
  delta,
}: {
  verdict: GearDiffResult['verdict'];
  delta: number;
}) {
  const meta = VERDICT_META[verdict];
  const sign = delta > 0 ? '+' : '';
  return (
    <span
      data-testid="verdict-badge"
      className="poe-tabular inline-flex items-center gap-1.5 rounded border px-2 py-0.5 text-[11px] font-medium"
      style={{
        borderColor: `color-mix(in srgb, ${meta.colorVar} 45%, transparent)`,
        backgroundColor: `color-mix(in srgb, ${meta.colorVar} 15%, transparent)`,
        color: meta.colorVar,
      }}
    >
      <span>{meta.label}</span>
      <span>{`${sign}${delta.toFixed(1)}`}</span>
    </span>
  );
}
