import { formatBytes } from "./format";

export interface Recommendation {
  id: "trash" | "gradeA" | "permission";
  title: string;
  action: string;
}

export function recommend(
  s: { trash_bytes: number; a_bytes: number; permission_denied: number },
  threshold = 1 << 30,
): Recommendation[] {
  const out: Recommendation[] = [];
  if (s.trash_bytes >= threshold) {
    out.push({ id: "trash", title: `휴지통이 ${formatBytes(s.trash_bytes)} 쌓였음`, action: "휴지통 비우기" });
  }
  const cache = s.a_bytes - s.trash_bytes;
  if (cache >= threshold) {
    out.push({ id: "gradeA", title: `정리 가능한 캐시 ${formatBytes(cache)}`, action: "지금 정리" });
  }
  if (s.permission_denied > 0) {
    out.push({ id: "permission", title: `권한 없어 못 본 폴더 ${s.permission_denied} 개`, action: "권한 설정" });
  }
  return out;
}

export function formatRate(bps: number): string {
  if (bps < 1024) return `${Math.round(bps)} B/s`;
  if (bps < 1024 * 1024) return `${(bps / 1024).toFixed(1)} KB/s`;
  return `${(bps / 1024 / 1024).toFixed(1)} MB/s`;
}
