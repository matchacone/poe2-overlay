import { create } from 'zustand';
import { DEFAULT_THEME_ID } from '@/modules/overlay-shell/themes';
import type {
  DemoBackdropMode,
  HealthStatus,
  OverlayPreviewState,
  OverlayWindowState,
} from '@/types/contracts';

interface OverlayState {
  health: HealthStatus | null;
  windowState: OverlayWindowState | null;
  demoMode: boolean;
  activeThemeId: string;
  demoBackdrop: DemoBackdropMode;
  simulatedState: OverlayPreviewState;
  setHealth: (health: HealthStatus | null) => void;
  setWindowState: (windowState: OverlayWindowState | null) => void;
  setDemoMode: (demoMode: boolean) => void;
  setActiveThemeId: (themeId: string) => void;
  setDemoBackdrop: (backdrop: DemoBackdropMode) => void;
  setSimulatedState: (state: OverlayPreviewState) => void;
}

export const useOverlayStore = create<OverlayState>((set) => ({
  health: null,
  windowState: null,
  demoMode: true,
  activeThemeId: DEFAULT_THEME_ID,
  demoBackdrop: 'transparent',
  simulatedState: 'idle',
  setHealth: (health) => set({ health }),
  setWindowState: (windowState) => set({ windowState }),
  setDemoMode: (demoMode) => set({ demoMode }),
  setActiveThemeId: (activeThemeId) => set({ activeThemeId }),
  setDemoBackdrop: (demoBackdrop) => set({ demoBackdrop }),
  setSimulatedState: (simulatedState) => set({ simulatedState }),
}));
