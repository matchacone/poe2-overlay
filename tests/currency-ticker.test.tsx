import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { useOverlayStore } from '@/lib/store';
import { CurrencyTickerWidget } from '@/modules/currency-exchange';
import { cloneDefaultLayouts } from '@/modules/overlay-shell';
import type { CurrencyRate } from '@/types/contracts';

const RATES: CurrencyRate[] = [
  {
    id: 'divine',
    name: 'Divine Orb',
    iconUrl: null,
    category: 'Currency',
    exaltedValue: 356.7,
    divineValue: 1,
    change7dPct: 4.2,
    sparkline7d: [340, 350, 356.7],
    liquidity: 1000,
    updatedAt: '2026-12-27T09:00:00Z',
    source: 'poe.ninja',
    isStale: false,
  },
  {
    id: 'exalted',
    name: 'Exalted Orb',
    iconUrl: null,
    category: 'Currency',
    exaltedValue: 1,
    divineValue: 0.0028,
    change7dPct: -1.5,
    sparkline7d: [1, 1, 1],
    liquidity: 5000,
    updatedAt: '2026-12-27T09:00:00Z',
    source: 'poe.ninja',
    isStale: false,
  },
  {
    id: 'chaos',
    name: 'Chaos Orb',
    iconUrl: null,
    category: 'Currency',
    exaltedValue: 14.8,
    divineValue: 0.041,
    change7dPct: 1.8,
    sparkline7d: [14.1, 14.5, 14.8],
    liquidity: 2000,
    updatedAt: '2026-12-27T09:00:00Z',
    source: 'poe.ninja',
    isStale: false,
  },
];

describe('CurrencyTickerWidget', () => {
  beforeEach(() => {
    useOverlayStore.setState({
      layouts: cloneDefaultLayouts(),
      settings: null,
      currencyRates: RATES,
      currencyTooltips: {},
      converterPair: ['divine', 'exalted'],
      simulatedState: 'idle',
    });
  });

  it('renders pinned ticker with hit-rect and opens converter preloaded on clicked pair', () => {
    render(<CurrencyTickerWidget />);

    const frame = screen.getByTestId('widget-frame-currency-ticker');
    expect(frame).toHaveAttribute('data-hit-rect', 'currency-ticker');
    expect(screen.getByText('356.7 Ex')).toBeInTheDocument();
    expect(screen.getByText('14.80 Ex')).toBeInTheDocument();

    fireEvent.click(screen.getByText('14.80 Ex'));
    expect(useOverlayStore.getState().converterPair).toEqual(['chaos', 'exalted']);
    expect(useOverlayStore.getState().simulatedState).toBe('currency-exchange');
  });

  it('hides when unpinned outside Edit Layout mode', () => {
    const unpinned = cloneDefaultLayouts().map((w) =>
      w.id === 'currency-ticker' ? { ...w, pinned: false } : w,
    );
    useOverlayStore.setState({ layouts: unpinned, simulatedState: 'idle' });

    render(<CurrencyTickerWidget />);
    expect(screen.queryByTestId('currency-ticker-widget')).not.toBeInTheDocument();
  });
});
