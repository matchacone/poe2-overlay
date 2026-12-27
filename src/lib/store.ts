import { create } from 'zustand';
import starterBalancedRaw from '@data/profiles/starter-balanced.json';
import { cloneDefaultLayouts } from '@/modules/overlay-shell/layout';
import { DEFAULT_THEME_ID } from '@/modules/overlay-shell/themes';
import type {
  AppSettings,
  CurrencyRate,
  CurrencyTooltip,
  DemoBackdropMode,
  DemoFixture,
  GearSlotSnapshot,
  HealthStatus,
  LeagueInfo,
  OverlayPreviewState,
  OverlayWindowState,
  ParsedItem,
  RateLimitEvent,
  StatWeightProfile,
  ThemePack,
  ToastPayload,
  WidgetLayout,
} from '@/types/contracts';

const DEFAULT_PROFILE = starterBalancedRaw as StatWeightProfile;

interface OverlayState {
  health: HealthStatus | null;
  windowState: OverlayWindowState | null;
  settings: AppSettings | null;
  layouts: WidgetLayout[];
  demoMode: boolean;
  activeThemeId: string;
  demoBackdrop: DemoBackdropMode;
  simulatedState: OverlayPreviewState;
  demoFixtures: DemoFixture[];
  lastParsedItem: ParsedItem | null;
  toast: ToastPayload | null;
  leagues: LeagueInfo[];
  currencyRates: CurrencyRate[];
  currencyTooltips: Record<string, CurrencyTooltip>;
  converterPair: [string, string];
  leaguePromptDismissed: boolean;
  rateLimit: RateLimitEvent | null;
  slotSnapshots: GearSlotSnapshot[];
  statProfiles: StatWeightProfile[];
  activeProfileId: string;
  settingsOpen: boolean;
  customThemes: ThemePack[];
  customCss: string;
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
  setDemoFixtures: (fixtures: DemoFixture[]) => void;
  setLastParsedItem: (item: ParsedItem | null) => void;
  setToast: (toast: ToastPayload | null) => void;
  setLeagues: (leagues: LeagueInfo[]) => void;
  setCurrencyRates: (rates: CurrencyRate[]) => void;
  setCurrencyTooltips: (tooltips: Record<string, CurrencyTooltip>) => void;
  setConverterPair: (pair: [string, string]) => void;
  setLeaguePromptDismissed: (dismissed: boolean) => void;
  setRateLimit: (rateLimit: RateLimitEvent | null) => void;
  setSlotSnapshots: (snapshots: GearSlotSnapshot[]) => void;
  setStatProfiles: (profiles: StatWeightProfile[]) => void;
  setActiveProfileId: (profileId: string) => void;
  setSettingsOpen: (open: boolean) => void;
  setCustomThemes: (themes: ThemePack[]) => void;
  setCustomCss: (css: string) => void;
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
  demoFixtures: [],
  lastParsedItem: null,
  toast: null,
  leagues: [],
  currencyRates: [],
  currencyTooltips: {},
  converterPair: ['divine', 'exalted'],
  leaguePromptDismissed: false,
  rateLimit: null,
  slotSnapshots: [],
  statProfiles: [DEFAULT_PROFILE],
  activeProfileId: DEFAULT_PROFILE.id,
  settingsOpen: false,
  customThemes: [],
  customCss: '',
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
  setDemoFixtures: (demoFixtures) => set({ demoFixtures }),
  setLastParsedItem: (lastParsedItem) => set({ lastParsedItem }),
  setToast: (toast) => set({ toast }),
  setLeagues: (leagues) => set({ leagues }),
  setCurrencyRates: (currencyRates) => set({ currencyRates }),
  setCurrencyTooltips: (currencyTooltips) => set({ currencyTooltips }),
  setConverterPair: (converterPair) => set({ converterPair }),
  setLeaguePromptDismissed: (leaguePromptDismissed) => set({ leaguePromptDismissed }),
  setRateLimit: (rateLimit) => set({ rateLimit }),
  setSlotSnapshots: (slotSnapshots) => set({ slotSnapshots }),
  setStatProfiles: (statProfiles) => set({ statProfiles }),
  setActiveProfileId: (activeProfileId) => set({ activeProfileId }),
  setSettingsOpen: (settingsOpen) => set({ settingsOpen }),
  setCustomThemes: (customThemes) => set({ customThemes }),
  setCustomCss: (customCss) => set({ customCss }),
}));
