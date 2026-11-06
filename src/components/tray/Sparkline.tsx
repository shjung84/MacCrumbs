import { sparkPath } from "../../lib/chart";

export function Sparkline({ values, color, width = 170, height = 46 }: { values: number[]; color: string; width?: number; height?: number }) {
  const d = sparkPath(values, width, height - 4);
  return (
    <svg className="spark" width="100%" height={height} viewBox={`0 -2 ${width} ${height}`} preserveAspectRatio="none" aria-hidden="true">
      {d && <path d={d} fill="none" stroke={color} strokeWidth={1.6} vectorEffect="non-scaling-stroke" />}
    </svg>
  );
}
