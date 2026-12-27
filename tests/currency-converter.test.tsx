import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { useOverlayStore } from '@/lib/store';
import { CurrencyConverterPopup } from '@/modules/currency-exchange';
import type { CurrencyRate } from '@/types/contracts';

const SAMPLE_RATES: CurrencyRate[] = [
  {
    id: 'divine',
    name: 'Divine Orb',
    iconUrl: null,
    category: 'Currency',
    exaltedValue: 300,
    divineValue: 1,
    change7dPct: 4.5,
    sparkline7d: [280, 288, 294, 300],
    liquidity: 1000,
    updatedAt: '2026-12-27T09:00:00Z',
    source: 'poe.ninja',
    isStale: true,
  },
  {
    id: 'exalted',
    name: 'Exalted Orb',
    iconUrl: null,
    category: 'Currency',
    exaltedValue: 1,
    divineValue: 0.0033,
    change7dPct: -2.1,
    sparkline7d: [1.05, 1.02, 1.0, 1.0],
    liquidity: 5000,
    updatedAt: '2026-12-27T09:00:00Z',
    source: 'poe.ninja',
    isStale: true,
  },
  {
    id: 'chaos',
    name: 'Chaos Orb',
    iconUrl: null,
    category: 'Currency',
    exaltedValue: 15,
    divineValue: 0.05,
    change7dPct: 1.2,
    sparkline7d: [14.5, 14.8, 15.0],
    liquidity: 2000,
    updatedAt: '2026-12-27T09:00:00Z',
    source: 'poe.ninja',
    isStale: true,
  },
];

describe('CurrencyConverterPopup', () => {
  beforeEach(() => {
    useOverlayStore.setState({
      settings: null,
      currencyRates: SAMPLE_RATES,
      currencyTooltips: {},
      converterPair: ['divine', 'exalted'],
      toast: null,
    });
  });

  it('converts bidirectionally, handles zero/empty input, and swaps pairs', () => {
    render(<CurrencyConverterPopup />);

    expect(screen.getByTestId('conversion-result')).toHaveTextContent('300.0 Exalted Orb');
    expect(screen.getByTestId('currency-stale-badge')).toHaveTextContent('Stale');

    const input = screen.getByLabelText('Amount to convert');
    fireEvent.change(input, { target: { value: '2' } });
    expect(screen.getByTestId('conversion-result')).toHaveTextContent('600.0 Exalted Orb');

    fireEvent.change(input, { target: { value: '' } });
    expect(screen.getByTestId('conversion-result')).toHaveTextContent('0 Exalted Orb');

    fireEvent.change(input, { target: { value: '300' } });
    fireEvent.click(screen.getByRole('button', { name: 'Swap currencies' }));
    expect(screen.getByTestId('conversion-result')).toHaveTextContent('1.00 Divine Orb');
  });

  it('renders 7-day sparklines and plain-English currency tooltips', () => {
    render(<CurrencyConverterPopup />);

    expect(screen.getAllByTestId('sparkline-svg').length).toBeGreaterThanOrEqual(3);
    expect(screen.getByTestId('currency-tooltip-card')).toHaveTextContent(
      /Rerolls the numeric values of existing modifiers/,
    );
  });
});
