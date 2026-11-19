import { formatBytes } from "../../lib/format";
import type { DiskDetail } from "../../lib/types";
import { Legend, Ring } from "./Ring";

const COLORS = ["#2dd4bf", "#f43f5e", "#facc15", "#818cf8", "#e879f9", "#d4d4d8"];
const LABELS = ["동영상", "응용 프로그램", "이미지", "문서", "오디오", "기타"];

export function DiskPanel({ data }: { data: DiskDetail }) {
  const b = data.breakdown;
  const parts = b ? [b.video, b.apps, b.images, b.documents, b.audio, b.other] : [];
  return (
    <div className="dpanel">
      <h3>Macintosh HD</h3>
      <div className="dhero">
        <Ring values={b ? parts : [data.total - data.free]} total={data.total} colors={b ? COLORS : ["var(--accent)"]}>
          <div className="ring-label">사용 가능</div>
          <div className="ring-value accent">{formatBytes(data.free)}</div>
          <div className="ring-sub">전체 {formatBytes(data.total)}</div>
        </Ring>
        {b ? (
          <Legend items={LABELS.map((label, i) => ({ label, value: formatBytes(parts[i]), color: COLORS[i] }))} />
        ) : (
          <div className="dside"><span className="spinner" /> <div className="dside-sub">{data.computing ? "파일 종류 분석 중…" : "분석 대기 중"}</div></div>
        )}
      </div>
      <div className="dgrid">
        <div className="dcard">
          <div className="dcard-head"><span>건강상태</span><strong className={data.smart_ok === false ? "bad" : data.smart_ok ? "good" : ""}>{data.smart_ok == null ? "확인 불가" : data.smart_ok ? "정상" : "이상"}</strong></div>
          <p>{data.smart_ok === false ? "드라이브에 문제가 감지됨. 바로 백업 권장" : "SMART 자가 진단 결과"}</p>
        </div>
        <div className="dcard">
          <div className="dcard-head"><span>온도</span><strong>{data.temperature_c == null ? "—" : `${Math.round(data.temperature_c)}°C`}</strong></div>
          <p>SSD 컨트롤러 온도</p>
        </div>
      </div>
      {data.trash_bytes != null && (
        <div className="dcard wide">
          <div className="dcard-head"><span>휴지통</span><strong>{formatBytes(data.trash_bytes)}</strong></div>
          <div className="bar thin"><span style={{ width: `${Math.min(100, (data.trash_bytes / Math.max(data.total - data.free, 1)) * 100 * 20)}%` }} /></div>
        </div>
      )}
      {b && b.other > 0 && (
        <div className="dcard wide">
          <div className="dcard-head"><span>기타 세부</span><strong>{formatBytes(b.other)}</strong></div>
          {b.other_parts.length === 0 ? (
            <p>{data.computing ? "위치별 분석 중…" : "분석 대기 중"}</p>
          ) : (
            <ul className="other-parts">
              {b.other_parts.map((p) => (
                <li key={p.label}>
                  <div className="other-row"><span>{p.label}</span><strong>{formatBytes(p.bytes)}</strong></div>
                  <div className="bar thin"><span style={{ width: `${(p.bytes / b.other) * 100}%` }} /></div>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      {b && <p className="dnote">홈 폴더와 응용 프로그램 기준. 기타는 종류로 분류 안 되는 나머지</p>}
    </div>
  );
}
