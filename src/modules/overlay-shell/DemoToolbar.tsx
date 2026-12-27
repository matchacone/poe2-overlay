import { useState, type PointerEvent as ReactPointerEvent } from 'react';
import { GripVertical, Settings, X } from 'lucide-react';
import { injectDemoFixture, setDemoMode as setDemoModeIpc, updateSettings } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import { BUILTIN_THEMES } from '@/modules/overlay-shell/themes';
import type { DemoBackdropMode, HotkeyAction, OverlayPreviewState } from '@/types/contracts';

const THEME_LABELS: Record<string, string> = {
  'poe2-native-dark': 'PoE 2 Dark',
  'clean-minimal-dark': 'Minimal Dark',
};

const BACKDROP_OPTIONS: ReadonlyArray<{ id: DemoBackdropMode; label: string }> = [
  { id: 'transparent', label: 'Transparent' },
  { id: 'dark-scene', label: 'Dark' },
  { id: 'bright-scene', label: 'Bright' },
];

const PREVIEW_STATES: ReadonlyArray<{ id: OverlayPreviewState; label: string }> = [
  { id: 'idle', label: 'Idle' },
  { id: 'price-check', label: 'Price Check' },
  { id: 'currency-exchange', label: 'Currency' },
  { id: 'gear-compare', label: 'Gear Compare' },
  { id: 'edit-layout', label: 'Edit Layout' },
];

interface DemoToolbarProps {
  inTauri: boolean;
  onClose: () => void;
  onDragStart?: (event: ReactPointerEvent<HTMLElement>) => void;
}

function toggleClass(active: boolean): string {
  return active
    ? 'border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 text-[var(--poe-accent-bright)]'
    : 'border-transparent bg-transparent text-[var(--poe-text-muted)] hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]';
}

