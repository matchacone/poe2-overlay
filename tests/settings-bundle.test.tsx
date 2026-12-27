import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import starterBalancedRaw from '@data/profiles/starter-balanced.json';
import { App } from '@/App';
import { useOverlayStore } from '@/lib/store';
import { DEFAULT_THEME_ID, cloneDefaultLayouts } from '@/modules/overlay-shell';
import type { AppSettings, StatWeightProfile } from '@/types/contracts';

const DEFAULT_SETTINGS: AppSettings = {
  league: 'Conquerors of Wraeclast',
  demoMode: true,
  activeThemeId: DEFAULT_THEME_ID,
  activeProfileId: 'starter-balanced',
  hotkeys: {
    priceCheck: 'Ctrl+D',
    currencyExchange: 'Ctrl+E',
    gearCompare: 'Ctrl+Shift+D',
    editLayout: 'Ctrl+Shift+L',
  },
  tickerPairs: [
    ['divine', 'exalted'],
    ['chaos', 'exalted'],
  ],
  displayCurrency: 'exalted',
  cacheTtlSeconds: { currency: 300, uniques: 600 },
  customCss: '',
};

describe('SettingsDrawer, custom CSS, hotkeys, and config bundle', () => {
  beforeEach(() => {
    document.getElementById('poe2-custom-css')?.remove();
    useOverlayStore.setState({
      settings: { ...DEFAULT_SETTINGS, hotkeys: { ...DEFAULT_SETTINGS.hotkeys } },
      settingsOpen: true,
      demoMode: true,
      activeThemeId: DEFAULT_THEME_ID,
      layouts: cloneDefaultLayouts(),
      statProfiles: [starterBalancedRaw as StatWeightProfile],
      customThemes: [],
      customCss: '',
      toast: null,
    });
  });

  it('warns on duplicate hotkey bindings and disables Save Keybinds', () => {
    render(<App />);

    const currencyInput = screen.getByLabelText('Currency Exchange hotkey');
    fireEvent.change(currencyInput, { target: { value: 'ctrl+d' } });

    expect(screen.getByTestId('hotkey-duplicate-warning')).toHaveTextContent(/duplicate/i);
    expect(screen.getByRole('button', { name: 'Save Keybinds' })).toBeDisabled();
  });

  it('applies custom CSS live and clears it with Reset Custom CSS', () => {
    render(<App />);

    const cssInput = screen.getByLabelText('Custom CSS Overrides');
    fireEvent.change(cssInput, { target: { value: '.poe-panel { opacity: 0.88; }' } });

    expect(document.getElementById('poe2-custom-css')?.textContent).toBe(
      '.poe-panel { opacity: 0.88; }',
    );

    fireEvent.click(screen.getByRole('button', { name: 'Reset Custom CSS' }));
    expect(useOverlayStore.getState().customCss).toBe('');
    expect(document.getElementById('poe2-custom-css')).not.toBeInTheDocument();
  });

  it('exports config bundle, resets settings, and restores cleanly on re-import', async () => {
    render(<App />);

    // Customize CSS & theme before export.
    fireEvent.change(screen.getByLabelText('Custom CSS Overrides'), {
      target: { value: '.poe-panel { border-width: 2px; }' },
    });
    fireEvent.click(screen.getByRole('button', { name: /Clean Minimal Dark/ }));

    fireEvent.click(screen.getByRole('button', { name: 'Export Config Bundle' }));
    const bundleBox = screen.getByLabelText('Config bundle JSON') as HTMLTextAreaElement;
    await waitFor(() => {
      expect(bundleBox.value).toContain('clean-minimal-dark');
    });
    const exported = bundleBox.value;

    // Reset state.
    fireEvent.click(screen.getByRole('button', { name: 'Reset Custom CSS' }));
    fireEvent.click(screen.getByRole('button', { name: /PoE 2 Native Dark/ }));
    expect(useOverlayStore.getState().activeThemeId).toBe('poe2-native-dark');
    expect(useOverlayStore.getState().customCss).toBe('');

    // Re-import exported bundle.
    fireEvent.change(bundleBox, { target: { value: exported } });
    fireEvent.click(screen.getByRole('button', { name: 'Import Bundle' }));

    await waitFor(() => {
      expect(useOverlayStore.getState().activeThemeId).toBe('clean-minimal-dark');
      expect(useOverlayStore.getState().customCss).toBe('.poe-panel { border-width: 2px; }');
    });
  });

  it('rejects invalid config bundle JSON without modifying existing state', async () => {
    render(<App />);

    const bundleBox = screen.getByLabelText('Config bundle JSON');
    fireEvent.change(bundleBox, { target: { value: '{broken' } });
    fireEvent.click(screen.getByRole('button', { name: 'Import Bundle' }));

    expect(await screen.findByTestId('bundle-import-error')).toHaveTextContent(
      'Invalid JSON syntax.',
    );
    expect(useOverlayStore.getState().activeThemeId).toBe(DEFAULT_THEME_ID);
  });
});
