import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "../lib/api";
import { filterApps, filterCounts, isUnused, sameFilter, sortApps, vendorGroups, type AppFilter, type AppSort } from "../lib/appsFilter";
import { formatBytes } from "../lib/format";
import type { AppInfo, RelatedFile, UninstallResult } from "../lib/types";
import { BusyOverlay } from "./BusyOverlay";
import { Icon } from "./icons";

const shortPath = (p: string) => p.replace(/^\/Users\/[^/]+/, "~");
const fmtDate = (unix: number | null) => {
  if (unix === null) return "기록 없음";
  const d = new Date(unix * 1000);
  return `${d.getFullYear()}. ${d.getMonth() + 1}. ${d.getDate()}.`;
};

interface Outcome {
  removed: AppInfo[];
  bytes: number;
  admin: AppInfo[];
  running: AppInfo[];
  failedFiles: number;
}

export function AppsView({ onShowLeftovers, preset }: { onShowLeftovers(): void; preset?: "unused" }) {
  const [apps, setApps] = useState<AppInfo[]>([]);
  const [loading, setLoading] = useState<{ done: number; total: number } | null>({ done: 0, total: 0 });
  const [filter, setFilter] = useState<AppFilter>(preset === "unused" ? { kind: "unused" } : { kind: "all" });
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<AppSort>(preset === "unused" ? "last_used" : "name");
  const [checked, setChecked] = useState<Set<string>>(new Set());
  const [openPath, setOpenPath] = useState<string | null>(null);
  const [related, setRelated] = useState<Record<string, RelatedFile[]>>({});
  const [chosen, setChosen] = useState<Record<string, Set<string>>>({});
  const [confirm, setConfirm] = useState(false);
  const [busy, setBusy] = useState<{ done: number; total: number; bytes: number } | null>(null);
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const now = Math.floor(Date.now() / 1000);

  const load = useCallback(async (refresh = false) => {
    const r = await api.appsList(refresh);
    setApps(r.apps);
    setLoading(r.computing ? { done: r.done, total: r.total } : null);
    return r.computing;
  }, []);

  useEffect(() => {
    let timer: ReturnType<typeof setInterval> | undefined;
    let un: (() => void) | undefined;
    api.onAppsProgress((done, total) => setLoading({ done, total })).then((u) => (un = u));
    load().then((computing) => {
      if (computing) timer = setInterval(async () => { if (!(await load())) clearInterval(timer); }, 1500);
    });
    return () => { if (timer) clearInterval(timer); un?.(); };
  }, [load]);

  const ensureRelated = useCallback(async (path: string) => {
    if (related[path]) return related[path];
    const files = await api.appRelated(path);
    setRelated((r) => ({ ...r, [path]: files }));
    setChosen((c) => (c[path] ? c : { ...c, [path]: new Set(files.filter((f) => !f.system).map((f) => f.path)) }));
    return files;
  }, [related]);

  const open = async (path: string) => {
    setOpenPath(path);
    await ensureRelated(path);
  };

  const counts = useMemo(() => filterCounts(apps, now), [apps, now]);
  const vendors = useMemo(() => vendorGroups(apps), [apps]);
  const rows = useMemo(() => sortApps(filterApps(apps, filter, query, now), sort), [apps, filter, query, sort, now]);
  const openApp = apps.find((a) => a.path === openPath) ?? null;
  const selectedApps = apps.filter((a) => checked.has(a.path));
  const selectedBytes = selectedApps.reduce((s, a) => s + a.bytes, 0);

  const toggle = (path: string) =>
    setChecked((c) => {
      const n = new Set(c);
      n.has(path) ? n.delete(path) : n.add(path);
      return n;
    });

  const toggleFile = (app: string, file: string) =>
    setChosen((c) => {
      const n = new Set(c[app] ?? []);
      n.has(file) ? n.delete(file) : n.add(file);
      return { ...c, [app]: n };
    });

  const runUninstall = async () => {
    setConfirm(false);
    const targets = selectedApps;
    const out: Outcome = { removed: [], bytes: 0, admin: [], running: [], failedFiles: 0 };
    setBusy({ done: 0, total: targets.length, bytes: 0 });
    for (let i = 0; i < targets.length; i++) {
      const a = targets[i];
      try {
        const files = await ensureRelated(a.path);
        const pick = chosen[a.path] ?? new Set(files.filter((f) => !f.system).map((f) => f.path));
        const r: UninstallResult = await api.uninstallApp(a.path, files.filter((f) => pick.has(f.path)).map((f) => f.path));
        out.bytes += r.trashed_bytes;
        if (r.app_removed) out.removed.push(a);
        else if (r.still_running) out.running.push(a);
        else if (r.needs_admin) out.admin.push(a);
        out.failedFiles += r.failed.filter((f) => f.path !== a.path).length;
      } catch {
        out.failedFiles += 1;
      }
      setBusy({ done: i + 1, total: targets.length, bytes: out.bytes });
    }
    setBusy(null);
    setChecked(new Set());
    setOpenPath(null);
    setOutcome(out);
    await load();
  };

  const finderRemove = async (a: AppInfo) => {
    try {
      await api.uninstallAppWithFinder(a.path);
      setOutcome((o) => (o ? { ...o, admin: o.admin.filter((x) => x.path !== a.path), removed: [...o.removed, a], bytes: o.bytes + a.bytes } : o));
      await load();
    } catch {
      /* 사용자가 암호 창을 취소한 경우 그대로 둠 */
    }
  };

  const FilterBtn = ({ f, label, count }: { f: AppFilter; label: string; count?: number }) => (
    <button className={`afilter ${sameFilter(filter, f) ? "on" : ""}`} onClick={() => setFilter(f)}>
      <span>{label}</span>
      {count !== undefined && <span className="count">{count}</span>}
    </button>
  );

  return (
    <div className="apps">
      <nav className="apps-filters" aria-label="앱 필터">
        <FilterBtn f={{ kind: "all" }} label="모든 응용 프로그램" count={counts.all} />
        <FilterBtn f={{ kind: "unused" }} label="사용 안 함" count={counts.unused} />
        <button className="afilter" onClick={onShowLeftovers}><span>불필요한 파일</span><Icon name="chevron" size={14} /></button>
        <FilterBtn f={{ kind: "review" }} label="확인 필요" count={counts.review} />
        <div className="afilter-section">스토어</div>
        <FilterBtn f={{ kind: "store" }} label="App Store" count={counts.store} />
        <FilterBtn f={{ kind: "other" }} label="기타" count={counts.other} />
        <div className="afilter-section">제작사</div>
        {vendors.map((v) => (
          <FilterBtn key={v.vendor ?? "_other"} f={{ kind: "vendor", vendor: v.vendor }} label={v.vendor ?? "기타"} count={v.count} />
        ))}
      </nav>

      <section className="card apps-list">
        <div className="apps-head">
          <input className="apps-search" placeholder="검색" value={query} onChange={(e) => setQuery(e.target.value)} aria-label="앱 검색" />
          <select value={sort} onChange={(e) => setSort(e.target.value as AppSort)} aria-label="정렬">
            <option value="name">이름순</option>
            <option value="size">크기순</option>
            <option value="last_used">오래 안 쓴 순</option>
          </select>
          <button className="primary" disabled={checked.size === 0 || busy !== null} onClick={() => setConfirm(true)}>
            제거 ({checked.size})
          </button>
        </div>
        {loading && apps.length === 0 ? (
          <div className="detail-loading" role="status">
            <span className="spinner lg" />
            <span>앱 분석 중 {loading.total > 0 ? `${loading.done}/${loading.total}` : "…"}</span>
          </div>
        ) : (
          <ul className="apps-rows">
            {rows.map((a) => (
              <li key={a.path} className={`app-row ${openPath === a.path ? "selected" : ""}`}>
                <input type="checkbox" aria-label={`${a.name} 선택`} checked={checked.has(a.path)} onChange={() => toggle(a.path)} />
                <button className="app-open" onClick={() => open(a.path)}>
                  {a.icon ? <img src={a.icon} alt="" width={32} height={32} /> : <span className="app-icon-ph"><Icon name="box" size={20} /></span>}
                  <span className="app-title">
                    <span className="app-name">{a.name}</span>
                    <span className="app-badges">
                      {a.members.length > 0 && <span className="tag">묶음 · 앱 {a.members.length}개</span>}
                      {a.app_store && <span className="tag">App Store</span>}
                      {a.needs_admin && <span className="tag warn">관리자</span>}
                      {a.sign !== "signed" && <span className="tag warn">서명 없음</span>}
                      {a.running && <span className="tag on">실행 중</span>}
                    </span>
                  </span>
                  <span className={`app-used ${isUnused(a, now) ? "old" : ""}`}>{fmtDate(a.last_used)}</span>
                  <span className="app-size">{formatBytes(a.bytes)}</span>
                  <Icon name="chevron" size={16} />
                </button>
              </li>
            ))}
            {rows.length === 0 && <li className="empty">해당하는 앱 없음</li>}
          </ul>
        )}
      </section>

      <section className="card apps-detail" aria-label="앱 상세">
        {openApp ? (
          <>
            <div className="adetail-head">
              {openApp.icon ? <img src={openApp.icon} alt="" width={56} height={56} /> : <span className="app-icon-ph lg"><Icon name="box" size={30} /></span>}
              <div>
                <h2>{openApp.name}</h2>
                <div className="meta">{[openApp.version && `버전 ${openApp.version}`, openApp.vendor].filter(Boolean).join(" · ")}</div>
                <div className="meta">마지막 사용 {fmtDate(openApp.last_used)} · {openApp.members.length > 0 ? "폴더" : "앱"} {formatBytes(openApp.bytes)}</div>
              </div>
            </div>
            {openApp.members.length > 0 && (
              <div className="suite-box">
                <p className="suite-note">
                  같이 설치된 앱 묶음이라 하나씩 지우면 안 됨. {openApp.uninstaller ? "언인스톨러로 지우는 게 가장 깔끔함" : "제거하면 폴더째 휴지통으로 이동"}
                </p>
                <div className="suite-path" title={openApp.path}>{shortPath(openApp.path)}</div>
                <ul className="suite-members">
                  {openApp.members.map((m) => (
                    <li key={m.path} title={m.path}>
                      <span>{m.name}</span>
                      <span className="suite-rel">{m.path.slice(openApp.path.length + 1)}</span>
                    </li>
                  ))}
                </ul>
                {openApp.uninstaller && (
                  <button className="primary" onClick={() => api.runUninstaller(openApp.path).catch(() => {})}>
                    언인스톨러 실행
                  </button>
                )}
              </div>
            )}
            {openApp.needs_admin && <p className="warn-text adetail-note">이 앱은 관리자 소유라 제거할 때 Finder 를 통해 암호를 물을 수 있음</p>}
            <h4>관련 파일</h4>
            {!related[openApp.path] ? (
              <div className="detail-loading" role="status"><span className="spinner" /> 찾는 중…</div>
            ) : related[openApp.path].length === 0 ? (
              <div className="empty">관련 파일 없음</div>
            ) : (
              <ul className="rel-list">
                {related[openApp.path].map((f) => (
                  <li key={f.path} className={f.system ? "sys" : ""}>
                    <input
                      type="checkbox"
                      aria-label={`${f.path} 선택`}
                      disabled={f.system}
                      checked={!f.system && (chosen[openApp.path]?.has(f.path) ?? false)}
                      onChange={() => toggleFile(openApp.path, f.path)}
                    />
                    <span className="rel-path" title={f.path}>{shortPath(f.path)}</span>
                    <span className="rel-size">{f.system ? "관리자 권한 필요 · 직접 삭제" : formatBytes(f.bytes)}</span>
                  </li>
                ))}
              </ul>
            )}
          </>
        ) : (
          <div className="detail-empty">
            <span className="empty-art"><Icon name="box" size={42} /></span>
            <strong>앱을 선택하면 관련 파일이 표시됨</strong>
            <span>체크한 앱은 관련 파일과 함께 휴지통으로 이동</span>
          </div>
        )}
      </section>

      {confirm && (
        <div className="overlay" onClick={() => setConfirm(false)}>
          <div className="modal" role="dialog" aria-modal="true" onClick={(e) => e.stopPropagation()}>
            <h2>{selectedApps.length}개 앱을 제거할까?</h2>
            <div className="row"><span>앱 용량</span><strong>{formatBytes(selectedBytes)}</strong></div>
            <div className="row"><span>방식</span><strong>앱과 관련 파일을 휴지통으로 이동</strong></div>
            {selectedApps.some((a) => a.running) && <p className="warn-text">실행 중인 앱은 먼저 종료 요청을 보냄</p>}
            <div className="buttons">
              <button onClick={() => setConfirm(false)}>취소</button>
              <button className="danger" onClick={runUninstall}>휴지통으로 이동</button>
            </div>
          </div>
        </div>
      )}

      {outcome && (
        <div className="overlay" onClick={() => setOutcome(null)}>
          <div className="modal" role="dialog" aria-modal="true" onClick={(e) => e.stopPropagation()}>
            <h2>{outcome.removed.length}개 앱을 휴지통으로 옮겼음</h2>
            <div className="row"><span>휴지통으로 이동</span><strong>{formatBytes(outcome.bytes)}</strong></div>
            {outcome.admin.length > 0 && (
              <>
                <p className="warn-text">관리자 권한이 필요한 앱이 있음. Finder 로 삭제하면 macOS 가 암호를 물음</p>
                {outcome.admin.map((a) => (
                  <div className="row" key={a.path}>
                    <span>{a.name}</span>
                    <button className="small" aria-label={`${a.name} Finder 로 삭제`} onClick={() => finderRemove(a)}>Finder 로 삭제</button>
                  </div>
                ))}
              </>
            )}
            {outcome.running.length > 0 && <p className="warn-text">종료되지 않아 건너뜀: {outcome.running.map((a) => a.name).join(", ")}</p>}
            {outcome.failedFiles > 0 && <p className="warn-text">관련 파일 {outcome.failedFiles}개는 옮기지 못함</p>}
            <div className="buttons"><button className="primary" onClick={() => setOutcome(null)}>확인</button></div>
          </div>
        </div>
      )}

      {busy && <BusyOverlay phase="cleaning" done={busy.done} total={busy.total} bytes={busy.bytes} />}
    </div>
  );
}
