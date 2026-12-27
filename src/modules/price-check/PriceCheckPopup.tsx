import { useEffect, useState } from 'react';
import { Tag } from 'lucide-react';
import { buildPriceFilters, isTauriRuntime, lookupInstantPrice } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import type { ItemMod, ParsedItem, PriceCheckResult, PriceFilterSelection } from '@/types/contracts';
import { InstantPriceCard } from './InstantPriceCard';
import { RareFilterPanel } from './RareFilterPanel';

function formatModBadge(mod: ItemMod): string {
  if (mod.isPrefix === true && mod.tier !== null) {
    return `P${mod.tier}`;
  }
  if (mod.isPrefix === false && mod.tier !== null) {
    return `S${mod.tier}`;
  }
  if (mod.kind === 'implicit') {
    return 'IMP';
  }
  if (mod.kind === 'rune') {
    return 'RUNE';
  }
  if (mod.kind === 'desecrated') {
    return 'DES';
  }
  if (mod.isPrefix === true) {
    return 'P?';
  }
  if (mod.isPrefix === false) {
    return 'S?';
  }
  return 'MOD';
}

function buildFallbackFilters(item: ParsedItem): PriceFilterSelection[] {
  return item.mods
    .filter((m) => m.kind === 'explicit' || m.kind === 'implicit' || m.kind === 'desecrated')
    .map((m) => ({
      statId: null,
      label: m.normalizedTemplate || m.rawText,
      enabled: false,
      min: m.values[0] !== undefined ? Math.max(1, Math.floor(m.values[0] * 0.85)) : null,
      max: null,
      kind: m.kind === 'implicit' ? 'implicit' : 'explicit',
    }));
}

