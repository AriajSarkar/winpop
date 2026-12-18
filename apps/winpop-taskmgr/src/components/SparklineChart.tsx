import { memo, useMemo, useState } from "react";

interface SparklineChartProps {
  values: number[];
  secondaryValues?: number[];
  maxVal?: number;
  strokeColor: string;
  fillColor: string;
  borderColor?: string;
  height?: number;
  showGrid?: boolean;
  unitSuffix?: string;
  topLeft?: string;
  topRight?: string;
  bottomLeft?: string;
  bottomRight?: string;
  innerLabel?: string;
  onContextMenu?: (e: React.MouseEvent) => void;
}

const MAX_POINTS = 60;
const CHART_WIDTH = 480;

function calcY(v: number, height: number, safeMax: number): number {
  const clamped = Math.max(0, Math.min(safeMax, Number.isFinite(v) ? v : 0));
  return height - (clamped / safeMax) * (height - 4) - 2;
}

function toPoints(values: number[], width: number, height: number, safeMax: number): string {
  if (values.length === 0) return "";
  const startIdx = Math.max(0, MAX_POINTS - values.length);
  return values
    .map((v, i) => {
      const x = ((startIdx + i) / (MAX_POINTS - 1)) * width;
      return `${x.toFixed(1)},${calcY(v, height, safeMax).toFixed(1)}`;
    })
    .join(" ");
}

export default memo(function SparklineChart({
  values,
  secondaryValues,
  maxVal = 100,
  strokeColor,
  fillColor,
  borderColor,
  height = 220,
  showGrid = true,
  unitSuffix = "%",
  topLeft,
  topRight,
  bottomLeft,
  bottomRight,
  innerLabel,
  onContextMenu,
}: SparklineChartProps) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  const safeMax = maxVal <= 0 ? 100 : maxVal;
  const startIdx = Math.max(0, MAX_POINTS - values.length);

  const { pts, areaPts, secPts } = useMemo(() => {
    const p = toPoints(values, CHART_WIDTH, height, safeMax);
    const firstX = values.length > 0 ? (startIdx / (MAX_POINTS - 1)) * CHART_WIDTH : CHART_WIDTH;
    return {
      pts: p,
      areaPts: p ? `${firstX.toFixed(1)},${height} ${p} ${CHART_WIDTH},${height}` : "",
      secPts: secondaryValues ? toPoints(secondaryValues, CHART_WIDTH, height, safeMax) : "",
    };
  }, [values, secondaryValues, height, safeMax, startIdx]);

  const lastVal = values.length > 0 ? values[values.length - 1] : null;

  const handleMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!showGrid || values.length === 0) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const frac = Math.max(0, Math.min(1, (e.clientX - rect.left) / Math.max(rect.width, 1)));
    const slot = Math.round(frac * (MAX_POINTS - 1));
    const idx = slot - startIdx;
    const next = idx >= 0 && idx < values.length ? idx : null;
    if (next !== hoverIdx) setHoverIdx(next);
  };

  const hoverX = hoverIdx !== null ? ((startIdx + hoverIdx) / (MAX_POINTS - 1)) * CHART_WIDTH : 0;
  const hoverVal = hoverIdx !== null ? values[hoverIdx] : undefined;

  return (
    <div className="flex w-full flex-col" onContextMenu={onContextMenu}>
      {(topLeft || topRight) && (
        <div className="mb-1 flex items-center justify-between text-[11px] text-(--wtm-faint)">
          <span>{topLeft}</span>
          <span className="wtm-num">{topRight}</span>
        </div>
      )}
      <div
        onMouseMove={handleMove}
        onMouseLeave={() => setHoverIdx(null)}
        className="relative w-full overflow-hidden rounded-lg border bg-(--wtm-chart-bg)"
        style={{ borderColor: borderColor ?? "var(--wtm-border)" }}
      >
        <svg
          viewBox={`0 0 ${CHART_WIDTH} ${height}`}
          preserveAspectRatio="none"
          className="block w-full"
          style={{ height }}
        >
          {showGrid && (
            <g stroke="var(--wtm-grid)" strokeWidth="1">
              {[0.25, 0.5, 0.75].map((f) => (
                <line
                  key={`h-${f}`}
                  x1="0"
                  y1={height * f}
                  x2={CHART_WIDTH}
                  y2={height * f}
                  vectorEffect="non-scaling-stroke"
                />
              ))}
              {[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9].map((f) => (
                <line
                  key={`v-${f}`}
                  x1={CHART_WIDTH * f}
                  y1="0"
                  x2={CHART_WIDTH * f}
                  y2={height}
                  vectorEffect="non-scaling-stroke"
                />
              ))}
            </g>
          )}
          {areaPts && <polygon points={areaPts} fill={fillColor} />}
          {pts && (
            <polyline
              fill="none"
              stroke={strokeColor}
              strokeWidth={showGrid ? "1.6" : "1.3"}
              strokeLinejoin="round"
              vectorEffect="non-scaling-stroke"
              points={pts}
            />
          )}
          {secPts && (
            <polyline
              fill="none"
              stroke={strokeColor}
              strokeWidth="1.2"
              strokeDasharray="4 3"
              opacity="0.85"
              vectorEffect="non-scaling-stroke"
              points={secPts}
            />
          )}
          {showGrid && hoverIdx !== null && (
            <line
              x1={hoverX}
              y1="0"
              x2={hoverX}
              y2={height}
              stroke="var(--wtm-muted)"
              strokeOpacity="0.45"
              strokeWidth="1"
              vectorEffect="non-scaling-stroke"
            />
          )}
        </svg>
        {showGrid && lastVal !== null && lastVal !== undefined && (
          <span
            className="pointer-events-none absolute right-0 h-2 w-2 translate-x-1/2 -translate-y-1/2 rounded-full"
            style={{
              top: `${(calcY(lastVal, height, safeMax) / height) * 100}%`,
              backgroundColor: strokeColor,
            }}
          />
        )}
        {innerLabel && (
          <span className="pointer-events-none absolute left-1.5 top-1 text-[10px] text-(--wtm-muted)">
            {innerLabel}
          </span>
        )}
        {showGrid && hoverIdx !== null && hoverVal !== undefined && (
          <div className="pointer-events-none absolute right-2 top-1.5 rounded-md border border-(--wtm-border) bg-(--wtm-surface) px-2 py-0.5 text-[11px] text-(--wtm-ink) shadow-sm">
            <span className="wtm-num font-medium">
              {hoverVal.toFixed(1)}
              {unitSuffix}
            </span>{" "}
            <span className="text-(--wtm-faint)">· {values.length - 1 - hoverIdx}s ago</span>
          </div>
        )}
      </div>
      {(bottomLeft || bottomRight) && (
        <div className="mt-1 flex items-center justify-between text-[11px] text-(--wtm-faint)">
          <span>{bottomLeft}</span>
          <span className="wtm-num">{bottomRight}</span>
        </div>
      )}
    </div>
  );
});
