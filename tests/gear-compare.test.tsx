import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import starterBalancedRaw from '@data/profiles/starter-balanced.json';
import { useOverlayStore } from '@/lib/store';
import { GearComparePopup, VerdictBadge } from '@/modules/gear-compare';
import type { ParsedItem, StatWeightProfile } from '@/types/contracts';

const DEFAULT_PROFILE = starterBalancedRaw as StatWeightProfile;

const EQUIPPED_RING: ParsedItem = {
  rawText: 'Item Class: Rings\nRarity: Rare\nOld Band\nIron Ring',
  itemClass: 'Rings',
  rarity: 'rare',
  name: 'Old Band',
  baseType: 'Iron Ring',
  itemLevel: 68,
  quality: null,
  stackSize: null,
  sockets: 0,
  corrupted: false,
  unidentified: false,
  advancedDataPresent: true,
  weaponStats: null,
  defenseStats: null,
  mods: [
    {
      rawText: '+40 to maximum Life',
      normalizedTemplate: '+# to maximum Life',
      values: [40],
      kind: 'explicit',
      isPrefix: true,
      tier: 4,
      modFamily: 'Life',
      tags: ['Life'],
    },
  ],
  affixSummary: {
    prefixesUsed: 1,
    prefixesMax: 3,
    suffixesUsed: 1,
    suffixesMax: 3,
    isEstimated: false,
  },
};

const CANDIDATE_RING: ParsedItem = {
  rawText: 'Item Class: Rings\nRarity: Rare\nGale Coil\nRuby Ring',
  itemClass: 'Rings',
  rarity: 'rare',
  name: 'Gale Coil',
  baseType: 'Ruby Ring',
  itemLevel: 82,
  quality: null,
  stackSize: null,
  sockets: 0,
  corrupted: false,
  unidentified: false,
  advancedDataPresent: false,
  weaponStats: null,
  defenseStats: null,
  mods: [
    {
      rawText: '+90 to maximum Life',
      normalizedTemplate: '+# to maximum Life',
      values: [90],
      kind: 'explicit',
      isPrefix: true,
      tier: null,
      modFamily: 'Life',
      tags: [],
    },
    {
      rawText: '+30% to Fire Resistance',
      normalizedTemplate: '+#% to Fire Resistance',
      values: [30],
      kind: 'explicit',
      isPrefix: false,
      tier: null,
      modFamily: 'FireResistance',
      tags: [],
    },
  ],
  affixSummary: {
    prefixesUsed: 1,
    prefixesMax: 3,
    suffixesUsed: 1,
    suffixesMax: 3,
    isEstimated: true,
  },
};

describe('GearComparePopup and VerdictBadge', () => {
  beforeEach(() => {
    useOverlayStore.setState({
      lastParsedItem: CANDIDATE_RING,
      slotSnapshots: [],
      statProfiles: [{ ...DEFAULT_PROFILE, weights: { ...DEFAULT_PROFILE.weights } }],
      activeProfileId: DEFAULT_PROFILE.id,
    });
  });

  it('renders VerdictBadge states cleanly', () => {
    const { rerender } = render(<VerdictBadge verdict="upgrade" delta={12.5} />);
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('Upgrade');
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('+12.5');

    rerender(<VerdictBadge verdict="downgrade" delta={-8.2} />);
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('Downgrade');
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('-8.2');

    rerender(<VerdictBadge verdict="sidegrade" delta={1.0} />);
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('Sidegrade');
  });

  it('compares candidate against pinned slot, shows estimated badge, and updates score live on weight edit', () => {
    useOverlayStore.setState({
      slotSnapshots: [
        {
          slot: 'ring_1',
          item: EQUIPPED_RING,
          savedAt: '2026-12-27T09:00:00Z',
        },
      ],
    });

    render(<GearComparePopup />);

    expect(screen.getByText('vs. Old Band')).toBeInTheDocument();
    expect(screen.getByText(/Candidate: 1\/3P • 1\/3S \(estimated\)/)).toBeInTheDocument();
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('+86.0');

    fireEvent.click(screen.getByRole('button', { name: 'Edit Weights' }));
    const lifeInput = screen.getByLabelText('Weight for Max Life');
    fireEvent.change(lifeInput, { target: { value: '2' } });

    // Life delta is +50, raising weight from 1 -> 2 increases delta score by +50 (86 -> 136).
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('+136.0');
  });

  it('shows inline validation error on invalid JSON import without overwriting existing profiles', () => {
    render(<GearComparePopup />);

    fireEvent.click(screen.getByRole('button', { name: 'Edit Weights' }));
    fireEvent.change(screen.getByLabelText('Stat profile JSON input'), {
      target: { value: '{not valid json' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Import Profile JSON' }));

    expect(screen.getByTestId('profile-import-error')).toHaveTextContent('Invalid JSON syntax.');
    expect(useOverlayStore.getState().statProfiles).toHaveLength(1);
    expect(useOverlayStore.getState().statProfiles[0].id).toBe('starter-balanced');
  });

  it('pins and clears an equipped slot snapshot', () => {
    render(<GearComparePopup />);

    expect(screen.getByText('No equipped item pinned')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Pin as Equipped' }));
    expect(screen.getByText('vs. Gale Coil')).toBeInTheDocument();
    expect(screen.getByTestId('verdict-badge')).toHaveTextContent('Sidegrade');

    fireEvent.click(screen.getByRole('button', { name: 'Clear equipped slot' }));
    expect(screen.getByText('No equipped item pinned')).toBeInTheDocument();
  });
});
