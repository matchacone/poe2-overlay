import cleanMinimalDarkRaw from '@data/themes/clean-minimal-dark.json';
import poe2NativeDarkRaw from '@data/themes/poe2-native-dark.json';
import {
  REQUIRED_THEME_TOKENS,
  type ThemePack,
  type ThemeTokenKey,
} from '@/types/contracts';

export const DEFAULT_THEME_ID = 'poe2-native-dark' as const;
export const REQUIRED_THEME_TOKEN_KEYS: readonly ThemeTokenKey[] = REQUIRED_THEME_TOKENS;

const KEBAB_CASE_RE = /^[a-z0-9-]+$/;
const UNSAFE_CSS_RE = /[;{}]|url\s*\(|expression\s*\(/i;

export class ThemeValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ThemeValidationError';
  }
}

function isPlainRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Validates an untrusted theme JSON payload before applying its CSS custom properties. */
export function validateThemePack(raw: unknown): ThemePack {
  if (!isPlainRecord(raw)) {
    throw new ThemeValidationError('Theme pack must be a JSON object.');
  }

  const { id, name, description, version, tokens } = raw;

  if (typeof id !== 'string' || !KEBAB_CASE_RE.test(id)) {
    throw new ThemeValidationError('Theme "id" must be a non-empty kebab-case string.');
  }

  if (typeof name !== 'string' || name.trim().length === 0) {
    throw new ThemeValidationError('Theme "name" must be a non-empty string.');
  }

  if (typeof description !== 'string') {
    throw new ThemeValidationError('Theme "description" must be a string.');
  }

  if (typeof version !== 'number' || !Number.isInteger(version) || version < 1) {
    throw new ThemeValidationError('Theme "version" must be a positive integer.');
  }

  if (!isPlainRecord(tokens)) {
    throw new ThemeValidationError('Theme "tokens" must be a JSON object.');
  }

  const validatedTokens: Record<string, string> = {};

  for (const [key, value] of Object.entries(tokens)) {
    if (!key.startsWith('--poe-')) {
      throw new ThemeValidationError(`Invalid token key "${key}": keys must start with "--poe-".`);
    }
    if (typeof value !== 'string' || value.trim().length === 0) {
      throw new ThemeValidationError(`Token "${key}" must be a non-empty string.`);
    }
    if (UNSAFE_CSS_RE.test(value)) {
      throw new ThemeValidationError(`Token "${key}" contains disallowed CSS syntax.`);
    }
    validatedTokens[key] = value.trim();
  }

  for (const requiredKey of REQUIRED_THEME_TOKEN_KEYS) {
    if (!(requiredKey in validatedTokens)) {
      throw new ThemeValidationError(`Missing required theme token "${requiredKey}".`);
    }
  }

  return {
    id,
    name: name.trim(),
    description: description.trim(),
    version,
    tokens: validatedTokens as ThemePack['tokens'],
  };
}

export const BUILTIN_THEMES: readonly ThemePack[] = [
  validateThemePack(poe2NativeDarkRaw),
  validateThemePack(cleanMinimalDarkRaw),
];

export function getThemeById(id: string): ThemePack {
  return BUILTIN_THEMES.find((theme) => theme.id === id) ?? BUILTIN_THEMES[0];
}

export function applyThemePack(theme: ThemePack, root: HTMLElement = document.documentElement): void {
  root.dataset.theme = theme.id;
  for (const [key, value] of Object.entries(theme.tokens)) {
    root.style.setProperty(key, value);
  }
}
