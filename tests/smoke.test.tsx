import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from '@/App';

describe('App smoke test', () => {
  it('renders the overlay status pill without Tauri runtime', () => {
    render(<App />);

    const pill = screen.getByTestId('overlay-status-pill');
    expect(pill).toBeInTheDocument();
    expect(pill).toHaveTextContent('poe2-overlay v0.1.0');
    expect(pill).toHaveTextContent('Demo');
  });
});
