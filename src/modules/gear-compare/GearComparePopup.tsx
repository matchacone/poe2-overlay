import { useEffect, useMemo, useState } from 'react';
import { Pin, Scale, SlidersHorizontal, Trash2, Upload } from 'lucide-react';
import {
  clearSlotSnapshot,
  importStatProfile,
  isTauriRuntime,
  pinSlotSnapshot,
  saveStatProfile,
} from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import type { EquipmentSlot, StatWeightProfile } from '@/types/contracts';
import {
  EDITABLE_WEIGHT_KEYS,
  EQUIPMENT_SLOTS,
  computeClientGearDiff,
  inferSlotFromItemClass,
  validateProfileJson,
} from './compare';
import { VerdictBadge } from './VerdictBadge';

function formatAffixLine(
  label: string,
  affix: { prefixesUsed: number; prefixesMax: number; suffixesUsed: number; suffixesMax: number; isEstimated: boolean } | null,
): string {
  if (!affix) return `${label}: —`;
  return `${label}: ${affix.prefixesUsed}/${affix.prefixesMax}P • ${affix.suffixesUsed}/${affix.suffixesMax}S${affix.isEstimated ? ' (estimated)' : ' (advanced)'}`;
}

export function GearComparePopup() {
  const candidate = useOverlayStore((s) => s.lastParsedItem);
  const slotSnapshots = useOverlayStore((s) => s.slotSnapshots);
  const statProfiles = useOverlayStore((s) => s.statProfiles);
  const activeProfileId = useOverlayStore((s) => s.activeProfileId);
  const setSlotSnapshots = useOverlayStore((s) => s.setSlotSnapshots);
  const setStatProfiles = useOverlayStore((s) => s.setStatProfiles);
  const setActiveProfileId = useOverlayStore((s) => s.setActiveProfileId);

  const [selectedSlot, setSelectedSlot] = useState<EquipmentSlot>('ring_1');
  const [showEditor, setShowEditor] = useState(false);
  const [importJson, setImportJson] = useState('');
  const [importError, setImportError] = useState<string | null>(null);

  useEffect(() => {
    if (candidate) {
      setSelectedSlot(inferSlotFromItemClass(candidate.itemClass));
    }
  }, [candidate]);

  const activeProfile: StatWeightProfile = useMemo(() => {
    return statProfiles.find((p) => p.id === activeProfileId) ?? statProfiles[0];
  }, [activeProfileId, statProfiles]);

  const equippedSnapshot = useMemo(
    () => slotSnapshots.find((s) => s.slot === selectedSlot) ?? null,
    [selectedSlot, slotSnapshots],
  );

  const diff = useMemo(() => {
    if (!candidate || !activeProfile) return null;
    return computeClientGearDiff(
      selectedSlot,
      equippedSnapshot?.item ?? null,
      candidate,
      activeProfile,
    );
  }, [activeProfile, candidate, equippedSnapshot, selectedSlot]);

  if (!candidate || !diff || !activeProfile) {
    return (
      <section
        className="poe-panel poe-panel-elevated pointer-events-auto w-full max-w-sm p-4 text-xs"
        data-testid="demo-preview-gear-compare"
        data-hit-rect="gear-compare-popup"
      >
        <header className="mb-3 flex items-center justify-between border-b border-[var(--poe-border)] pb-2">
          <div className="flex items-center gap-2">
            <Scale className="h-3.5 w-3.5 text-[var(--poe-accent)]" />
            <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
              Ring Slot Compare
            </h2>
          </div>
          <VerdictBadge verdict="upgrade" delta={14.5} />
        </header>
        <ul className="poe-tabular space-y-1.5">
          <li className="flex justify-between">
            <span className="text-[var(--poe-text-muted)]">Maximum Life</span>
            <span style={{ color: 'var(--poe-good)' }}>+42</span>
          </li>
          <li className="flex justify-between">
            <span className="text-[var(--poe-text-muted)]">Fire Resistance</span>
            <span style={{ color: 'var(--poe-good)' }}>+18%</span>
          </li>
          <li className="flex justify-between">
            <span className="text-[var(--poe-text-muted)]">Cold Resistance</span>
            <span style={{ color: 'var(--poe-bad)' }}>-6%</span>
          </li>
        </ul>
        <p className="mt-3 border-t border-[var(--poe-border)] pt-2 text-[var(--poe-text-muted)]">
          2/3 Prefixes • 2/3 Suffixes (1 open each)
        </p>
        <p className="mt-2 text-[10px] text-[var(--poe-text-muted)]">
          Press Esc to return focus to PoE 2.
        </p>
      </section>
    );
  }

  const title = candidate.name ? `${candidate.name} — ${candidate.baseType}` : candidate.baseType;

  const handlePinCandidate = () => {
    const localSnapshot = {
      slot: selectedSlot,
      item: candidate,
      savedAt: new Date().toISOString(),
    };
    const nextLocal = [...slotSnapshots.filter((s) => s.slot !== selectedSlot), localSnapshot];
    setSlotSnapshots(nextLocal);
    if (isTauriRuntime()) {
      void pinSlotSnapshot(selectedSlot, candidate).then((saved) => {
        if (saved.length > 0) setSlotSnapshots(saved);
      });
    }
  };

  const handleClearSlot = () => {
    setSlotSnapshots(slotSnapshots.filter((s) => s.slot !== selectedSlot));
    if (isTauriRuntime()) {
      void clearSlotSnapshot(selectedSlot).then((saved) => setSlotSnapshots(saved));
    }
  };

  const handleWeightChange = (key: string, raw: string) => {
    const val = Number(raw);
    if (!Number.isFinite(val)) return;
    const updated: StatWeightProfile = {
      ...activeProfile,
      weights: { ...activeProfile.weights, [key]: val },
    };
    setStatProfiles(statProfiles.map((p) => (p.id === updated.id ? updated : p)));
    if (isTauriRuntime()) {
      void saveStatProfile(updated).then((saved) => {
        if (saved.length > 0) setStatProfiles(saved);
      });
    }
  };

  const handleAffixValueChange = (field: 'openPrefixValue' | 'openSuffixValue', raw: string) => {
    const val = Number(raw);
    if (!Number.isFinite(val)) return;
    const updated: StatWeightProfile = { ...activeProfile, [field]: val };
    setStatProfiles(statProfiles.map((p) => (p.id === updated.id ? updated : p)));
    if (isTauriRuntime()) {
      void saveStatProfile(updated).then((saved) => {
        if (saved.length > 0) setStatProfiles(saved);
      });
    }
  };

  const handleImportProfile = () => {
    setImportError(null);
    const { profile, error } = validateProfileJson(importJson);
    if (error || !profile) {
      setImportError(error ?? 'Invalid profile JSON.');
      return;
    }

    const next = statProfiles.some((p) => p.id === profile.id)
      ? statProfiles.map((p) => (p.id === profile.id ? profile : p))
      : [...statProfiles, profile];
    setStatProfiles(next);
    setActiveProfileId(profile.id);
    setImportJson('');

    if (isTauriRuntime()) {
      void importStatProfile(JSON.stringify(profile))
        .then((saved) => {
          if (saved.length > 0) setStatProfiles(saved);
        })
        .catch((err: unknown) => {
          setImportError(err instanceof Error ? err.message : 'Failed to save imported profile.');
        });
    }
  };

  return (
    <section
      className="poe-panel poe-panel-elevated pointer-events-auto max-h-[82vh] w-full max-w-lg overflow-y-auto p-4 text-xs"
      data-testid="demo-preview-gear-compare"
      data-hit-rect="gear-compare-popup"
    >
      <header className="mb-3 flex items-start justify-between gap-2 border-b border-[var(--poe-border)] pb-2">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <Scale className="h-3.5 w-3.5 shrink-0 text-[var(--poe-accent)]" />
            <h2 className="poe-heading truncate text-sm font-semibold text-[var(--poe-accent-bright)]">
              {title}
            </h2>
          </div>
          <p className="mt-0.5 text-[10px] text-[var(--poe-text-muted)]">
            {candidate.itemClass} • {candidate.rarity}
            {candidate.itemLevel !== null ? ` • iLvl ${candidate.itemLevel}` : ''}
          </p>
        </div>
        <VerdictBadge verdict={diff.verdict} delta={diff.totalDeltaScore} />
      </header>

      <div className="mb-3 flex flex-wrap items-center gap-2 rounded bg-[var(--poe-surface-subtle)] p-2">
        <select
          aria-label="Equipment slot"
          value={selectedSlot}
          onChange={(e) => setSelectedSlot(e.target.value as EquipmentSlot)}
          className="rounded border border-[var(--poe-border)] bg-black/25 px-2 py-1 text-[11px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
        >
          {EQUIPMENT_SLOTS.map((s) => (
            <option key={s.id} value={s.id}>
              {s.label}
            </option>
          ))}
        </select>

        <button
          type="button"
          onClick={handlePinCandidate}
          className="inline-flex items-center gap-1 rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/15 px-2 py-1 text-[11px] text-[var(--poe-accent-bright)] hover:bg-[var(--poe-accent)]/25"
        >
          <Pin className="h-3 w-3" />
          <span>Pin as Equipped</span>
        </button>

        {equippedSnapshot ? (
          <button
            type="button"
            onClick={handleClearSlot}
            aria-label="Clear equipped slot"
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2 py-1 text-[11px] text-[var(--poe-text-muted)] hover:text-[var(--poe-bad)]"
          >
            <Trash2 className="h-3 w-3" />
            <span>Clear</span>
          </button>
        ) : null}

        <span className="ml-auto truncate text-[10px] text-[var(--poe-text-muted)]">
          {equippedSnapshot
            ? `vs. ${equippedSnapshot.item.name ?? equippedSnapshot.item.baseType}`
            : 'No equipped item pinned'}
        </span>
      </div>

      {candidate.weaponStats ? (
        <div className="poe-tabular mb-3 grid grid-cols-3 gap-2 rounded bg-[var(--poe-surface-subtle)] px-2.5 py-2 text-[11px]">
          <div>
            <p className="text-[10px] uppercase text-[var(--poe-text-muted)]">Total DPS</p>
            <p className="font-semibold text-[var(--poe-accent-bright)]">
              {candidate.weaponStats.totalDps.toFixed(1)}
            </p>
          </div>
          <div>
            <p className="text-[10px] uppercase text-[var(--poe-text-muted)]">Phys / Ele</p>
            <p className="text-[var(--poe-text)]">
              {candidate.weaponStats.physicalDps.toFixed(0)} /{' '}
              {candidate.weaponStats.elementalDps.toFixed(0)}
            </p>
          </div>
          <div>
            <p className="text-[10px] uppercase text-[var(--poe-text-muted)]">Crit / APS</p>
            <p className="text-[var(--poe-text)]">
              {candidate.weaponStats.critChance.toFixed(1)}% /{' '}
              {candidate.weaponStats.attacksPerSecond.toFixed(2)}
            </p>
          </div>
        </div>
      ) : null}

      {diff.statDeltas.length > 0 ? (
        <div className="mb-3 overflow-x-auto rounded border border-[var(--poe-border)]">
          <table className="poe-tabular w-full text-left text-[11px]">
            <thead className="bg-[var(--poe-surface-subtle)] text-[10px] uppercase text-[var(--poe-text-muted)]">
              <tr>
                <th className="px-2 py-1">Stat</th>
                <th className="px-2 py-1 text-right">Eq</th>
                <th className="px-2 py-1 text-right">New</th>
                <th className="px-2 py-1 text-right">Delta</th>
                <th className="px-2 py-1 text-right">Score</th>
              </tr>
            </thead>
            <tbody>
              {diff.statDeltas.slice(0, 10).map((row) => {
                const color =
                  row.weightedScoreDelta > 0
                    ? 'var(--poe-good)'
                    : row.weightedScoreDelta < 0
                      ? 'var(--poe-bad)'
                      : 'var(--poe-text-muted)';
                const sign = row.delta > 0 ? '+' : '';
                const scoreSign = row.weightedScoreDelta > 0 ? '+' : '';
                return (
                  <tr key={row.statKey} className="border-t border-[var(--poe-border)]/50">
                    <td className="px-2 py-1 text-[var(--poe-text)]">{row.label}</td>
                    <td className="px-2 py-1 text-right text-[var(--poe-text-muted)]">
                      {row.equippedValue}
                    </td>
                    <td className="px-2 py-1 text-right text-[var(--poe-text)]">
                      {row.candidateValue}
                    </td>
                    <td className="px-2 py-1 text-right" style={{ color }}>
                      {`${sign}${row.delta}`}
                    </td>
                    <td className="px-2 py-1 text-right font-medium" style={{ color }}>
                      {`${scoreSign}${row.weightedScoreDelta.toFixed(1)}`}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      ) : (
        <p className="mb-3 text-[11px] text-[var(--poe-text-muted)]">
          No comparable numeric stats detected.
        </p>
      )}

      <div className="poe-tabular mb-3 flex flex-wrap justify-between gap-2 border-t border-[var(--poe-border)] pt-2 text-[11px] text-[var(--poe-text-muted)]">
        <span>{formatAffixLine('Equipped', diff.affixComparison.equipped)}</span>
        <span>{formatAffixLine('Candidate', diff.affixComparison.candidate)}</span>
      </div>

      <div className="flex items-center justify-between gap-2 border-t border-[var(--poe-border)] pt-2">
        <div className="flex items-center gap-2">
          <select
            aria-label="Stat weight profile"
            value={activeProfile.id}
            onChange={(e) => setActiveProfileId(e.target.value)}
            className="rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] px-2 py-1 text-[11px] text-[var(--poe-text)] focus:outline-none"
          >
            {statProfiles.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
          <button
            type="button"
            onClick={() => setShowEditor((prev) => !prev)}
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2 py-1 text-[11px] text-[var(--poe-text-muted)] hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]"
          >
            <SlidersHorizontal className="h-3 w-3" />
            <span>{showEditor ? 'Hide Weights' : 'Edit Weights'}</span>
          </button>
        </div>
        <span className="text-[10px] text-[var(--poe-text-muted)]">Esc to close</span>
      </div>

      {showEditor ? (
        <div
          data-testid="stat-weight-editor"
          className="mt-3 space-y-3 rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)]/50 p-3"
        >
          <div className="grid grid-cols-2 gap-2">
            {EDITABLE_WEIGHT_KEYS.map(({ key, label }) => (
              <label key={key} className="flex items-center justify-between gap-2 text-[11px]">
                <span className="text-[var(--poe-text-muted)]">{label}</span>
                <input
                  type="number"
                  step="0.1"
                  aria-label={`Weight for ${label}`}
                  value={activeProfile.weights[key] ?? 0}
                  onChange={(e) => handleWeightChange(key, e.target.value)}
                  className="poe-tabular w-16 rounded border border-[var(--poe-border)] bg-black/25 px-1.5 py-0.5 text-right text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
                />
              </label>
            ))}
            <label className="flex items-center justify-between gap-2 text-[11px]">
              <span className="text-[var(--poe-text-muted)]">Open Prefix</span>
              <input
                type="number"
                step="0.5"
                aria-label="Weight for Open Prefix"
                value={activeProfile.openPrefixValue}
                onChange={(e) => handleAffixValueChange('openPrefixValue', e.target.value)}
                className="poe-tabular w-16 rounded border border-[var(--poe-border)] bg-black/25 px-1.5 py-0.5 text-right text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
              />
            </label>
            <label className="flex items-center justify-between gap-2 text-[11px]">
              <span className="text-[var(--poe-text-muted)]">Open Suffix</span>
              <input
                type="number"
                step="0.5"
                aria-label="Weight for Open Suffix"
                value={activeProfile.openSuffixValue}
                onChange={(e) => handleAffixValueChange('openSuffixValue', e.target.value)}
                className="poe-tabular w-16 rounded border border-[var(--poe-border)] bg-black/25 px-1.5 py-0.5 text-right text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
              />
            </label>
          </div>

          <div className="space-y-1.5 border-t border-[var(--poe-border)] pt-2">
            <label className="block text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]">
              Import Stat Profile JSON
            </label>
            <textarea
              rows={3}
              aria-label="Stat profile JSON input"
              value={importJson}
              onChange={(e) => {
                setImportJson(e.target.value);
                if (importError) setImportError(null);
              }}
              placeholder='{"id":"custom","name":"Custom","description":"","version":1,"weights":{"max_life":2},"openPrefixValue":5,"openSuffixValue":5}'
              className="w-full rounded border border-[var(--poe-border)] bg-black/25 p-2 font-mono text-[10px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
            />
            {importError ? (
              <p
                data-testid="profile-import-error"
                className="text-[11px]"
                style={{ color: 'var(--poe-bad)' }}
              >
                {importError}
              </p>
            ) : null}
            <button
              type="button"
              onClick={handleImportProfile}
              className="inline-flex items-center gap-1 rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/15 px-2.5 py-1 text-[11px] text-[var(--poe-accent-bright)] hover:bg-[var(--poe-accent)]/25"
            >
              <Upload className="h-3 w-3" />
              <span>Import Profile JSON</span>
            </button>
          </div>
        </div>
      ) : null}
    </section>
  );
}
