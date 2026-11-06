import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/api";
import type { BatteryDetail, DiskDetail, MemoryDetail, NetworkDetail, SpeedResult } from "../../lib/types";
import { BatteryPanel } from "./BatteryPanel";
import { DiskPanel } from "./DiskPanel";
import { MemoryPanel } from "./MemoryPanel";
import { NetworkPanel } from "./NetworkPanel";

export type DetailKind = "disk" | "memory" | "battery" | "network";

const INTERVAL: Record<DetailKind, number> = { disk: 5000, memory: 3000, battery: 10000, network: 2000 };

type Data = { disk?: DiskDetail; memory?: MemoryDetail; battery?: BatteryDetail; network?: NetworkDetail };

export function DetailPane({ kind }: { kind: DetailKind }) {
  const [data, setData] = useState<Data>({});
  const [speed, setSpeed] = useState<SpeedResult | null>(null);
  const [testing, setTesting] = useState(false);
  const [speedError, setSpeedError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const next =
        kind === "disk" ? { disk: await api.diskDetail() }
        : kind === "memory" ? { memory: await api.memoryDetail() }
        : kind === "battery" ? { battery: await api.batteryDetail() }
        : { network: await api.networkDetail() };
      setData((d) => ({ ...d, ...next }));
    } catch {
      /* 다음 주기에 재시도 */
    }
  }, [kind]);

  useEffect(() => {
    load();
    const t = setInterval(() => {
      if (document.visibilityState === "visible") load();
    }, INTERVAL[kind]);
    return () => clearInterval(t);
  }, [kind, load]);

  const runSpeed = async () => {
    setTesting(true);
    setSpeedError(null);
    try {
      setSpeed(await api.speedTest());
    } catch (e) {
      setSpeedError(String(e));
    } finally {
      setTesting(false);
    }
  };

  const quit = async (bundleId: string) => {
    try {
      await api.quitAppBundle(bundleId);
    } finally {
      setTimeout(load, 1200);
    }
  };

  const body =
    kind === "disk" && data.disk ? <DiskPanel data={data.disk} />
    : kind === "memory" && data.memory ? <MemoryPanel data={data.memory} onQuit={quit} />
    : kind === "battery" && data.battery ? <BatteryPanel data={data.battery} />
    : kind === "network" && data.network ? <NetworkPanel data={data.network} speed={speed} testing={testing} speedError={speedError} onSpeedTest={runSpeed} />
    : <div className="dpanel"><div className="dempty"><span className="spinner lg" /> 불러오는 중…</div></div>;

  return <section className="tray-detail" aria-label="상세">{body}</section>;
}
