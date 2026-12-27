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

export type ItemRarity =
  | 'normal'
  | 'magic'
  | 'rare'
  | 'unique'
  | 'currency'
  | 'gem'
  | 'waystone'
  | 'divinationCard'
  | 'unknown';

export type ModKind =
  | 'implicit'
  | 'explicit'
  | 'enchant'
  | 'rune'
  | 'desecrated'
  | 'corrupted'
  | 'grantedSkill'
  | 'unknown';

export interface ItemMod {
  rawText: string;
  normalizedTemplate: string;
  values: number[];
  kind: ModKind;
  isPrefix: boolean | null;
  tier: number | null;
  modFamily: string | null;
  tags: string[];
}

export interface AffixSlotSummary {
  prefixesUsed: number;
  prefixesMax: number;
  suffixesUsed: number;
  suffixesMax: number;
  isEstimated: boolean;
}

export interface WeaponStats {
  physicalDps: number;
  elementalDps: number;
  chaosDps: number;
  totalDps: number;
  critChance: number;
  attacksPerSecond: number;
}

export interface DefenseStats {
  armour: number | null;
  evasion: number | null;
  energyShield: number | null;
  blockChance: number | null;
  spirit: number | null;
}

export interface ParsedItem {
  rawText: string;
  itemClass: string;
  rarity: ItemRarity;
  name: string | null;
  baseType: string;
  itemLevel: number | null;
  quality: number | null;
  stackSize: [number, number] | null;
  sockets: number;
  corrupted: boolean;
  unidentified: boolean;
  advancedDataPresent: boolean;
  weaponStats: WeaponStats | null;
  defenseStats: DefenseStats | null;
  mods: ItemMod[];
  affixSummary: AffixSlotSummary | null;
}

export interface DemoFixture {
  id: string;
  label: string;
  category: string;
  rawText: string;
}

export interface ToastPayload {
  level: 'info' | 'warn' | 'error';
  message: string;
}

export interface HotkeyEventPayload {
  action: HotkeyAction;
  item?: ParsedItem | null;
  error?: string | null;
}

export interface LeagueInfo {
  id: string;
  text: string;
  realm: string;
  isStale: boolean;
}

export interface CurrencyRate {
  id: string;
  name: string;
  iconUrl: string | null;
  category: string;
  exaltedValue: number;
  divineValue: number;
  change7dPct: number;
  sparkline7d: number[];
  liquidity: number | null;
  updatedAt: string;
  source: string;
  isStale: boolean;
}

export interface CurrencyTooltip {
  id: string;
  name: string;
  shortSummary: string;
  craftingTip: string;
  tier: 'high' | 'mid' | 'basic';
}

export interface ConversionResult {
  fromId: string;
  toId: string;
  amount: number;
  convertedAmount: number;
  unitRate: number;
  inverseRate: number;
  exaltedValue: number;
  divineValue: number;
  isStale: boolean;
  updatedAt: string;
}

export interface CurrencyAmount {
  currency: string;
  amount: number;
}

export interface PriceFilterSelection {
  statId: string | null;
  label: string;
  enabled: boolean;
  min: number | null;
  max: number | null;
  kind: 'pseudo' | 'explicit' | 'implicit' | 'property';
}

export interface PriceListing {
  price: CurrencyAmount;
  exaltedEquivalent: number;
  indexedAt: string;
  accountName: string;
  whisperAvailable: boolean;
}

export interface PriceHistogramBucket {
  label: string;
  minExalted: number;
  maxExalted: number;
  count: number;
}

export interface PriceCheckResult {
  source: 'aggregator-cache' | 'trade2-live';
  league: string | null;
  queryId: string | null;
  tradeUrl: string | null;
  totalListings: number;
  medianPrice: CurrencyAmount | null;
  minPrice: CurrencyAmount | null;
  p25Exalted: number | null;
  p75Exalted: number | null;
  listings: PriceListing[];
  histogram: PriceHistogramBucket[];
  sparkline7d: number[];
  change7dPct: number | null;
  liquidity: number | null;
  fetchedAt: string;
  isStale: boolean;
  rateLimitNote: string | null;
}

export interface RateLimitEvent {
  bucket: string;
  retryAfterMs: number;
  remaining: number;
}

export type EquipmentSlot =
  | 'weapon_main'
  | 'weapon_off'
  | 'helm'
  | 'body'
  | 'gloves'
  | 'boots'
  | 'belt'
  | 'amulet'
  | 'ring_1'
  | 'ring_2';

export interface GearSlotSnapshot {
  slot: EquipmentSlot;
  item: ParsedItem;
  savedAt: string;
}

export interface StatWeightProfile {
  id: string;
  name: string;
  description: string;
  version: number;
  weights: Record<string, number>;
  openPrefixValue: number;
  openSuffixValue: number;
}

export interface StatDelta {
  statKey: string;
  label: string;
  equippedValue: number;
  candidateValue: number;
  delta: number;
  weightedScoreDelta: number;
}

export interface GearDiffResult {
  slot: EquipmentSlot;
  profileId: string;
  equippedScore: number;
  candidateScore: number;
  totalDeltaScore: number;
  verdict: 'upgrade' | 'sidegrade' | 'downgrade';
  statDeltas: StatDelta[];
  affixComparison: {
    equipped: AffixSlotSummary | null;
    candidate: AffixSlotSummary | null;
  };
}

export interface ConfigBundle {
  version: number;
  exportedAt: string;
  settings: AppSettings;
  layouts: WidgetLayout[];
  statProfiles: StatWeightProfile[];
  customThemes: ThemePack[];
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
