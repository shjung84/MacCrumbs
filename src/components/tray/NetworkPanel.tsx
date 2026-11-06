import { formatBytes } from "../../lib/format";
import { formatRate } from "../../lib/recommend";
import type { NetworkDetail, SpeedResult } from "../../lib/types";
import { Icon } from "../icons";
import { Sparkline } from "./Sparkline";

export interface NetworkPanelProps {
  data: NetworkDetail;
  speed: SpeedResult | null;
  testing: boolean;
  speedError?: string | null;
  onSpeedTest(): void;
}

export function NetworkPanel({ data, speed, testing, speedError, onSpeedTest }: NetworkPanelProps) {
  const w = data.wifi;
  return (
    <div className="dpanel">
      <h3>네트워크</h3>
      <div className="dcard wide">
        <div className="wifi-head">
          <Icon name="wifi" size={26} />
          <div>
            <strong>{w?.ssid ?? "Wi-Fi 연결"}</strong>
            <div className="dside-sub">{w ? `${w.security}${w.phy_mode ? ` · ${w.phy_mode}` : ""}` : "정보 불러오는 중"}</div>
          </div>
        </div>
        {w?.open && <p className="warn-text">개방 Wi-Fi 라서 오가는 데이터가 암호화되지 않음. 민감한 작업은 다른 네트워크에서 하는 게 좋음</p>}
      </div>
      <div className="dgrid">
        <div className="dcard spark-card">
          <div className="dcard-head"><span>다운로드</span><strong>{formatRate(data.down_bps)}</strong></div>
          <div className="dside-sub">누적 {formatBytes(data.rx_total)}</div>
          <Sparkline values={data.history.map((h) => h[1])} color="#818cf8" />
        </div>
        <div className="dcard spark-card">
          <div className="dcard-head"><span>업로드</span><strong>{formatRate(data.up_bps)}</strong></div>
          <div className="dside-sub">누적 {formatBytes(data.tx_total)}</div>
          <Sparkline values={data.history.map((h) => h[0])} color="#f472b6" />
        </div>
      </div>
      <h4>접속 테스트</h4>
      <div className="speed">
        <button className={`speed-btn ${testing ? "testing" : ""}`} onClick={onSpeedTest} disabled={testing}>
          {testing ? "측정 중…" : "속도 테스트"}
        </button>
        <div className="speed-side">
          {speed ? (
            <>
              <div className="speed-row"><span>↓ 다운로드</span><strong>{formatRate(speed.down_bps)}</strong></div>
              <div className="speed-row"><span>↑ 업로드</span><strong>{formatRate(speed.up_bps)}</strong></div>
              {speed.rpm != null && <div className="speed-row"><span>응답성</span><strong>{speed.rpm} RPM</strong></div>}
            </>
          ) : (
            <p className="dside-sub">macOS 내장 측정 도구로 Apple 서버와 약 20초간 통신해 속도를 잼. 누를 때만 실행됨</p>
          )}
          {speedError && <p className="warn-text">{speedError}</p>}
        </div>
      </div>
    </div>
  );
}
