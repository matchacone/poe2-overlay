export const OVERLAY_SHELL_MODULE_ID = 'overlay-shell' as const;

export { DemoPreviewStage } from './DemoPreviewStage';
export { DemoToolbar } from './DemoToolbar';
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
