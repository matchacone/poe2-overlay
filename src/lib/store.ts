import { create } from 'zustand';
import type { HealthStatus } from '@/types/contracts';

interface OverlayState {
  health: HealthStatus | null;
  demoMode: boolean;
  setHealth: (health: HealthStatus | null) => void;
  setDemoMode: (demoMode: boolean) => void;
}

export const useOverlayStore = create<OverlayState>((set) => ({
  health: null,
  demoMode: true,
  setHealth: (health) => set({ health }),
  setDemoMode: (demoMode) => set({ demoMode }),
}));
