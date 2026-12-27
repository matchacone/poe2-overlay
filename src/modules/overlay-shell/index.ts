export const OVERLAY_SHELL_MODULE_ID = 'overlay-shell' as const;

export { DemoPreviewStage } from './DemoPreviewStage';
export { DemoToolbar } from './DemoToolbar';
export { EditLayoutOverlay } from './EditLayoutOverlay';
export { LeaguePromptModal } from './LeaguePromptModal';
export { SettingsDrawer } from './SettingsDrawer';
export { ThemeEditor } from './ThemeEditor';
export { WidgetFrame } from './WidgetFrame';
export {
  DEFAULT_WIDGET_LAYOUTS,
  MAX_WIDGET_OPACITY,
  MAX_WIDGET_SCALE,
  MIN_WIDGET_OPACITY,
  MIN_WIDGET_SCALE,
  WIDGET_SCALE_PRESETS,
  clampOpacity,
  clampScale,
  clampWidgetPosition,
  cloneDefaultLayouts,
  mergeWithDefaultLayouts,
  parseLayoutsJson,
  serializeLayouts,
} from './layout';
export {
  BUILTIN_THEMES,
  DEFAULT_THEME_ID,
  REQUIRED_THEME_TOKEN_KEYS,
  ThemeValidationError,
  applyThemePack,
  getThemeById,
  validateThemePack,
} from './themes';
export { collectHitRects, useHitRects } from './useHitRects';
