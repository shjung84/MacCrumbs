import { formatMinutes } from "../../lib/chart";
import { chargingLabel } from "../../lib/format";
import type { BatteryDetail } from "../../lib/types";
import { Ring } from "./Ring";

const STATE: Record<string, string> = { discharging: "방전 중", charged: "충전 완료", unknown: "상태 확인 불가" };

export function BatteryPanel({ data }: { data: BatteryDetail }) {
  const s = data.status;
  const h = data.health;
  if (!s && !h) {
    return (
      <div className="dpanel">
        <h3>배터리</h3>
        <div className="dempty">이 Mac 에는 배터리가 없음</div>
      </div>
    );
  }
  const pct = s?.percent ?? 0;
  const remain =
    s?.remaining_min != null
      ? s.state === "charging"
        ? `완전 충전까지 ${formatMinutes(s.remaining_min)} 남음`
        : `완전 방전까지 ${formatMinutes(s.remaining_min)} 남음`
      : "남은 시간 계산 중";
  const title = s?.state === "charging" ? chargingLabel(data.charge_watts) : STATE[s?.state ?? "unknown"];
  return (
    <div className="dpanel">
      <h3>배터리</h3>
      <div className="dhero">
        <Ring values={[pct]} total={100} colors={[pct <= 20 ? "#ef4444" : "#2dd4bf"]}>
          <div className="ring-value big">{pct}<small>%</small></div>
        </Ring>
        <div className="dside">
          <div className="dside-title">{title}</div>
          <div className="dside-sub">{remain}</div>
          {h && (
            <>
              <div className="dside-title num">{h.cycle_count} / {h.design_cycles}</div>
              <div className="dside-sub">충전 사이클</div>
            </>
          )}
        </div>
      </div>
      {h && (
        <div className="dgrid">
          <div className="dcard">
            <div className="dcard-head"><span>건강상태</span><strong className={h.health_pct >= 80 ? "good" : "warn"}>{h.health_pct}%</strong></div>
            <p>{h.health_pct >= 80 ? "배터리 상태가 양호함" : "용량이 많이 줄었음. 서비스 점검 권장"}</p>
          </div>
          <div className="dcard">
            <div className="dcard-head"><span>온도</span><strong>{h.temperature_c == null ? "—" : `${Math.round(h.temperature_c)}°C`}</strong></div>
            <p>{h.temperature_c == null ? "온도 정보 없음" : h.temperature_c >= 40 ? "평소보다 뜨거움" : "정상 작동 범위"}</p>
          </div>
        </div>
      )}
    </div>
  );
}
