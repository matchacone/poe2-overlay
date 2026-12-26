import { create } from 'zustand';
import { cloneDefaultLayouts } from '@/modules/overlay-shell/layout';
import { DEFAULT_THEME_ID } from '@/modules/overlay-shell/themes';
import type {
  AppSettings,
  DemoBackdropMode,
  HealthStatus,
  OverlayPreviewState,
  OverlayWindowState,
  WidgetLayout,
} from '@/types/contracts';

interface OverlayState {
  health: HealthStatus | null;
  windowState: OverlayWindowState | null;
  settings: AppSettings | null;
  layouts: WidgetLayout[];
  demoMode: boolean;
  activeThemeId: string;
  demoBackdrop: DemoBackdropMode;
  simulatedState: OverlayPreviewState;
  setHealth: (health: HealthStatus | null) => void;
  setWindowState: (windowState: OverlayWindowState | null) => void;
  setSettings: (settings: AppSettings | null) => void;
  setLayouts: (layouts: WidgetLayout[]) => void;
  updateWidgetLayout: (id: string, patch: Partial<WidgetLayout>) => WidgetLayout[];
  resetLayouts: () => WidgetLayout[];
  setDemoMode: (demoMode: boolean) => void;
  setActiveThemeId: (themeId: string) => void;
  setDemoBackdrop: (backdrop: DemoBackdropMode) => void;
  setSimulatedState: (state: OverlayPreviewState) => void;
}

export const useOverlayStore = create<OverlayState>((set, get) => ({
  health: null,
  windowState: null,
  settings: null,
  layouts: cloneDefaultLayouts(),
  demoMode: true,
  activeThemeId: DEFAULT_THEME_ID,
  demoBackdrop: 'transparent',
  simulatedState: 'idle',
  setHealth: (health) => set({ health }),
  setWindowState: (windowState) => set({ windowState }),
  setSettings: (settings) => set({ settings }),
  setLayouts: (layouts) => set({ layouts }),
  updateWidgetLayout: (id, patch) => {
    const next = get().layouts.map((layout) =>
      layout.id === id ? { ...layout, ...patch } : layout,
    );
    set({ layouts: next });
    return next;
  },
  resetLayouts: () => {
    const defaults = cloneDefaultLayouts();
    set({ layouts: defaults });
    return defaults;
  },
  setDemoMode: (demoMode) => set({ demoMode }),
  setActiveThemeId: (activeThemeId) => set({ activeThemeId }),
  setDemoBackdrop: (demoBackdrop) => set({ demoBackdrop }),
  setSimulatedState: (simulatedState) => set({ simulatedState }),
}));
