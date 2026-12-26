import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { App } from '@/App';
import { useOverlayStore } from '@/lib/store';
import { DEFAULT_THEME_ID } from '@/modules/overlay-shell';

describe('App Demo Mode, themes, and hit-rect shell', () => {
  beforeEach(() => {
    useOverlayStore.setState({
      health: null,
      windowState: null,
      demoMode: true,
      activeThemeId: DEFAULT_THEME_ID,
      demoBackdrop: 'transparent',
      simulatedState: 'idle',
    });
    document.documentElement.removeAttribute('data-theme');
  });

  it('applies default PoE 2 Native Dark theme and marks toolbar as hit-rect', () => {
    render(<App />);

    const pill = screen.getByTestId('overlay-status-pill');
    expect(pill).toBeInTheDocument();
    expect(pill).toHaveAttribute('data-hit-rect', 'toolbar');
    expect(pill).toHaveTextContent('poe2-overlay v0.1.0');
    expect(screen.getByRole('button', { name: 'Demo' })).toHaveAttribute('aria-pressed', 'true');
    expect(document.documentElement.dataset.theme).toBe('poe2-native-dark');
    expect(screen.queryByTestId('demo-backdrop')).not.toBeInTheDocument();
  });

  it('switches themes and updates CSS custom properties on document root', () => {
    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: 'Minimal Dark' }));
    expect(document.documentElement.dataset.theme).toBe('clean-minimal-dark');
    expect(document.documentElement.style.getPropertyValue('--poe-accent')).toBe('#7ba4d9');

    fireEvent.click(screen.getByRole('button', { name: 'PoE 2 Dark' }));
    expect(document.documentElement.dataset.theme).toBe('poe2-native-dark');
    expect(document.documentElement.style.getPropertyValue('--poe-accent')).toBe('#c9a25e');
  });

  it('toggles between Demo and Live modes and clears simulated backdrop', () => {
    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: 'Dark' }));
    expect(screen.getByTestId('demo-backdrop')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Demo' }));
    expect(screen.getByRole('button', { name: 'Live' })).toHaveAttribute('aria-pressed', 'false');
    expect(screen.queryByTestId('demo-backdrop')).not.toBeInTheDocument();
  });

  it('toggles dark and bright demo backdrops', () => {
    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: 'Dark' }));
    expect(screen.getByTestId('demo-backdrop')).toHaveAttribute('data-backdrop', 'dark-scene');

    fireEvent.click(screen.getByRole('button', { name: 'Bright' }));
    expect(screen.getByTestId('demo-backdrop')).toHaveAttribute('data-backdrop', 'bright-scene');

    fireEvent.click(screen.getByRole('button', { name: 'Transparent' }));
    expect(screen.queryByTestId('demo-backdrop')).not.toBeInTheDocument();
  });

  it('shows simulated preview cards with hit-rect markers and resets on Escape', () => {
    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: 'Price Check' }));
    expect(screen.getByTestId('demo-preview-price-check')).toHaveAttribute('data-hit-rect');

    fireEvent.click(screen.getByRole('button', { name: 'Gear Compare' }));
    expect(screen.getByTestId('demo-preview-gear-compare')).toHaveAttribute('data-hit-rect');

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByTestId('demo-preview-stage')).not.toBeInTheDocument();
  });
});
