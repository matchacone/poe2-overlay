import { describe, expect, it } from 'vitest';
import {
  BUILTIN_THEMES,
  DEFAULT_THEME_ID,
  REQUIRED_THEME_TOKEN_KEYS,
  ThemeValidationError,
  applyThemePack,
  getThemeById,
  validateThemePack,
} from '@/modules/overlay-shell/themes';

function cloneDefaultTheme(): Record<string, unknown> {
  const base = getThemeById(DEFAULT_THEME_ID);
  return {
    id: base.id,
    name: base.name,
    description: base.description,
    version: base.version,
    tokens: { ...base.tokens },
  };
}

describe('theme presets and validator', () => {
  it('loads both built-in presets with all required --poe-* tokens', () => {
    expect(BUILTIN_THEMES.map((theme) => theme.id)).toEqual([
      'poe2-native-dark',
      'clean-minimal-dark',
    ]);

    for (const theme of BUILTIN_THEMES) {
      for (const token of REQUIRED_THEME_TOKEN_KEYS) {
        expect(theme.tokens[token]).toBeTruthy();
      }
    }
  });

  it('rejects non-kebab-case theme ids', () => {
    const payload = cloneDefaultTheme();
    payload.id = 'Bad Theme ID!';
    expect(() => validateThemePack(payload)).toThrow(ThemeValidationError);
  });

  it('rejects theme packs missing a required token', () => {
    const payload = cloneDefaultTheme();
    const tokens = payload.tokens as Record<string, string>;
    delete tokens['--poe-accent'];
    expect(() => validateThemePack(payload)).toThrow(/--poe-accent/);
  });

  it('rejects unknown token keys without the --poe- prefix', () => {
    const payload = cloneDefaultTheme();
    const tokens = payload.tokens as Record<string, string>;
    tokens['--evil-color'] = '#000';
    expect(() => validateThemePack(payload)).toThrow(ThemeValidationError);
  });

  it('rejects token values with disallowed CSS injection syntax', () => {
    const semicolonPayload = cloneDefaultTheme();
    (semicolonPayload.tokens as Record<string, string>)['--poe-accent'] = '#fff; display: none';
    expect(() => validateThemePack(semicolonPayload)).toThrow(ThemeValidationError);

    const urlPayload = cloneDefaultTheme();
    (urlPayload.tokens as Record<string, string>)['--poe-surface'] = 'url(https://evil.example/x)';
    expect(() => validateThemePack(urlPayload)).toThrow(ThemeValidationError);
  });

  it('applies theme tokens and data-theme attribute cleanly when switching presets', () => {
    const el = document.createElement('div');
    const nativeDark = getThemeById('poe2-native-dark');
    const minimalDark = getThemeById('clean-minimal-dark');

    applyThemePack(nativeDark, el);
    expect(el.dataset.theme).toBe('poe2-native-dark');
    expect(el.style.getPropertyValue('--poe-accent')).toBe('#c9a25e');

    applyThemePack(minimalDark, el);
    expect(el.dataset.theme).toBe('clean-minimal-dark');
    expect(el.style.getPropertyValue('--poe-accent')).toBe('#7ba4d9');
    expect(el.style.getPropertyValue('--poe-radius')).toBe('8px');
  });

  it('falls back to default theme for unknown ids', () => {
    expect(getThemeById('does-not-exist').id).toBe(DEFAULT_THEME_ID);
  });
});
