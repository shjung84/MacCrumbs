import { useState } from "react";
import { Icon } from "./icons";

export interface TopBarProps {
  scannedAt: number | null;
  scanning: boolean;
  scanDone: number;
  scanTotal: number;
  autostart: boolean;
  onRescan(): void;
  onToggleAutostart(): void;
  onOpenHistory(): void;
  onOpenFDA(): void;
}

export function formatScanTime(unix: number, now = new Date()): string {
  const d = new Date(unix * 1000);
  const hm = `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  const sameDay = d.toDateString() === now.toDateString();
  return sameDay ? `오늘 ${hm}` : `${d.getMonth() + 1}. ${d.getDate()}. ${hm}`;
}

export function TopBar(p: TopBarProps) {
  const [help, setHelp] = useState(false);
  const [menu, setMenu] = useState(false);
  return (
    <div className="topbar">
      <h1>Mac 정리 현황</h1>
      <span className={`last-scan ${p.scanning ? "scanning" : ""}`} role="status" aria-live="polite">
        <Icon name="refresh" size={15} className={p.scanning ? "spin" : undefined} />
        {p.scanning
          ? `스캔 중 ${Math.min(p.scanDone, p.scanTotal)}/${p.scanTotal}`
          : p.scannedAt
            ? `마지막 스캔: ${formatScanTime(p.scannedAt)}`
            : "아직 스캔 안 함"}
      </span>
      <button className="primary" onClick={p.onRescan} disabled={p.scanning}>
        {p.scanning ? <><span className="spinner on-accent" /> 스캔 중…</> : "다시 스캔"}
      </button>
      <div className="topbar-tools">
        <button className="icon" aria-label="도움말" onClick={() => { setHelp((h) => !h); setMenu(false); }}>
          <Icon name="help" size={20} />
        </button>
        <button className="icon" aria-label="설정" onClick={() => { setMenu((m) => !m); setHelp(false); }}>
          <Icon name="gear" size={20} />
        </button>
      </div>
      {help && (
        <div className="help-pop">
          <strong>등급</strong>
          <p><span className="badge A">A</span> 재생성되는 캐시. 즉시 삭제, 복구 불가</p>
          <p><span className="badge B">B</span> 사용자 데이터일 수 있음. 항목별로 골라 휴지통 이동</p>
          <p><span className="badge C">C</span> 보기 전용. Finder 에서 직접 확인</p>
          <p>스캔은 읽기만 하고, 삭제는 마지막 스캔 결과에 있던 경로만 가능.</p>
        </div>
      )}
      {menu && (
        <div className="tool-menu">
          <label>
            <input type="checkbox" checked={p.autostart} onChange={p.onToggleAutostart} /> 로그인 시 자동 시작
          </label>
          <button className="ghost" onClick={p.onOpenHistory}>삭제 이력 폴더 열기</button>
          <button className="ghost" onClick={p.onOpenFDA}>전체 디스크 접근 권한 설정</button>
        </div>
      )}
    </div>
  );
}
