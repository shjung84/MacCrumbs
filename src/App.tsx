import { useCallback, useEffect, useMemo, useReducer, useState } from "react";
import { api } from "./lib/api";
import { isAllSelected, isCategoryChecked, selectionReducer, toSelections, totals } from "./lib/selection";
import type { CleanResult, DiskUsage, ScanProgress, ScanResult, SystemStats } from "./lib/types";
import { ActionBar } from "./components/ActionBar";
import { AppsView } from "./components/AppsView";
import { BusyOverlay, type BusyPhase } from "./components/BusyOverlay";
import { CategoryDetail } from "./components/CategoryDetail";
import { CategoryGrid } from "./components/CategoryGrid";
import type { SortKey } from "./components/CategoryList";
import { ConfirmModal } from "./components/ConfirmModal";
import { DashboardPanels } from "./components/DashboardPanels";
import { ResultView } from "./components/ResultView";
import { Sidebar } from "./components/Sidebar";
import { SummaryCards } from "./components/SummaryCards";
import { TopBar } from "./components/TopBar";

type Progress = Record<string, ScanProgress["status"]>;
const SCAN_TOTAL = 13;
const STATS_INTERVAL_MS = 5000;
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
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [view, setView] = useState<"dashboard" | "apps">("dashboard");
  const [sort, setSort] = useState<SortKey>("size");
  const [modal, setModal] = useState(false);
  const [busy, setBusy] = useState<{ phase: BusyPhase; done: number; total: number; bytes: number } | null>(null);
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const [disk, setDisk] = useState<DiskUsage | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [autostart, setAutostart] = useState(false);
  const [stats, setStats] = useState<SystemStats | null>(null);

  const categories = scan?.categories ?? [];

  const refreshDisk = useCallback(() => api.diskUsage().then(setDisk).catch(() => {}), []);

  const runScan = useCallback(async () => {
    setScanning(true);
    setProgress({});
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
    let cancelled = false;
    api.onScanProgress((p) => setProgress((s) => ({ ...s, [p.category]: p.status }))).then((u) => {
      if (cancelled) u();
      else unlisten = u;
    });
    api.autostartGet().then(setAutostart).catch(() => {});
    refreshDisk();
    runScan();
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [runScan, refreshDisk]);

  useEffect(() => {
    const tick = () => api.systemStats().then(setStats).catch(() => {});
    tick();
    const id = window.setInterval(tick, STATS_INTERVAL_MS);
    return () => window.clearInterval(id);
  }, []);

  const sums = useMemo(() => totals(selection, categories), [selection, categories]);
  const cleanable = useMemo(() => {
    const cs = categories.filter((c) => c.grade !== "C");
    return {
      bytes: cs.reduce((s, c) => s + c.total_bytes, 0),
      categoryCount: cs.filter((c) => c.items.length > 0).length,
      fileCount: cs.reduce((s, c) => s + c.items.length, 0),
    };
  }, [categories]);

  const selectedCategory = categories.find((c) => c.id === selectedId) ?? null;

  const doClean = async () => {
    setModal(false);
    setError(null);
    const total = sums.count;
    setBusy({ phase: "preparing", done: 0, total, bytes: 0 });
    const before = await api.diskUsage();
    const un = await api.onCleanProgress((p) =>
      setBusy({ phase: "cleaning", done: p.done, total: p.total, bytes: p.bytes_freed }),
    );
    let result: Outcome | null = null;
    try {
      setBusy((b) => (b && b.phase === "preparing" ? { ...b, phase: "cleaning" } : b));
      const clean = await api.clean(toSelections(selection));
      dispatch({ type: "clear" });
      setBusy((b) => ({ phase: "rescanning", done: b?.done ?? total, total, bytes: clean.freed_bytes }));
      const after = await api.diskUsage();
      result = { clean, before, after };
      setDisk(after);
    } catch (e) {
      setError(String(e));
    } finally {
      un();
    }
    await runScan();
    setBusy(null);
    if (result) setOutcome(result);
  };

  const toggleAutostart = async () => {
    try {
      await api.autostartSet(!autostart);
      setAutostart(!autostart);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div className="layout">
      <Sidebar
        categories={categories}
        scanning={scanning}
        selectedId={outcome ? null : selectedId}
        appsActive={view === "apps"}
        onHome={() => { setSelectedId(null); setOutcome(null); setView("dashboard"); }}
        onSelect={(id) => { setSelectedId(id); setOutcome(null); setView("dashboard"); }}
        onApps={() => { setOutcome(null); setView("apps"); }}
      />
      <div className="main">
        <TopBar
          scannedAt={scan?.scanned_at ?? null}
          scanning={scanning || busy !== null}
          scanDone={Object.values(progress).filter((v) => v === "done").length}
          scanTotal={SCAN_TOTAL}
          autostart={autostart}
          onRescan={runScan}
          onToggleAutostart={toggleAutostart}
          onOpenHistory={() => api.openHistoryFolder()}
          onOpenFDA={() => api.openFullDiskAccessSettings()}
        />
        {view === "apps" ? (
          <div className="main-scroll">
            <AppsView onShowLeftovers={() => { setView("dashboard"); setSelectedId("app_leftovers"); }} />
          </div>
        ) : outcome ? (
          <div className="main-scroll">
            <ResultView
              result={outcome.clean}
              before={outcome.before}
              after={outcome.after}
              onOpenHistory={() => api.openHistoryFolder()}
              onClose={() => setOutcome(null)}
            />
          </div>
        ) : selectedCategory ? (
          <div className="main-scroll">
            {error && <div className="error-banner">{error}</div>}
            <CategoryDetail
              category={selectedCategory}
              loading={scanning && progress[selectedCategory.id] !== "done"}
              checked={isCategoryChecked(selection, selectedCategory)}
              selected={selection[selectedCategory.id] ?? new Set()}
              onToggleCategory={() => dispatch({ type: "toggleCategory", category: selectedCategory })}
              onToggleItem={(path) => dispatch({ type: "toggleItem", category: selectedCategory, path })}
              onReveal={(path) => api.revealInFinder(path)}
              onOpenFDA={() => api.openFullDiskAccessSettings()}
              onBack={() => setSelectedId(null)}
            />
          </div>
        ) : (
          <div className="main-scroll">
            {error && <div className="error-banner">{error}</div>}
            <SummaryCards
              cleanableBytes={cleanable.bytes}
              categoryCount={cleanable.categoryCount}
              fileCount={cleanable.fileCount}
              scanning={scanning || busy !== null}
              stats={stats}
            />
            <DashboardPanels refreshKey={disk} />
            <CategoryGrid
              categories={categories}
              progress={progress}
              scanning={scanning}
              checked={(c) => isCategoryChecked(selection, c)}
              allSelected={isAllSelected(selection, categories)}
              sort={sort}
              onSort={setSort}
              onToggleAll={() =>
                dispatch(isAllSelected(selection, categories) ? { type: "clear" } : { type: "selectAll", categories })
              }
              onToggle={(c) => dispatch({ type: "toggleCategory", category: c })}
              onSelect={setSelectedId}
            />
          </div>
        )}
        {view !== "apps" && !outcome && (
          <ActionBar
            count={sums.count}
            rmBytes={sums.rm}
            trashBytes={sums.trash}
            disabled={scanning || busy !== null}
            onClear={() => dispatch({ type: "clear" })}
            onClean={() => setModal(true)}
          />
        )}
        {busy && <BusyOverlay phase={busy.phase} done={busy.done} total={busy.total} bytes={busy.bytes} />}
      </div>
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
