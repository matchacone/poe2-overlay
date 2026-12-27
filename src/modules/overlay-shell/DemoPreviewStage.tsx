import { useEffect, useState } from 'react';
import { ArrowRightLeft, Scale, Tag } from 'lucide-react';
import { setOverlayInteractive } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import type { ItemMod, ParsedItem } from '@/types/contracts';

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
  if (mod.kind === 'enchant') {
    return 'ENCH';
  }
  if (mod.kind === 'corrupted') {
    return 'CORR';
  }
  if (mod.kind === 'grantedSkill') {
    return 'SKILL';
  }
  if (mod.isPrefix === true) {
    return 'P?';
  }
  if (mod.isPrefix === false) {
    return 'S?';
  }
  return 'MOD';
}

function ParsedItemInspector({
  item,
  mode,
}: {
  item: ParsedItem;
  mode: 'price-check' | 'gear-compare';
}) {
  const [showJson, setShowJson] = useState(false);
  const title = item.name ? `${item.name} — ${item.baseType}` : item.baseType;
  const Icon = mode === 'gear-compare' ? Scale : Tag;

  return (
    <section
      className="poe-panel poe-panel-elevated pointer-events-auto max-h-[80vh] w-full max-w-md overflow-y-auto p-4 text-xs"
      data-testid={mode === 'gear-compare' ? 'demo-preview-gear-compare' : 'demo-preview-price-check'}
      data-hit-rect={`preview-${mode}`}
    >
      <header className="mb-3 flex items-start justify-between gap-2 border-b border-[var(--poe-border)] pb-2">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <Icon className="h-3.5 w-3.5 shrink-0 text-[var(--poe-accent)]" />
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
        <div className="flex shrink-0 items-center gap-1">
          {item.corrupted ? (
            <span
              className="rounded border px-1.5 py-0.5 text-[10px] uppercase tracking-wider"
              style={{
                borderColor: 'color-mix(in srgb, var(--poe-bad) 50%, transparent)',
                color: 'var(--poe-bad)',
              }}
            >
              Corrupted
            </span>
          ) : null}
          {item.unidentified ? (
            <span className="rounded border border-[var(--poe-border)] px-1.5 py-0.5 text-[10px] uppercase tracking-wider text-[var(--poe-warn)]">
              Unid
            </span>
          ) : null}
        </div>
      </header>

      {item.stackSize ? (
        <div className="poe-tabular mb-3 flex items-center justify-between rounded bg-[var(--poe-surface-subtle)] px-2.5 py-1.5">
          <span className="text-[var(--poe-text-muted)]">Stack Size</span>
          <span className="font-semibold text-[var(--poe-accent-bright)]">
            {item.stackSize[0]} / {item.stackSize[1]}
          </span>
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

      {item.defenseStats ? (
        <div className="poe-tabular mb-3 flex flex-wrap gap-3 rounded bg-[var(--poe-surface-subtle)] px-2.5 py-2 text-[11px]">
          {item.defenseStats.armour !== null ? (
            <span>Armour: <strong className="text-[var(--poe-text)]">{item.defenseStats.armour}</strong></span>
          ) : null}
          {item.defenseStats.evasion !== null ? (
            <span>Evasion: <strong className="text-[var(--poe-text)]">{item.defenseStats.evasion}</strong></span>
          ) : null}
          {item.defenseStats.energyShield !== null ? (
            <span>ES: <strong className="text-[var(--poe-text)]">{item.defenseStats.energyShield}</strong></span>
          ) : null}
          {item.defenseStats.blockChance !== null ? (
            <span>Block: <strong className="text-[var(--poe-text)]">{item.defenseStats.blockChance}%</strong></span>
          ) : null}
          {item.defenseStats.spirit !== null ? (
            <span>Spirit: <strong className="text-[var(--poe-text)]">{item.defenseStats.spirit}</strong></span>
          ) : null}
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
      ) : (
        <p className="border-t border-[var(--poe-border)] pt-2 text-[11px] text-[var(--poe-text-muted)]">
          No modifiers parsed.
        </p>
      )}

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

export function DemoPreviewStage() {
  const simulatedState = useOverlayStore((s) => s.simulatedState);
  const lastParsedItem = useOverlayStore((s) => s.lastParsedItem);
  const setSimulatedState = useOverlayStore((s) => s.setSimulatedState);

  useEffect(() => {
    if (simulatedState === 'edit-layout') {
      void setOverlayInteractive(true, false);
    } else if (simulatedState === 'idle') {
      void setOverlayInteractive(false, false);
    }
  }, [simulatedState]);

  useEffect(() => {
    if (simulatedState === 'idle') {
      return;
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setSimulatedState('idle');
        void setOverlayInteractive(false, true);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [simulatedState, setSimulatedState]);

  if (simulatedState === 'idle' || simulatedState === 'edit-layout') {
    return null;
  }

  return (
    <div
      className="pointer-events-none flex flex-1 items-center justify-center p-6"
      data-testid="demo-preview-stage"
    >
      {simulatedState === 'price-check' ? (
        lastParsedItem ? (
          <ParsedItemInspector item={lastParsedItem} mode="price-check" />
        ) : (
          <section
            className="poe-panel poe-panel-elevated pointer-events-auto w-full max-w-sm p-4 text-xs"
            data-testid="demo-preview-price-check"
            data-hit-rect="preview-price-check"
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
        )
      ) : null}

      {simulatedState === 'currency-exchange' ? (
        <section
          className="poe-panel poe-panel-elevated pointer-events-auto w-full max-w-sm p-4 text-xs"
          data-testid="demo-preview-currency-exchange"
          data-hit-rect="preview-currency-exchange"
        >
          <header className="mb-3 flex items-center justify-between border-b border-[var(--poe-border)] pb-2">
            <div className="flex items-center gap-2">
              <ArrowRightLeft className="h-3.5 w-3.5 text-[var(--poe-accent)]" />
              <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
                Currency Exchange
              </h2>
            </div>
            <span className="rounded border border-[var(--poe-border)] px-1.5 py-0.5 text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
              Preview
            </span>
          </header>
          <div className="poe-tabular flex items-center justify-between rounded bg-[var(--poe-surface-subtle)] px-3 py-2.5">
            <span className="text-sm font-medium text-[var(--poe-text)]">1 Divine Orb</span>
            <span className="text-[var(--poe-text-muted)]">=</span>
            <span className="text-sm font-semibold text-[var(--poe-accent-bright)]">
              142.5 Exalted
            </span>
          </div>
          <div className="poe-tabular mt-3 flex items-center justify-between text-[var(--poe-text-muted)]">
            <span>7d Trend</span>
            <span style={{ color: 'var(--poe-good)' }}>+3.2%</span>
          </div>
          <p className="mt-3 text-[10px] text-[var(--poe-text-muted)]">
            Press Esc to return focus to PoE 2.
          </p>
        </section>
      ) : null}

      {simulatedState === 'gear-compare' ? (
        lastParsedItem ? (
          <ParsedItemInspector item={lastParsedItem} mode="gear-compare" />
        ) : (
          <section
            className="poe-panel poe-panel-elevated pointer-events-auto w-full max-w-sm p-4 text-xs"
            data-testid="demo-preview-gear-compare"
            data-hit-rect="preview-gear-compare"
          >
            <header className="mb-3 flex items-center justify-between border-b border-[var(--poe-border)] pb-2">
              <div className="flex items-center gap-2">
                <Scale className="h-3.5 w-3.5 text-[var(--poe-accent)]" />
                <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
                  Ring Slot Compare
                </h2>
              </div>
              <span
                className="poe-tabular rounded border px-2 py-0.5 text-[10px] font-medium"
                style={{
                  borderColor: 'color-mix(in srgb, var(--poe-good) 45%, transparent)',
                  backgroundColor: 'color-mix(in srgb, var(--poe-good) 15%, transparent)',
                  color: 'var(--poe-good)',
                }}
              >
                Upgrade +14.5
              </span>
            </header>
            <ul className="poe-tabular space-y-1.5">
              <li className="flex justify-between">
                <span className="text-[var(--poe-text-muted)]">Maximum Life</span>
                <span style={{ color: 'var(--poe-good)' }}>+42</span>
              </li>
              <li className="flex justify-between">
                <span className="text-[var(--poe-text-muted)]">Fire Resistance</span>
                <span style={{ color: 'var(--poe-good)' }}>+18%</span>
              </li>
              <li className="flex justify-between">
                <span className="text-[var(--poe-text-muted)]">Cold Resistance</span>
                <span style={{ color: 'var(--poe-bad)' }}>-6%</span>
              </li>
            </ul>
            <p className="mt-3 border-t border-[var(--poe-border)] pt-2 text-[var(--poe-text-muted)]">
              2/3 Prefixes • 2/3 Suffixes (1 open each)
            </p>
            <p className="mt-2 text-[10px] text-[var(--poe-text-muted)]">
              Press Esc to return focus to PoE 2.
            </p>
          </section>
        )
      ) : null}
    </div>
  );
}
