export interface RingSegment {
  index: number;
  start: number;
  end: number;
}

/// 값 비율대로 0~360도 구간. 0 은 건너뜀, 각 구간 끝에서 gap 만큼 뺌
export function ringSegments(values: number[], total: number, gapDeg = 3): RingSegment[] {
  if (total <= 0) return [];
  const out: RingSegment[] = [];
  let at = 0;
  values.forEach((v, index) => {
    if (v <= 0) return;
    const arc = (Math.min(v, total) / total) * 360;
    out.push({ index, start: at, end: at + Math.max(arc - gapDeg, 0.5) });
    at += arc;
  });
  return out;
}

/// 극좌표 원호 path. 각도 0 = 12시, 시계 방향
export function arcPath(cx: number, cy: number, r: number, start: number, end: number): string {
  const rad = (d: number) => ((d - 90) * Math.PI) / 180;
  const p = (d: number) => `${(cx + r * Math.cos(rad(d))).toFixed(2)},${(cy + r * Math.sin(rad(d))).toFixed(2)}`;
  const large = end - start > 180 ? 1 : 0;
  return `M${p(start)} A${r},${r} 0 ${large} 1 ${p(Math.min(end, start + 359.99))}`;
}

const r1 = (n: number) => Math.round(n * 10) / 10;

/// 최소~최대 범위로 정규화한 꺾은선 path. 변화가 없으면 바닥선
export function sparkPath(values: number[], w: number, h: number): string {
  if (values.length === 0) return "";
  const min = Math.min(...values);
  const max = Math.max(...values);
  const range = max - min;
  const step = values.length > 1 ? w / (values.length - 1) : 0;
  return values
    .map((v, i) => {
      const y = range === 0 ? h : h - ((v - min) / range) * h;
      return `${i === 0 ? "M" : "L"}${r1(i * step)},${r1(y)}`;
    })
    .join(" ");
}

export function formatMinutes(min: number): string {
  const h = Math.floor(min / 60);
  const m = min % 60;
  return h > 0 ? `${h}시간 ${m}분` : `${m}분`;
}
