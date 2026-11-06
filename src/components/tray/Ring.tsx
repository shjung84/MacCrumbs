import type { ReactNode } from "react";
import { arcPath, ringSegments } from "../../lib/chart";

export interface RingProps {
  values: number[];
  colors: string[];
  total: number;
  size?: number;
  stroke?: number;
  children?: ReactNode;
}

export function Ring({ values, colors, total, size = 180, stroke = 22, children }: RingProps) {
  const r = (size - stroke) / 2;
  const c = size / 2;
  const segs = ringSegments(values, total, 2.5);
  return (
    <div className="ring" style={{ width: size, height: size }}>
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden="true">
        <circle cx={c} cy={c} r={r} fill="none" stroke="var(--surface-3)" strokeWidth={stroke} />
        {segs.map((s) => (
          <path
            key={s.index}
            d={arcPath(c, c, r, s.start, s.end)}
            fill="none"
            stroke={colors[s.index % colors.length]}
            strokeWidth={stroke}
            strokeLinecap="butt"
          />
        ))}
      </svg>
      <div className="ring-center">{children}</div>
    </div>
  );
}

export function Legend({ items }: { items: { label: string; value: string; color: string }[] }) {
  return (
    <ul className="legend">
      {items.map((it) => (
        <li key={it.label}>
          <span className="dot" style={{ background: it.color }} />
          <span className="legend-label">{it.label}</span>
          <strong>{it.value}</strong>
        </li>
      ))}
    </ul>
  );
}