export function PriceCheckPopup() {
  const item = useOverlayStore((s) => s.lastParsedItem);
  const settings = useOverlayStore((s) => s.settings);
  const league = settings?.league ?? 'Standard';

  const [instantResult, setInstantResult] = useState<PriceCheckResult | null>(null);
  const [filters, setFilters] = useState<PriceFilterSelection[]>([]);
  const [showJson, setShowJson] = useState(false);

  const isInstantCandidate =
    item !== null && (item.rarity === 'currency' || item.rarity === 'unique');

  useEffect(() => {
    setInstantResult(null);
    setFilters([]);

    if (!item) {
      return;
    }

    let cancelled = false;

    if (isInstantCandidate) {
      void lookupInstantPrice(league, item)
        .then((res) => {
          if (!cancelled) {
            setInstantResult(res);
          }
        })
        .catch(() => {
          // Graceful fallback to item inspector.
        });
    } else if (isTauriRuntime()) {
      void buildPriceFilters(item)
        .then((list) => {
          if (!cancelled) {
            setFilters(list.length > 0 ? list : buildFallbackFilters(item));
          }
        })
        .catch(() => {
          if (!cancelled) {
            setFilters(buildFallbackFilters(item));
          }
        });
    } else {
      setFilters(buildFallbackFilters(item));
    }

    return () => {
      cancelled = true;
    };
  }, [isInstantCandidate, item, league]);

  if (!item) {
    return (
      <section
        className="poe-panel poe-panel-elevated pointer-events-auto w-full max-w-sm p-4 text-xs"
        data-testid="demo-preview-price-check"
        data-hit-rect="price-check-popup"
      >
        <header className="mb-3 flex items-center justify-between border-b border-[var(--poe-border)] pb-2">
          <div className="flex items-center gap-2">
            <Tag className="h-3.5 w-3.5 text-[var(--poe-accent)]" />
            <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
              Dyad Crossbow
            </h2>
          </div>
          <span className="rounded border border-[var(--poe-border)] px-1.5 py-0.5 text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
            Preview
          </span>
        </header>
        <div className="poe-tabular mb-3 flex items-baseline justify-between">
          <div>
            <p className="text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
              Median Price
            </p>
            <p className="text-xl font-semibold text-[var(--poe-accent-bright)]">45.0 Ex</p>
          </div>
          <div className="text-right">
            <p className="text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
              Range (p25–p75)
            </p>
            <p className="text-sm text-[var(--poe-text)]">35.0–60.0 Ex</p>
          </div>
        </div>
        <ul className="space-y-1 border-t border-[var(--poe-border)] pt-2 text-[var(--poe-text-muted)]">
          <li className="flex justify-between">
            <span>+118% increased Physical Damage</span>
            <span className="poe-tabular text-[var(--poe-accent)]">P2</span>
          </li>
          <li className="flex justify-between">
            <span>+19% increased Attack Speed</span>
            <span className="poe-tabular text-[var(--poe-accent)]">S2</span>
          </li>
        </ul>
        <p className="mt-3 text-[10px] text-[var(--poe-text-muted)]">
          Press Esc to return focus to PoE 2.
        </p>
      </section>
    );
  }

  const title = item.name ? `${item.name} — ${item.baseType}` : item.baseType;

  return (
    <section
      className="poe-panel poe-panel-elevated pointer-events-auto max-h-[82vh] w-full max-w-md overflow-y-auto p-4 text-xs"
      data-testid="demo-preview-price-check"
      data-hit-rect="price-check-popup"
    >
      <header className="mb-3 flex items-start justify-between gap-2 border-b border-[var(--poe-border)] pb-2">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <Tag className="h-3.5 w-3.5 shrink-0 text-[var(--poe-accent)]" />
            <h2 className="poe-heading truncate text-sm font-semibold text-[var(--poe-accent-bright)]">
              {title}
            </h2>
          </div>
          <p className="mt-0.5 text-[10px] text-[var(--poe-text-muted)]">
            {item.itemClass} • {item.rarity}
            {item.itemLevel !== null ? ` • iLvl ${item.itemLevel}` : ''}
            {item.quality !== null ? ` • Q+${item.quality}%` : ''}
            {item.sockets > 0 ? ` • ${item.sockets}S` : ''}
          </p>
        </div>
        {item.corrupted ? (
          <span
            className="shrink-0 rounded border px-1.5 py-0.5 text-[10px] uppercase tracking-wider"
            style={{
              borderColor: 'color-mix(in srgb, var(--poe-bad) 50%, transparent)',
              color: 'var(--poe-bad)',
            }}
          >
            Corrupted
          </span>
        ) : null}
      </header>

      {isInstantCandidate && instantResult ? (
        <div className="mb-3">
          <InstantPriceCard result={instantResult} />
        </div>
      ) : null}

      {item.weaponStats ? (
        <div className="poe-tabular mb-3 grid grid-cols-3 gap-2 rounded bg-[var(--poe-surface-subtle)] px-2.5 py-2 text-[11px]">
          <div>
            <p className="text-[10px] uppercase text-[var(--poe-text-muted)]">Total DPS</p>
            <p className="font-semibold text-[var(--poe-accent-bright)]">
              {item.weaponStats.totalDps.toFixed(1)}
            </p>
          </div>
          <div>
            <p className="text-[10px] uppercase text-[var(--poe-text-muted)]">Phys / Ele</p>
            <p className="text-[var(--poe-text)]">
              {item.weaponStats.physicalDps.toFixed(0)} / {item.weaponStats.elementalDps.toFixed(0)}
            </p>
          </div>
          <div>
            <p className="text-[10px] uppercase text-[var(--poe-text-muted)]">Crit / APS</p>
            <p className="text-[var(--poe-text)]">
              {item.weaponStats.critChance.toFixed(1)}% / {item.weaponStats.attacksPerSecond.toFixed(2)}
            </p>
          </div>
        </div>
      ) : null}

      {!isInstantCandidate ? (
        <div className="mb-3">
          <RareFilterPanel item={item} league={league} initialFilters={filters} />
        </div>
      ) : null}

      {item.mods.length > 0 ? (
        <ul className="space-y-1 border-t border-[var(--poe-border)] pt-2">
          {item.mods.map((mod, idx) => (
            <li
              key={`${mod.rawText}-${idx}`}
              className="flex items-start justify-between gap-2 text-[11px] text-[var(--poe-text)]"
            >
              <span className="min-w-0 break-words">{mod.normalizedTemplate || mod.rawText}</span>
              <span className="poe-tabular shrink-0 rounded border border-[var(--poe-border)] px-1 py-0.5 text-[10px] text-[var(--poe-accent)]">
                {formatModBadge(mod)}
              </span>
            </li>
          ))}
        </ul>
      ) : null}

      {item.affixSummary ? (
        <p className="poe-tabular mt-3 border-t border-[var(--poe-border)] pt-2 text-[11px] text-[var(--poe-text-muted)]">
          {item.affixSummary.prefixesUsed}/{item.affixSummary.prefixesMax} Prefixes •{' '}
          {item.affixSummary.suffixesUsed}/{item.affixSummary.suffixesMax} Suffixes
          {item.affixSummary.isEstimated ? ' (estimated)' : ' (advanced)'}
        </p>
      ) : null}

      <div className="mt-3 flex items-center justify-between border-t border-[var(--poe-border)] pt-2">
        <button
          type="button"
          onClick={() => setShowJson((prev) => !prev)}
          className="rounded border border-[var(--poe-border)] px-2 py-0.5 text-[10px] text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]"
        >
          {showJson ? 'Hide Parsed JSON' : 'Show Parsed JSON'}
        </button>
        <span className="text-[10px] text-[var(--poe-text-muted)]">
          Press Esc to return focus to PoE 2.
        </span>
      </div>

      {showJson ? (
        <pre
          data-testid="parsed-item-json"
          className="mt-2 max-h-48 overflow-auto rounded bg-black/40 p-2 text-[10px] text-[var(--poe-text-muted)]"
        >
          {JSON.stringify(item, null, 2)}
        </pre>
      ) : null}
    </section>
  );
}
