export const DETAIL_MAX_H = 560;

/** 팝오버 높이. 기본은 요약 높이, 상세가 더 길면 최대 DETAIL_MAX_H 까지 */
export const trayHeight = (summary: number, detail: number | null) =>
  detail === null ? summary : Math.max(summary, Math.min(DETAIL_MAX_H, detail));
