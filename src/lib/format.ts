const UNITS = ["B", "KB", "MB", "GB", "TB"];

// 1024 기반, 소수 1자리. B 단위는 정수
export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  let v = n;
  let i = 0;
  while (v >= 1024 && i < UNITS.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(1)} ${UNITS[i]}`;
}
