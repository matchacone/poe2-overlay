import { create } from 'zustand';
import { DEFAULT_THEME_ID } from '@/modules/overlay-shell/themes';
import type {
  DemoBackdropMode,
  HealthStatus,
  OverlayPreviewState,
} from '@/types/contracts';

interface OverlayState {
  health: HealthStatus | null;
  demoMode: boolean;
  activeThemeId: string;
  demoBackdrop: DemoBackdropMode;
  simulatedState: OverlayPreviewState;
  setHealth: (health: HealthStatus | null) => void;
  setDemoMode: (demoMode: boolean) => void;
  setActiveThemeId: (themeId: string) => void;
  setDemoBackdrop: (backdrop: DemoBackdropMode) => void;
  setSimulatedState: (state: OverlayPreviewState) => void;
}

export const useOverlayStore = create<OverlayState>((set) => ({
  health: null,
  demoMode: true,
  activeThemeId: DEFAULT_THEME_ID,
  demoBackdrop: 'transparent',
  simulatedState: 'idle',
  setHealth: (health) => set({ health }),
  setDemoMode: (demoMode) => set({ demoMode }),
  setActiveThemeId: (activeThemeId) => set({ activeThemeId }),
  setDemoBackdrop: (demoBackdrop) => set({ demoBackdrop }),
  setSimulatedState: (simulatedState) => set({ simulatedState }),
}));