export function DemoToolbar({ inTauri, onClose, onDragStart }: DemoToolbarProps) {
  const health = useOverlayStore((s) => s.health);
  const windowState = useOverlayStore((s) => s.windowState);
  const settings = useOverlayStore((s) => s.settings);
  const demoMode = useOverlayStore((s) => s.demoMode);
  const activeThemeId = useOverlayStore((s) => s.activeThemeId);
  const demoBackdrop = useOverlayStore((s) => s.demoBackdrop);
  const simulatedState = useOverlayStore((s) => s.simulatedState);
  const demoFixtures = useOverlayStore((s) => s.demoFixtures);
  const setDemoMode = useOverlayStore((s) => s.setDemoMode);
  const setWindowState = useOverlayStore((s) => s.setWindowState);
  const setSettings = useOverlayStore((s) => s.setSettings);
  const setActiveThemeId = useOverlayStore((s) => s.setActiveThemeId);
  const setDemoBackdrop = useOverlayStore((s) => s.setDemoBackdrop);
  const setSimulatedState = useOverlayStore((s) => s.setSimulatedState);
  const setLastParsedItem = useOverlayStore((s) => s.setLastParsedItem);
  const setSettingsOpen = useOverlayStore((s) => s.setSettingsOpen);
  const setToast = useOverlayStore((s) => s.setToast);
  const [selectedFixtureId, setSelectedFixtureId] = useState<string>('');

  const effectiveFixtureId =
    selectedFixtureId && demoFixtures.some((f) => f.id === selectedFixtureId)
      ? selectedFixtureId
      : (demoFixtures[0]?.id ?? '');

  const handleInjectFixture = () => {
    if (!effectiveFixtureId) {
      return;
    }
    const targetAction: HotkeyAction =
      simulatedState === 'gear-compare' ? 'gearCompare' : 'priceCheck';

    if (!inTauri) {
      setToast({
        level: 'info',
        message: 'Fixture injection runs through the Tauri item parser backend.',
      });
      return;
    }

    void injectDemoFixture(effectiveFixtureId, targetAction)
      .then((parsed) => {
        if (parsed) {
          setLastParsedItem(parsed);
          setSimulatedState(targetAction === 'gearCompare' ? 'gear-compare' : 'price-check');
        }
      })
      .catch((err: unknown) => {
        setToast({
          level: 'warn',
          message: err instanceof Error ? err.message : 'Failed to inject demo fixture.',
        });
      });
  };

  const handleToggleMode = () => {
    const next = !demoMode;
    setDemoMode(next);
    if (!next) {
      setDemoBackdrop('transparent');
      setSimulatedState('idle');
    }
    if (settings) {
      setSettings({ ...settings, demoMode: next });
    }
    void setDemoModeIpc(next).then((updated) => {
      if (updated) {
        setWindowState(updated);
      }
    });
  };

  const handleThemeChange = (themeId: string) => {
    setActiveThemeId(themeId);
    if (settings) {
      const updated = { ...settings, activeThemeId: themeId };
      setSettings(updated);
      void updateSettings(updated);
    }
  };

  const gameLabel =
    windowState?.gameFound && windowState.bounds
      ? `PoE 2 ${windowState.bounds.width}×${windowState.bounds.height}`
      : 'No game';

  return (
    <div
      className="poe-panel pointer-events-auto flex flex-nowrap items-center gap-2 whitespace-nowrap px-2.5 py-2 text-xs"
      data-testid="overlay-status-pill"
    >
      <button
        type="button"
        onPointerDown={onDragStart}
        aria-label="Drag toolbar"
        title="Drag to move toolbar"
        className="flex cursor-grab items-center rounded p-0.5 text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-accent-bright)] active:cursor-grabbing"
        style={{ touchAction: 'none' }}
      >
        <GripVertical className="h-3.5 w-3.5" />
      </button>

      <div className="flex items-center gap-2 pr-1">
        <span
          className="inline-block h-2 w-2 rounded-full"
          style={{
            backgroundColor: windowState?.gameFound ? 'var(--poe-good)' : 'var(--poe-warn)',
          }}
          aria-hidden="true"
        />
        <span className="poe-heading font-semibold tracking-wide text-[var(--poe-accent-bright)]">
          {health ? `${health.appName} v${health.version}` : 'poe2-overlay v0.1.0'}
        </span>
        <span className="poe-tabular text-[var(--poe-text-muted)]">
          {gameLabel}
          {health ? ` • ${health.modules.length} mod` : ''}
        </span>
      </div>

      <span className="h-4 w-px bg-[var(--poe-border)]" aria-hidden="true" />

      <button
        type="button"
        aria-pressed={demoMode}
        onClick={handleToggleMode}
        className={`rounded border px-2 py-0.5 transition-colors ${toggleClass(demoMode)}`}
      >
        {demoMode ? 'Demo' : 'Live'}
      </button>

      {demoMode ? (
        <>
          <span className="h-4 w-px bg-[var(--poe-border)]" aria-hidden="true" />

          <div className="flex items-center gap-1" role="group" aria-label="Theme preset">
            {BUILTIN_THEMES.map((theme) => {
              const active = activeThemeId === theme.id;
              return (
                <button
                  key={theme.id}
                  type="button"
                  aria-pressed={active}
                  onClick={() => handleThemeChange(theme.id)}
                  className={`rounded border px-2 py-0.5 transition-colors ${toggleClass(active)}`}
                >
                  {THEME_LABELS[theme.id] ?? theme.name}
                </button>
              );
            })}
          </div>

          <span className="h-4 w-px bg-[var(--poe-border)]" aria-hidden="true" />

          <div className="flex items-center gap-1" role="group" aria-label="Demo backdrop">
            {BACKDROP_OPTIONS.map((option) => {
              const active = demoBackdrop === option.id;
              return (
                <button
                  key={option.id}
                  type="button"
                  aria-pressed={active}
                  onClick={() => setDemoBackdrop(option.id)}
                  className={`rounded border px-2 py-0.5 transition-colors ${toggleClass(active)}`}
                >
                  {option.label}
                </button>
              );
            })}
          </div>

          <span className="h-4 w-px bg-[var(--poe-border)]" aria-hidden="true" />

          <div className="flex items-center gap-1" role="group" aria-label="Simulated overlay state">
            {PREVIEW_STATES.map((item) => {
              const active = simulatedState === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  aria-pressed={active}
                  onClick={() => setSimulatedState(item.id)}
                  className={`rounded border px-2 py-0.5 transition-colors ${toggleClass(active)}`}
                >
                  {item.label}
                </button>
              );
            })}
          </div>

          {demoFixtures.length > 0 ? (
            <>
              <span className="h-4 w-px bg-[var(--poe-border)]" aria-hidden="true" />
              <div className="flex items-center gap-1" role="group" aria-label="Demo fixture injector">
                <select
                  aria-label="Demo item fixture"
                  value={effectiveFixtureId}
                  onChange={(e) => setSelectedFixtureId(e.target.value)}
                  className="max-w-[160px] rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] px-1.5 py-0.5 text-[11px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
                >
                  {demoFixtures.map((fixture) => (
                    <option key={fixture.id} value={fixture.id}>
                      {fixture.category}: {fixture.label}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  onClick={handleInjectFixture}
                  className="rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 px-2 py-0.5 text-[var(--poe-accent-bright)] transition-colors hover:bg-[var(--poe-accent)]/30"
                >
                  Inject
                </button>
              </div>
            </>
          ) : null}
        </>
      ) : null}

      <button
        type="button"
        onClick={() => setSettingsOpen(true)}
        aria-label="Open settings"
        title="Settings"
        className="rounded p-1 text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-accent-bright)]"
      >
        <Settings className="h-3.5 w-3.5" />
      </button>

      {inTauri ? (
        <button
          type="button"
          onClick={onClose}
          aria-label="Close overlay"
          className="ml-1 rounded p-0.5 text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      ) : null}
    </div>
  );
}
