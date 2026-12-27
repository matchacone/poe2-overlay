import { useEffect } from 'react';
import { setOverlayInteractive } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import { CurrencyConverterPopup } from '@/modules/currency-exchange';
import { GearComparePopup } from '@/modules/gear-compare';
import { PriceCheckPopup } from '@/modules/price-check';

export function DemoPreviewStage() {
  const simulatedState = useOverlayStore((s) => s.simulatedState);
  const setSimulatedState = useOverlayStore((s) => s.setSimulatedState);

  useEffect(() => {
    if (simulatedState === 'edit-layout') {
      void setOverlayInteractive(true, false);
    } else if (simulatedState === 'idle') {
      void setOverlayInteractive(false, false);
    }
  }, [simulatedState]);

  useEffect(() => {
    if (simulatedState === 'idle') {
      return;
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setSimulatedState('idle');
        void setOverlayInteractive(false, true);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [simulatedState, setSimulatedState]);

  if (simulatedState === 'idle' || simulatedState === 'edit-layout') {
    return null;
  }

  return (
    <div
      className="pointer-events-none flex flex-1 items-center justify-center p-6"
      data-testid="demo-preview-stage"
    >
      {simulatedState === 'price-check' ? <PriceCheckPopup /> : null}
      {simulatedState === 'currency-exchange' ? <CurrencyConverterPopup /> : null}
      {simulatedState === 'gear-compare' ? <GearComparePopup /> : null}
    </div>
  );
}
