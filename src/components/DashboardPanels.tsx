import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import type { DiskDetail, MemoryDetail } from "../lib/types";
import { DiskPanel } from "./tray/DiskPanel";
import { MemoryPanel } from "./tray/MemoryPanel";

const DISK_MS = 10000;
const MEMORY_MS = 5000;

function usePoll<T>(load: () => Promise<T>, ms: number, refreshKey: unknown) {
  const [data, setData] = useState<T | null>(null);
  const run = useCallback(() => load().then(setData).catch(() => {}), [load]);
  useEffect(() => {
    run();
    const t = setInterval(() => {
      if (document.visibilityState === "visible") run();
    }, ms);
    return () => clearInterval(t);
  }, [run, ms, refreshKey]);
  return [data, run] as const;
}

const Loading = ({ title }: { title: string }) => (
  <div className="dpanel"><h3>{title}</h3><div className="dempty"><span className="spinner lg" /> 불러오는 중…</div></div>
);

export function DashboardPanels({ refreshKey }: { refreshKey: unknown }) {
  const [disk] = usePoll<DiskDetail>(api.diskDetail, DISK_MS, refreshKey);
  const [memory, reloadMemory] = usePoll<MemoryDetail>(api.memoryDetail, MEMORY_MS, refreshKey);

  const quit = async (bundleId: string) => {
    try {
      await api.quitAppBundle(bundleId);
    } finally {
      setTimeout(reloadMemory, 1200);
    }
  };

  return (
    <div className="dash-panels">
      <div className="card dash-panel">{disk ? <DiskPanel data={disk} /> : <Loading title="Macintosh HD" />}</div>
      <div className="card dash-panel">{memory ? <MemoryPanel data={memory} onQuit={quit} /> : <Loading title="메모리" />}</div>
    </div>
  );
}
