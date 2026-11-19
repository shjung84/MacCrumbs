import { useState } from "react";
import { formatBytes } from "../../lib/format";
import type { MemoryDetail } from "../../lib/types";
import { Legend, Ring } from "./Ring";

const COLORS = ["#38bdf8", "#6366f1", "#d6458c"];

export function MemoryPanel({ data, onQuit }: { data: MemoryDetail; onQuit(bundleId: string): void }) {
  const [confirm, setConfirm] = useState<string | null>(null);
  const b = data.breakdown;
  return (
    <div className="dpanel">
      <h3>메모리</h3>
      <div className="dhero">
        <Ring values={[b.active, b.wired, b.compressed]} total={b.total} colors={COLORS}>
          <div className="ring-label">사용 가능</div>
          <div className="ring-value">{formatBytes(b.available)}</div>
          <div className="ring-sub">전체 {formatBytes(b.total)}</div>
        </Ring>
        <Legend
          items={[
            { label: "활성화", value: formatBytes(b.active), color: COLORS[0] },
            { label: "와이어드", value: formatBytes(b.wired), color: COLORS[1] },
            { label: "압축됨", value: formatBytes(b.compressed), color: COLORS[2] },
          ]}
        />
      </div>
      <div className="dgrid">
        <div className="dcard">
          <div className="dcard-head"><span>압력</span><strong className={pressureClass(data.pressure_pct)}>{data.pressure_pct === null ? "—" : `${data.pressure_pct}%`}</strong></div>
          <p>높으면 쓰지 않는 앱을 종료해 메모리 부담을 줄이면 좋음</p>
        </div>
        <div className="dcard">
          <div className="dcard-head"><span>스왑 파일</span><strong>{formatBytes(data.swap_used)}</strong></div>
          <p>메모리가 부족할 때 디스크에 임시로 옮겨 둔 양. 전체 {formatBytes(data.swap_total)}</p>
        </div>
      </div>
      <h4>최대 소비 앱</h4>
      <table className="dtable">
        <tbody>
          {data.top_apps.map((a) => (
            <tr key={a.app_path ?? a.name}>
              <td className="dname">{a.name}</td>
              <td className="dnum">{formatBytes(a.bytes)}</td>
              <td className="dact">
                {a.bundle_id &&
                  (confirm === a.bundle_id ? (
                    <button className="danger small" aria-label={`${a.name} 종료 확인`} onClick={() => { onQuit(a.bundle_id!); setConfirm(null); }}>
                      정말 종료
                    </button>
                  ) : (
                    <button className="ghost small" aria-label={`${a.name} 종료`} onClick={() => setConfirm(a.bundle_id)}>
                      종료
                    </button>
                  ))}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function pressureClass(p: number | null) {
  if (p === null) return "";
  if (p >= 80) return "bad";
  if (p >= 50) return "warn";
  return "good";
}
