import { useEffect } from 'react';
import { ArrowRightLeft, Layers, Scale, Tag } from 'lucide-react';
import { setOverlayInteractive } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';

export function DemoPreviewStage() {
  const simulatedState = useOverlayStore((s) => s.simulatedState);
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

  if (simulatedState === 'idle') {
    return null;
  }

  return (
    <div
      className="pointer-events-none flex flex-1 items-center justify-center p-6"
      data-testid="demo-preview-stage"
    >
      {simulatedState === 'price-check' ? (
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
      ) : null}

      {simulatedState === 'edit-layout' ? (
        <section
          className="pointer-events-auto flex w-full max-w-2xl flex-col items-center justify-center rounded border border-dashed border-[var(--poe-border-strong)] bg-[var(--poe-surface)]/75 p-8 text-center text-xs backdrop-blur-sm"
          data-testid="demo-preview-edit-layout"
          data-hit-rect="preview-edit-layout"
        >
          <Layers className="mb-2 h-5 w-5 text-[var(--poe-accent)]" />
          <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
            Edit Layout Mode Preview
          </h2>
          <p className="mt-1 max-w-md text-[var(--poe-text-muted)]">
            Draggable HUD widgets, pinning, opacity, and scale controls attach here in Phase 1
            (Task 5). Press Esc to return focus to PoE 2.
          </p>
        </section>
      ) : null}
    </div>
  );
}
