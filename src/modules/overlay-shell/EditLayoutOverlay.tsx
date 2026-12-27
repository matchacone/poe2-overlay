import { Layers, RotateCcw, Settings } from 'lucide-react';
import { saveLayouts, setOverlayInteractive } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';

export function EditLayoutOverlay() {
  const simulatedState = useOverlayStore((s) => s.simulatedState);
  const resetLayouts = useOverlayStore((s) => s.resetLayouts);
  const setSimulatedState = useOverlayStore((s) => s.setSimulatedState);
  const setSettingsOpen = useOverlayStore((s) => s.setSettingsOpen);

  if (simulatedState !== 'edit-layout') {
    return null;
  }

  const handleReset = () => {
    const defaults = resetLayouts();
    void saveLayouts(defaults);
  };

  const handleDone = () => {
    setSimulatedState('idle');
    void setOverlayInteractive(false, true);
  };

  return (
    <>
      <div
        aria-hidden="true"
        className="pointer-events-none fixed inset-0 -z-10"
        style={{
          backgroundImage:
            'linear-gradient(to right, rgba(201, 162, 94, 0.08) 1px, transparent 1px), linear-gradient(to bottom, rgba(201, 162, 94, 0.08) 1px, transparent 1px)',
          backgroundSize: '32px 32px',
          backgroundColor: 'rgba(0, 0, 0, 0.18)',
        }}
      />

      <div className="pointer-events-none fixed inset-x-0 bottom-6 flex justify-center px-4">
        <div
          className="poe-panel poe-panel-elevated pointer-events-auto flex items-center gap-3 px-4 py-2.5 text-xs"
          data-testid="edit-layout-bar"
          data-hit-rect="edit-layout-bar"
        >
          <Layers className="h-4 w-4 text-[var(--poe-accent)]" />
          <div>
            <p className="poe-heading font-semibold text-[var(--poe-accent-bright)]">
              Edit Layout Mode
            </p>
            <p className="text-[11px] text-[var(--poe-text-muted)]">
              Drag widgets by their grip handle to reposition. Settings auto-save.
            </p>
          </div>

          <button
            type="button"
            onClick={() => setSettingsOpen(true)}
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2.5 py-1 text-[var(--poe-text)] transition-colors hover:bg-[var(--poe-surface-subtle)]"
          >
            <Settings className="h-3.5 w-3.5" />
            <span>Settings</span>
          </button>

          <button
            type="button"
            onClick={handleReset}
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2.5 py-1 text-[var(--poe-text)] transition-colors hover:bg-[var(--poe-surface-subtle)]"
          >
            <RotateCcw className="h-3.5 w-3.5" />
            <span>Reset Positions</span>
          </button>

          <button
            type="button"
            onClick={handleDone}
            className="rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 px-3 py-1 font-medium text-[var(--poe-accent-bright)] transition-colors hover:bg-[var(--poe-accent)]/30"
          >
            Done (Esc)
          </button>
        </div>
      </div>
    </>
  );
}
