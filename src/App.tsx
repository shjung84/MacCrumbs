import { useCallback, useEffect, useMemo, useReducer, useState } from "react";
import { api } from "./lib/api";
import { isCategoryChecked, selectionReducer, toSelections, totals } from "./lib/selection";
import type { CleanResult, DiskUsage, ScanProgress, ScanResult } from "./lib/types";
import { BottomBar } from "./components/BottomBar";
import { CategoryCard } from "./components/CategoryCard";
import { ConfirmModal } from "./components/ConfirmModal";
import { Header } from "./components/Header";
import { ResultView } from "./components/ResultView";

type Progress = Record<string, ScanProgress["status"]>;
interface Outcome {
  clean: CleanResult;
  before: DiskUsage;
  after: DiskUsage;
}

export default function App() {
  const [scan, setScan] = useState<ScanResult | null>(null);
  const [progress, setProgress] = useState<Progress>({});
  const [scanning, setScanning] = useState(false);
  const [selection, dispatch] = useReducer(selectionReducer, {});
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const [modal, setModal] = useState(false);
  const [cleaning, setCleaning] = useState<string | null>(null);
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const [disk, setDisk] = useState<DiskUsage | null>(null);
  const [error, setError] = useState<string | null>(null);

  const categories = scan?.categories ?? [];

  const refreshDisk = useCallback(() => api.diskUsage().then(setDisk).catch(() => {}), []);

  const runScan = useCallback(async () => {
    setScanning(true);
    setError(null);
    try {
      const r = await api.scanAll();
      setScan(r);
      dispatch({ type: "reconcile", categories: r.categories });
    } catch (e) {
      setError(String(e));
    } finally {
      setScanning(false);
      refreshDisk();
    }
  }, [refreshDisk]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    api.onScanProgress((p) => setProgress((s) => ({ ...s, [p.category]: p.status }))).then((u) => (unlisten = u));
    refreshDisk();
    runScan();
    return () => unlisten?.();
  }, [runScan, refreshDisk]);

  const sums = useMemo(() => totals(selection, categories), [selection, categories]);
  const gradeABytes = useMemo(
    () => categories.filter((c) => c.grade === "A").reduce((s, c) => s + c.total_bytes, 0),
    [categories],
  );

  const toggleExpand = (id: string) =>
    setExpanded((s) => {
      const n = new Set(s);
      n.has(id) ? n.delete(id) : n.add(id);
      return n;
    });

  const doClean = async () => {
    setModal(false);
    setCleaning("정리 준비 중…");
    const before = await api.diskUsage();
    const un = await api.onCleanProgress((p) => setCleaning(`정리 중 ${p.done}/${p.total}`));
    try {
      const clean = await api.clean(toSelections(selection));
      const after = await api.diskUsage();
      setOutcome({ clean, before, after });
      dispatch({ type: "clear" });
      setDisk(after);
    } catch (e) {
      setError(String(e));
    } finally {
      un();
      setCleaning(null);
      runScan();
    }
  };

  if (outcome) {
    return (
      <div className="app">
        <Header disk={disk} scanning={scanning} gradeABytes={0} onRescan={() => {}} onSelectAllA={() => {}} />
        <ResultView
          result={outcome.clean}
          before={outcome.before}
          after={outcome.after}
          onOpenHistory={() => api.openHistoryFolder()}
          onClose={() => setOutcome(null)}
        />
      </div>
    );
  }

  return (
    <div className="app">
      <Header
        disk={disk}
        scanning={scanning}
        gradeABytes={gradeABytes}
        onRescan={runScan}
        onSelectAllA={() => dispatch({ type: "selectAllGradeA", categories })}
      />
      {error && <div className="empty">{error}</div>}
      <main className="grid">
        {categories.map((c) => (
          <CategoryCard
            key={c.id}
            category={c}
            progress={scanning ? (progress[c.id] ?? "running") : (progress[c.id] ?? "done")}
            checked={isCategoryChecked(selection, c)}
            expanded={expanded.has(c.id)}
            selected={selection[c.id] ?? new Set()}
            onToggle={() => dispatch({ type: "toggleCategory", category: c })}
            onExpand={() => toggleExpand(c.id)}
            onToggleItem={(path) => dispatch({ type: "toggleItem", category: c, path })}
            onReveal={(path) => api.revealInFinder(path)}
            onOpenFDA={() => api.openFullDiskAccessSettings()}
          />
        ))}
        {scanning && categories.length === 0 && <div className="empty">스캔 중…</div>}
      </main>
      <BottomBar
        count={sums.count}
        bytes={sums.bytes}
        disabled={scanning || cleaning !== null}
        busyText={cleaning ?? undefined}
        onClean={() => setModal(true)}
      />
      <ConfirmModal
        open={modal}
        count={sums.count}
        rmBytes={sums.rm}
        trashBytes={sums.trash}
        onCancel={() => setModal(false)}
        onConfirm={doClean}
      />
    </div>
  );
}
