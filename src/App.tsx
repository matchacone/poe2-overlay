import { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  getCurrencyRates,
  getCurrencyTooltips,
  getLayouts,
  getSettings,
  getSlotSnapshots,
  getWindowState,
  healthCheck,
  isTauriRuntime,
  listDemoFixtures,
  listStatProfiles,
  listThemes,
  onHotkeyTriggered,
  onOpenSettings,
  onRateLimit,
  onToast,
  onWindowState,
} from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import { CurrencyTickerWidget } from '@/modules/currency-exchange';
import {
  BUILTIN_THEMES,
  DemoPreviewStage,
  DemoToolbar,
  EditLayoutOverlay,
  LeaguePromptModal,
  SettingsDrawer,
  WidgetFrame,
  applyThemePack,
  mergeWithDefaultLayouts,
  useHitRects,
} from '@/modules/overlay-shell';
import type { DemoBackdropMode, HotkeyAction, OverlayPreviewState } from '@/types/contracts';

const BACKDROP_STYLES: Record<Exclude<DemoBackdropMode, 'transparent'>, string> = {
  'dark-scene':
    'radial-gradient(circle at 25% 20%, #2c2620 0%, #171513 48%, #0a0909 100%)',
  'bright-scene':
    'linear-gradient(135deg, #d7cbb8 0%, #ece4d5 48%, #c7b8a0 100%)',
};

const HOTKEY_TO_STATE: Record<HotkeyAction, OverlayPreviewState> = {
  priceCheck: 'price-check',
  currencyExchange: 'currency-exchange',
  gearCompare: 'gear-compare',
  editLayout: 'edit-layout',
};

