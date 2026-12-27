interface SparklineProps {
  data: number[];
  changePct: number;
  width?: number;
  height?: number;
  className?: string;
}

export function Sparkline({
  data,
  changePct,
  width = 72,
  height = 22,
  className = '',
}: SparklineProps) {
  const valid = data.filter((v) => Number.isFinite(v));
  const color = changePct >= 0 ? 'var(--poe-good)' : 'var(--poe-bad)';

  if (valid.length === 0) {
    return (
      <svg
        width={width}
        height={height}
        viewBox={`0 0 ${width} ${height}`}
        aria-hidden="true"
        className={className}
      >
        <line
          x1={2}
          y1={height / 2}
          x2={width - 2}
          y2={height / 2}
          stroke="var(--poe-border)"
          strokeWidth={1.5}
          strokeDasharray="2 2"
        />
      </svg>
    );
  }

  const pointsSource = valid.length === 1 ? [valid[0], valid[0]] : valid;
  const min = Math.min(...pointsSource);
  const max = Math.max(...pointsSource);
  const span = max - min;
  const padX = 2;
  const padY = 3;
  const usableW = Math.max(1, width - padX * 2);
  const usableH = Math.max(1, height - padY * 2);

  const coords = pointsSource.map((value, index) => {
    const x = padX + (index / (pointsSource.length - 1)) * usableW;
    const y = span === 0 ? height / 2 : padY + usableH - ((value - min) / span) * usableH;
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  });

  const polyline = coords.join(' ');
  const areaPath = `M ${padX},${height - padY} L ${coords.join(' L ')} L ${width - padX},${height - padY} Z`;

  return (
    <svg
      width={width}
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      aria-hidden="true"
      data-testid="sparkline-svg"
      className={className}
    >
      <path d={areaPath} fill={color} fillOpacity={0.14} />
      <polyline
        fill="none"
        stroke={color}
        strokeWidth={1.5}
        strokeLinecap="round"
        strokeLinejoin="round"
        points={polyline}
      />
    </svg>
  );
}
