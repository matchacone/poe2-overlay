export type ModuleId =
  | 'overlay-shell'
  | 'item-parser'
  | 'market-client'
  | 'price-check'
  | 'currency-exchange'
  | 'gear-compare';

export interface IpcError {
  code: string;
  message: string;
}

export interface HealthStatus {
  appName: string;
  version: string;
  status: 'ok';
  modules: ModuleId[];
}

export interface PhysicalRect {
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
}

export interface OverlayWindowState {
  gameFound: boolean;
  gameFocused: boolean;
  overlayFocused: boolean;
  overlayVisible: boolean;
  demoMode: boolean;
  bounds: PhysicalRect | null;
}

export interface HitRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ViewportSize {
  width: number;
  height: number;
}

export type HotkeyAction = 'priceCheck' | 'currencyExchange' | 'gearCompare' | 'editLayout';

export interface HotkeyEventPayload {
  action: HotkeyAction;
}

export interface HotkeyBindings {
  priceCheck: string;
  currencyExchange: string;
  gearCompare: string;
  editLayout: string;
}

export interface CacheTtlSettings {
  currency: number;
  uniques: number;
}

export interface AppSettings {
  league: string | null;
  demoMode: boolean;
  activeThemeId: string;
  activeProfileId: string;
  hotkeys: HotkeyBindings;
  tickerPairs: Array<[string, string]>;
  displayCurrency: 'exalted' | 'divine';
  cacheTtlSeconds: CacheTtlSettings;
  customCss: string;
}

export interface WidgetLayout {
  id: string;
  enabled: boolean;
  pinned: boolean;
  x: number;
  y: number;
  width: number;
  height?: number | null;
  opacity: number;
  scale: number;
}

export const REQUIRED_THEME_TOKENS = [
  '--poe-surface',
  '--poe-surface-elevated',
  '--poe-surface-subtle',
  '--poe-border',
  '--poe-border-strong',
  '--poe-accent',
  '--poe-accent-bright',
  '--poe-text',
  '--poe-text-muted',
  '--poe-good',
  '--poe-warn',
  '--poe-bad',
  '--poe-shadow',
  '--poe-radius',
  '--poe-font-ui',
  '--poe-font-heading',
] as const;

export type ThemeTokenKey = (typeof REQUIRED_THEME_TOKENS)[number];

export interface ThemePack {
  id: string;
  name: string;
  description: string;
  version: number;
  tokens: Record<ThemeTokenKey, string> & Record<`--poe-${string}`, string>;
}

export type DemoBackdropMode = 'transparent' | 'dark-scene' | 'bright-scene';

export type OverlayPreviewState =
  | 'idle'
  | 'price-check'
  | 'currency-exchange'
  | 'gear-compare'
  | 'edit-layout';