export function App() {
  const demoMode = useOverlayStore((s) => s.demoMode);
  const activeThemeId = useOverlayStore((s) => s.activeThemeId);
  const demoBackdrop = useOverlayStore((s) => s.demoBackdrop);
  const simulatedState = useOverlayStore((s) => s.simulatedState);
  const setHealth = useOverlayStore((s) => s.setHealth);
  const setWindowState = useOverlayStore((s) => s.setWindowState);
  const setSettings = useOverlayStore((s) => s.setSettings);
  const setLayouts = useOverlayStore((s) => s.setLayouts);
  const setDemoMode = useOverlayStore((s) => s.setDemoMode);
  const setActiveThemeId = useOverlayStore((s) => s.setActiveThemeId);
  const setSimulatedState = useOverlayStore((s) => s.setSimulatedState);
  const setDemoFixtures = useOverlayStore((s) => s.setDemoFixtures);
  const setLastParsedItem = useOverlayStore((s) => s.setLastParsedItem);
  const setCurrencyRates = useOverlayStore((s) => s.setCurrencyRates);
  const setCurrencyTooltips = useOverlayStore((s) => s.setCurrencyTooltips);
  const setRateLimit = useOverlayStore((s) => s.setRateLimit);
  const setSlotSnapshots = useOverlayStore((s) => s.setSlotSnapshots);
  const setStatProfiles = useOverlayStore((s) => s.setStatProfiles);
  const setActiveProfileId = useOverlayStore((s) => s.setActiveProfileId);
  const customThemes = useOverlayStore((s) => s.customThemes);
  const customCss = useOverlayStore((s) => s.customCss);
  const setCustomThemes = useOverlayStore((s) => s.setCustomThemes);
  const setCustomCss = useOverlayStore((s) => s.setCustomCss);
  const setSettingsOpen = useOverlayStore((s) => s.setSettingsOpen);
  const toast = useOverlayStore((s) => s.toast);
  const setToast = useOverlayStore((s) => s.setToast);
  const inTauri = isTauriRuntime();

  useHitRects();

  useEffect(() => {
    const allThemes = [...BUILTIN_THEMES, ...customThemes];
    const resolved = allThemes.find((t) => t.id === activeThemeId) ?? BUILTIN_THEMES[0];
    applyThemePack(resolved);
  }, [activeThemeId, customThemes]);

  useEffect(() => {
    const styleId = 'poe2-custom-css';
    let styleEl = document.getElementById(styleId) as HTMLStyleElement | null;
    if (!customCss.trim()) {
      styleEl?.remove();
      return;
    }
    if (!styleEl) {
      styleEl = document.createElement('style');
      styleEl.id = styleId;
      document.head.appendChild(styleEl);
    }
    styleEl.textContent = customCss;
  }, [customCss]);

  useEffect(() => {
    if (!toast) {
      return;
    }
    const timer = window.setTimeout(() => {
      setToast(null);
    }, 3000);
    return () => window.clearTimeout(timer);
  }, [setToast, toast]);

  useEffect(() => {
    if (!inTauri) {
      return;
    }

    let cancelled = false;
    void healthCheck()
      .then((status) => {
        if (!cancelled) {
          setHealth(status);
        }
      })
      .catch((err: unknown) => {
        console.error('health_check failed:', err);
      });

    void getWindowState()
      .then((ws) => {
        if (!cancelled) {
          setWindowState(ws);
        }
      })
      .catch((err: unknown) => {
        console.error('get_window_state failed:', err);
      });

    void getSettings()
      .then((loaded) => {
        if (!cancelled && loaded) {
          setSettings(loaded);
          setDemoMode(loaded.demoMode);
          setActiveThemeId(loaded.activeThemeId);
          setActiveProfileId(loaded.activeProfileId);
          setCustomCss(loaded.customCss ?? '');
          const initialLeague = loaded.league ?? 'Standard';
          void getCurrencyRates(initialLeague, false)
            .then((rates) => {
              if (!cancelled && rates.length > 0) {
                setCurrencyRates(rates);
              }
            })
            .catch(() => {
              // Non-blocking preload; converter retries on demand.
            });
        }
      })
      .catch((err: unknown) => {
        console.error('get_settings failed:', err);
      });

    void getCurrencyTooltips()
      .then((tooltips) => {
        if (!cancelled && Object.keys(tooltips).length > 0) {
          setCurrencyTooltips(tooltips);
        }
      })
      .catch((err: unknown) => {
        console.error('get_currency_tooltips failed:', err);
      });

    void getSlotSnapshots()
      .then((snapshots) => {
        if (!cancelled && snapshots.length > 0) {
          setSlotSnapshots(snapshots);
        }
      })
      .catch((err: unknown) => {
        console.error('get_slot_snapshots failed:', err);
      });

    void listStatProfiles()
      .then((profiles) => {
        if (!cancelled && profiles.length > 0) {
          setStatProfiles(profiles);
        }
      })
      .catch((err: unknown) => {
        console.error('list_stat_profiles failed:', err);
      });

    void listThemes()
      .then((themes) => {
        if (!cancelled && themes.length > 0) {
          const builtinIds = new Set(BUILTIN_THEMES.map((t) => t.id));
          setCustomThemes(themes.filter((t) => !builtinIds.has(t.id)));
        }
      })
      .catch((err: unknown) => {
        console.error('list_themes failed:', err);
      });

    void getLayouts()
      .then((loaded) => {
        if (!cancelled && loaded) {
          setLayouts(mergeWithDefaultLayouts(loaded));
        }
      })
      .catch((err: unknown) => {
        console.error('get_layouts failed:', err);
      });

    void listDemoFixtures()
      .then((fixtures) => {
        if (!cancelled && fixtures.length > 0) {
          setDemoFixtures(fixtures);
        }
      })
      .catch((err: unknown) => {
        console.error('list_demo_fixtures failed:', err);
      });

    let unlistenWindow: (() => void) | undefined;
    let unlistenHotkey: (() => void) | undefined;
    let unlistenToast: (() => void) | undefined;
    let unlistenRateLimit: (() => void) | undefined;
    let unlistenOpenSettings: (() => void) | undefined;

    void onWindowState((ws) => {
      if (!cancelled) {
        setWindowState(ws);
      }
    }).then((fn) => {
      unlistenWindow = fn;
    });

    void onHotkeyTriggered(({ action, item }) => {
      if (cancelled) {
        return;
      }
      const targetState = HOTKEY_TO_STATE[action];
      if (item) {
        setLastParsedItem(item);
        setSimulatedState(targetState);
        return;
      }
      const current = useOverlayStore.getState().simulatedState;
      setSimulatedState(current === targetState ? 'idle' : targetState);
    }).then((fn) => {
      unlistenHotkey = fn;
    });

    void onToast((payload) => {
      if (!cancelled) {
        setToast(payload);
      }
    }).then((fn) => {
      unlistenToast = fn;
    });

    void onRateLimit((payload) => {
      if (!cancelled) {
        setRateLimit(payload);
      }
    }).then((fn) => {
      unlistenRateLimit = fn;
    });

    void onOpenSettings(() => {
      if (!cancelled) {
        setSettingsOpen(true);
      }
    }).then((fn) => {
      unlistenOpenSettings = fn;
    });

    return () => {
      cancelled = true;
      unlistenWindow?.();
      unlistenHotkey?.();
      unlistenToast?.();
      unlistenRateLimit?.();
      unlistenOpenSettings?.();
    };
  }, [
    inTauri,
    setActiveProfileId,
    setActiveThemeId,
    setCurrencyRates,
    setCurrencyTooltips,
    setCustomCss,
    setCustomThemes,
    setDemoFixtures,
    setDemoMode,
    setHealth,
    setLastParsedItem,
    setLayouts,
    setRateLimit,
    setSettings,
    setSettingsOpen,
    setSimulatedState,
    setSlotSnapshots,
    setStatProfiles,
    setToast,
    setWindowState,
  ]);

  const handleClose = () => {
    if (!inTauri) {
      return;
    }
    void getCurrentWindow().close();
  };

  return (
    <main className="pointer-events-none relative flex h-full w-full flex-col p-4">
      {demoMode && demoBackdrop !== 'transparent' ? (
        <div
          aria-hidden="true"
          data-testid="demo-backdrop"
          data-backdrop={demoBackdrop}
          className="pointer-events-none fixed inset-0 -z-10 transition-colors duration-200"
          style={{ background: BACKDROP_STYLES[demoBackdrop] }}
        />
      ) : null}

      <WidgetFrame
        widgetId="toolbar"
        label="Toolbar"
        editMode={simulatedState === 'edit-layout'}
      >
        {({ onDragStart }) => (
          <DemoToolbar inTauri={inTauri} onClose={handleClose} onDragStart={onDragStart} />
        )}
      </WidgetFrame>

      <CurrencyTickerWidget />

      <DemoPreviewStage />
      <EditLayoutOverlay />
      <LeaguePromptModal />
      <SettingsDrawer />

      {toast ? (
        <div
          role="status"
          aria-live="polite"
          data-testid="overlay-toast"
          className="poe-panel poe-panel-elevated pointer-events-none fixed bottom-6 left-1/2 -translate-x-1/2 px-3.5 py-2 text-xs shadow-lg"
          style={{
            borderColor:
              toast.level === 'error'
                ? 'var(--poe-bad)'
                : toast.level === 'warn'
                  ? 'var(--poe-warn)'
                  : 'var(--poe-border-strong)',
          }}
        >
          <span className="text-[var(--poe-text)]">{toast.message}</span>
        </div>
      ) : null}
    </main>
  );
}

export default App;
