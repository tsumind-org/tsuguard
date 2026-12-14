import { type ReactNode, useCallback, useEffect, useId, useMemo, useRef, useState } from "react";
import type { Api } from "./api";
import { errorText } from "./api";
import {
  DELIVERY_LABEL,
  RESOLUTION_LABEL,
  SENSOR_LABEL,
  formatDateTime,
  severityOf,
} from "./format";
import { AboutDialog, SUPPORT_URL, SupportDialog, useExternalLink } from "./External";
import { ExportDialog, LockModal } from "./Gate";
import type { Alert, ConsentState, GateState, Status } from "./types";

const REFRESH_MS = 5000;
const PAGE_SIZES = [10, 20, 50, 100, 200] as const;
const THEME_KEY = "tsumind.tsuguard.theme";
/** Bộ lọc cảnh báo - giữ qua lần khay tự mở lại sau cập nhật (APP_INTEGRITY 2.7 bước 4: về đúng màn hình trước đó). */
const FILTER_KEY = "tsumind.tsuguard.filter";

function readFilter(): Filter {
  try {
    const saved = localStorage.getItem(FILTER_KEY);
    if (saved === "open" || saved === "resolved" || saved === "all") return saved;
  } catch {
    /* localStorage bị chặn: dùng mặc định */
  }
  return "open";
}

type Filter = "open" | "resolved" | "all";
type Theme = "system" | "light" | "dark";
type Notice = { id: number; tone: "success" | "danger" | "warning"; text: string };
type Pending = { kind: "gitignore" | "false_positive"; alert: Alert };

function readTheme(): Theme {
  try {
    const saved = localStorage.getItem(THEME_KEY);
    if (saved === "light" || saved === "dark" || saved === "system") return saved;
    if (saved === "warm") return "light";
  } catch {
    /* localStorage bị chặn: dùng mặc định */
  }
  return "system";
}

function applyTheme(theme: Theme) {
  const dark =
    theme === "dark" ||
    (theme === "system" && typeof matchMedia === "function" && matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}

export function App({ api }: { api: Api }) {
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [status, setStatus] = useState<Status | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [filter, setFilter] = useState<Filter>(readFilter);
  const [pageSize, setPageSize] = useState<number>(10);
  const [page, setPage] = useState(1);
  const [busy, setBusy] = useState<number | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [notices, setNotices] = useState<Notice[]>([]);
  const [theme, setTheme] = useState<Theme>(readTheme);
  const [consent, setConsent] = useState<ConsentState | null>(null);
  const [consentOpen, setConsentOpen] = useState(false);
  const [consentBusy, setConsentBusy] = useState(false);
  const [gate, setGate] = useState<GateState | null>(null);
  const [exportOpen, setExportOpen] = useState(false);
  const noticeId = useRef(0);

  // Cổng phiên bản (PK4): đọc kết quả lần kiểm gần nhất của khay + nghe sự kiện khi khay kiểm lại. Lỗi ⇒ không khoá.
  useEffect(() => {
    let active = true;
    let stop: (() => void) | null = null;
    api
      .updateGate()
      .then((state) => active && setGate(state))
      .catch(() => {});
    api
      .onUpdateGate((state) => active && setGate(state))
      .then((unlisten) => {
        if (active) stop = unlisten;
        else unlisten();
      })
      .catch(() => {});
    return () => {
      active = false;
      stop?.();
    };
  }, [api]);

  useEffect(() => {
    applyTheme(theme);
    // Thanh tiêu đề gốc của Windows theo cùng lựa chọn ("Hệ thống" ⇒ để Windows quyết). Lỗi chỉ ảnh hưởng thẩm mỹ.
    api.setWindowTheme(theme === "system" ? null : theme).catch(() => {});
    try {
      localStorage.setItem(THEME_KEY, theme);
    } catch {
      /* bỏ qua */
    }
    if (theme !== "system" || typeof matchMedia !== "function") return;
    const media = matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => applyTheme("system");
    media.addEventListener("change", onChange);
    return () => media.removeEventListener("change", onChange);
  }, [api, theme]);

  const notify = useCallback((tone: Notice["tone"], text: string) => {
    noticeId.current += 1;
    const id = noticeId.current;
    setNotices((list) => [...list, { id, tone, text }]);
    window.setTimeout(() => setNotices((list) => list.filter((n) => n.id !== id)), tone === "success" ? 4000 : 6000);
  }, []);

  const refresh = useCallback(async () => {
    try {
      const [nextAlerts, nextStatus] = await Promise.all([api.alerts(200), api.status()]);
      setAlerts(nextAlerts);
      setStatus(nextStatus);
      setLoadError(null);
    } catch (error) {
      setLoadError(errorText(error));
    } finally {
      setLoaded(true);
    }
    // Đồng ý đọc riêng: daemon cũ chưa có lệnh này thì chỉ ẩn phần riêng tư, không làm hỏng danh sách cảnh báo.
    try {
      setConsent(await api.consent());
    } catch {
      setConsent(null);
    }
  }, [api]);

  const changeConsent = useCallback(
    async (granted: boolean) => {
      if (granted && !consent) return;
      setConsentBusy(true);
      try {
        const next = await api.setConsent("clipboard", granted, granted ? consent?.privacy_version : undefined);
        setConsent(next);
        setConsentOpen(false);
        notify(
          "success",
          granted
            ? "Đã bật theo dõi clipboard. Tắt bất cứ lúc nào ở mục Quyền riêng tư."
            : "Đã tắt theo dõi clipboard. Tsu Guard ngừng đọc clipboard ngay.",
        );
        await refresh();
      } catch (error) {
        notify("danger", `Không đổi được quyền: ${errorText(error)}`);
      } finally {
        setConsentBusy(false);
      }
    },
    [api, consent, notify, refresh],
  );

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => void refresh(), REFRESH_MS);
    return () => window.clearInterval(timer);
  }, [refresh]);

  const counts = useMemo(() => {
    const open = alerts.filter((a) => !a.resolution).length;
    return { open, resolved: alerts.length - open, all: alerts.length };
  }, [alerts]);

  const visible = useMemo(
    () =>
      alerts.filter((a) =>
        filter === "all" ? true : filter === "open" ? !a.resolution : Boolean(a.resolution),
      ),
    [alerts, filter],
  );
  const pages = Math.max(1, Math.ceil(visible.length / pageSize));
  const current = Math.min(page, pages);
  const shown = visible.slice((current - 1) * pageSize, current * pageSize);

  const run = useCallback(
    async ({ kind, alert }: Pending) => {
      setPending(null);
      setBusy(alert.id);
      try {
        const reply =
          kind === "gitignore" ? await api.addGitignore(alert.id) : await api.markFalsePositive(alert.id);
        const { outcome, file, relative, warning } = reply.result;
        const done = outcome === "added" ? "Đã ghi" : "Đã có sẵn";
        notify(
          "success",
          kind === "gitignore" ? `${done} ${relative} vào ${file}.` : `${done} dương tính giả cho ${relative} trong ${file}.`,
        );
        if (warning) notify("warning", warning);
        await refresh();
      } catch (error) {
        notify("danger", `Không thực hiện được: ${errorText(error)}`);
      } finally {
        setBusy(null);
      }
    },
    [api, notify, refresh],
  );

  const external = useExternalLink(
    api,
    useCallback((text: string) => notify("danger", text), [notify]),
  );
  const askExternal = external.ask;
  const [aboutOpen, setAboutOpen] = useState(false);
  const [supportOpen, setSupportOpen] = useState(false);

  const openGuide = useCallback(
    async (provider: string) => {
      try {
        const url = await api.guideUrl(provider);
        if (!(await askExternal("trang thu hồi khoá", url))) notify("danger", "Liên kết không nằm trong danh sách được phép.");
      } catch (error) {
        notify("danger", errorText(error));
      }
    },
    [api, askExternal, notify],
  );
  const openFromLock = useCallback(
    (dich: string, url: string) => {
      void askExternal(dich, url).then((ok) => {
        if (!ok) notify("danger", "Liên kết không nằm trong danh sách được phép.");
      });
    },
    [askExternal, notify],
  );

  return (
    <div className="app">
      <a className="skip" href="#main">
        Bỏ qua tới danh sách cảnh báo
      </a>
      <header className="topbar">
        <div className="brand">
          {/* Logo sinh bởi tools/brand (BRAND_ASSETS mục 15): bản nền Tối + bản nền Sáng, CSS chọn theo data-theme. */}
          <img className="brand-mark brand-mark-dark" src="/brand/tsuguard-mark.svg" alt="" aria-hidden="true" width={28} height={28} />
          <img className="brand-mark brand-mark-light" src="/brand/tsuguard-mark-light.svg" alt="" aria-hidden="true" width={28} height={28} />
          <h1>Tsu Guard</h1>
        </div>
        <DaemonBadge status={status} error={loadError} loaded={loaded} />
        <div className="topbar-actions">
          <label className="theme">
            <span>Giao diện</span>
            <select value={theme} onChange={(e) => setTheme(e.target.value as Theme)}>
              <option value="light">Sáng</option>
              <option value="dark">Tối</option>
              <option value="system">Hệ thống</option>
            </select>
          </label>
          <button type="button" className="btn btn-secondary" onClick={() => void refresh()}>
            Làm mới
          </button>
          <button type="button" className="btn btn-ghost" onClick={() => setAboutOpen(true)}>
            Giới thiệu
          </button>
        </div>
      </header>

      <main id="main" className="content" tabIndex={-1}>
        {status && <Summary status={status} open={counts.open} />}

        {consent && (
          <PrivacyPanel
            consent={consent}
            busy={consentBusy}
            onEnable={() => setConsentOpen(true)}
            onDisable={() => void changeConsent(false)}
          />
        )}

        <DataPanel onExport={() => setExportOpen(true)} />

        {loadError && alerts.length > 0 && (
          <div className="banner banner-danger" role="alert">
            <strong>Không làm mới được từ daemon - đang hiện dữ liệu lần đọc trước.</strong> {loadError}
          </div>
        )}

        <div className="tabs" role="tablist" aria-label="Lọc cảnh báo">
          {(
            [
              ["open", "Đang mở", counts.open],
              ["resolved", "Đã xử lý", counts.resolved],
              ["all", "Tất cả", counts.all],
            ] as const
          ).map(([value, label, count]) => (
            <button
              key={value}
              type="button"
              role="tab"
              id={`tab-${value}`}
              aria-selected={filter === value}
              aria-controls="alert-panel"
              className="tab"
              onClick={() => {
                setFilter(value);
                setPage(1);
                try {
                  localStorage.setItem(FILTER_KEY, value);
                } catch {
                  /* không lưu được: chỉ mất bộ lọc khi mở lại */
                }
              }}
            >
              {label} <span className="tab-count">{count}</span>
            </button>
          ))}
        </div>

        <section id="alert-panel" role="tabpanel" aria-labelledby={`tab-${filter}`} className="panel">
          {!loaded ? (
            <LoadingState />
          ) : loadError && alerts.length === 0 ? (
            <StateBlock tone="danger" icon="error" title="Không đọc được dữ liệu từ daemon" role="alert">
              <p>{loadError}</p>
              <p>
                Cổng Git và hook vẫn chạy độc lập với cửa sổ này. Kiểm daemon bằng <code>tsuguard daemon status</code> rồi thử lại.
              </p>
              <button type="button" className="btn btn-primary" onClick={() => void refresh()}>
                Thử lại
              </button>
            </StateBlock>
          ) : shown.length === 0 ? (
            <StateBlock tone="success" icon="shield" title={EMPTY[filter].title}>
              <p>{EMPTY[filter].body}</p>
            </StateBlock>
          ) : (
            <ul className="alert-list" aria-label="Danh sách cảnh báo">
              {shown.map((alert) => (
                <AlertRow
                  key={alert.id}
                  alert={alert}
                  busy={busy === alert.id}
                  onGitignore={() => void run({ kind: "gitignore", alert })}
                  onFalsePositive={() => setPending({ kind: "false_positive", alert })}
                  onGuide={(provider) => void openGuide(provider)}
                />
              ))}
            </ul>
          )}
          {visible.length > 0 && (
            <footer className="records">
              <label className="records-size">
                <span>Số bản ghi</span>
                <select
                  value={pageSize}
                  onChange={(e) => {
                    setPageSize(Number(e.target.value));
                    setPage(1);
                  }}
                >
                  {PAGE_SIZES.map((size) => (
                    <option key={size} value={size}>
                      {size}
                    </option>
                  ))}
                </select>
              </label>
              <p className="records-summary" aria-live="polite">
                {`${(current - 1) * pageSize + 1}-${Math.min(current * pageSize, visible.length)} / ${visible.length} cảnh báo`}
              </p>
              <nav className="pager" aria-label="Phân trang">
                <button
                  type="button"
                  className="btn btn-ghost"
                  disabled={current <= 1}
                  onClick={() => setPage(current - 1)}
                >
                  Trang trước
                </button>
                <span>
                  Trang {current}/{pages}
                </span>
                <button
                  type="button"
                  className="btn btn-ghost"
                  disabled={current >= pages}
                  onClick={() => setPage(current + 1)}
                >
                  Trang sau
                </button>
              </nav>
            </footer>
          )}
        </section>
      </main>

      {pending && (
        <ConfirmDialog
          title="Đánh dấu dương tính giả?"
          confirmLabel="Đánh dấu dương tính giả"
          onCancel={() => setPending(null)}
          onConfirm={() => void run(pending)}
        >
          <p>
            Vân tay của phát hiện tại <code>{pending.alert.location}</code> sẽ được ghi vào <code>.tsuguard.toml</code> của
            repo. Tsu Guard sẽ <strong>không cảnh báo lại</strong> đúng giá trị này ở mọi tệp trong repo.
          </p>
          <p>Chỉ làm khi chắc chắn đây không phải secret thật (chuỗi mẫu, dữ liệu kiểm thử).</p>
        </ConfirmDialog>
      )}

      {consentOpen && consent && (
        <ClipboardConsentDialog
          privacyVersion={consent.privacy_version}
          busy={consentBusy}
          onCancel={() => setConsentOpen(false)}
          onConfirm={() => void changeConsent(true)}
        />
      )}

      {exportOpen && !gate?.lock && (
        <ExportDialog api={api} lang="vi" windows={gate?.windows ?? false} onClose={() => setExportOpen(false)} />
      )}

      {gate?.gate === "update_required" && gate.lock && <LockModal gate={gate} lock={gate.lock} api={api} onExternal={openFromLock} />}

      {aboutOpen && (
        <AboutDialog
          onClose={() => setAboutOpen(false)}
          onSupport={() => setSupportOpen(true)}
        />
      )}
      {supportOpen && (
        <SupportDialog
          onClose={() => setSupportOpen(false)}
          onOpenPage={() => {
            void askExternal("trang ủng hộ", SUPPORT_URL).then((ok) => {
              if (!ok) notify("danger", "Liên kết không nằm trong danh sách được phép.");
            });
          }}
        />
      )}
      {external.node}

      <div className="toasts" role="status" aria-live="polite">
        {notices.map((n) => (
          <div key={n.id} className={`toast toast-${n.tone}`}>
            {n.text}
          </div>
        ))}
      </div>
    </div>
  );
}

const EMPTY: Record<Filter, { title: string; body: string }> = {
  open: {
    title: "Không có cảnh báo nào đang mở",
    body: "Máy đang an toàn theo các cảm biến đã bật. Cảnh báo mới sẽ hiện ở đây và trong thông báo của Windows.",
  },
  resolved: {
    title: "Chưa xử lý cảnh báo nào",
    body: "Cảnh báo bạn thêm vào .gitignore hoặc đánh dấu dương tính giả sẽ chuyển sang đây.",
  },
  all: {
    title: "Chưa có cảnh báo nào",
    body: "Tsu Guard chưa thấy bí mật nào có nguy cơ lộ trên máy này.",
  },
};

/** Khung chờ: giữ đúng nhịp bố cục danh sách để nội dung không nhảy khi dữ liệu về. */
function LoadingState() {
  return (
    <div className="state-loading" aria-busy="true">
      <p className="sr-only" role="status">
        Đang tải cảnh báo…
      </p>
      {[0, 1, 2].map((i) => (
        <div key={i} className="skeleton-row" aria-hidden="true">
          <span className="skeleton skeleton-title" />
          <span className="skeleton skeleton-line" />
          <span className="skeleton skeleton-line skeleton-short" />
        </div>
      ))}
    </div>
  );
}

function StateBlock({
  tone,
  icon,
  title,
  role,
  children,
}: {
  tone: "success" | "danger";
  icon: "shield" | "error";
  title: string;
  role?: "alert";
  children: ReactNode;
}) {
  return (
    <div className={`state state-${tone}`} role={role}>
      <svg className="state-icon" viewBox="0 0 24 24" width={40} height={40} aria-hidden="true" focusable="false">
        {icon === "shield" ? (
          <>
            <path
              d="M12 3l7 3v5c0 4.5-3 8.3-7 10-4-1.7-7-5.5-7-10V6l7-3z"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinejoin="round"
            />
            <path d="M8.5 12l2.5 2.5 4.5-5" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
          </>
        ) : (
          <>
            <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" strokeWidth="1.8" />
            <path d="M12 7.5v5.5M12 16.2v.3" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" />
          </>
        )}
      </svg>
      <h2 className="state-title">{title}</h2>
      <div className="state-body">{children}</div>
    </div>
  );
}

function DaemonBadge({ status, error, loaded }: { status: Status | null; error: string | null; loaded: boolean }) {
  if (!loaded) return <span className="badge badge-info">Đang kết nối…</span>;
  if (error || !status) return <span className="badge badge-danger">Daemon không chạy</span>;
  return <span className="badge badge-success">Đang bảo vệ</span>;
}

function Summary({ status, open }: { status: Status; open: number }) {
  return (
    <dl className="summary">
      <div>
        <dt>Cảnh báo đang mở</dt>
        <dd className="num">{open}</dd>
      </div>
      <div>
        <dt>Thư mục đang theo dõi</dt>
        <dd className="num">{status.watched_dirs}</dd>
      </div>
      <div>
        <dt>Quét tư thế máy gần nhất</dt>
        <dd>{status.last_posture ? formatDateTime(status.last_posture) : "chưa quét"}</dd>
      </div>
      <div>
        <dt>Khoá lịch sử</dt>
        <dd>{status.key_backend}</dd>
      </div>
    </dl>
  );
}

function PrivacyPanel({
  consent,
  busy,
  onEnable,
  onDisable,
}: {
  consent: ConsentState;
  busy: boolean;
  onEnable: () => void;
  onDisable: () => void;
}) {
  const clip = consent.clipboard;
  const headingId = useId();
  return (
    <section className="panel privacy" aria-labelledby={headingId}>
      <h2 id={headingId}>Quyền riêng tư</h2>
      <div className="privacy-row">
        <div>
          <h3>Theo dõi clipboard (S6)</h3>
          <p className="privacy-state">
            {clip.active ? (
              <span className="badge badge-warning">Đang bật</span>
            ) : (
              <span className="badge badge-info">Đang tắt</span>
            )}{" "}
            {clip.active && clip.granted_at
              ? `Bạn đồng ý lúc ${formatDateTime(clip.granted_at)} (văn bản phiên bản ${clip.granted_version ?? "?"}).`
              : "Mặc định tắt. Tsu Guard không đọc clipboard khi chưa có đồng ý của bạn."}
          </p>
          {!clip.available && (
            <p className="privacy-note">
              Máy này chưa có công cụ đọc clipboard (<code>wl-paste</code> hoặc <code>xclip</code>), nên bật cũng chưa
              chạy được.
            </p>
          )}
        </div>
        {clip.active ? (
          <button type="button" className="btn btn-secondary" disabled={busy} onClick={onDisable}>
            Tắt theo dõi clipboard
          </button>
        ) : (
          <button type="button" className="btn btn-primary" disabled={busy} onClick={onEnable}>
            Bật theo dõi clipboard…
          </button>
        )}
      </div>
    </section>
  );
}

/** Mục "Dữ liệu": Xuất dữ liệu luôn có ở cửa sổ chính, không chỉ ở modal khoá (LOCAL_SYNC mục 9, APP_INTEGRITY I6). */
function DataPanel({ onExport }: { onExport: () => void }) {
  const headingId = useId();
  return (
    <section className="panel privacy" aria-labelledby={headingId}>
      <h2 id={headingId}>Dữ liệu</h2>
      <div className="data-row">
        <p className="privacy-state">
          Mang lịch sử phát hiện (đã che), cảnh báo và cấu hình của bạn đi bằng một tệp <code>.tsubak</code>, mặc định mã
          hoá bằng mật khẩu. Không gửi gì ra khỏi máy.
        </p>
        <button type="button" className="btn btn-secondary" onClick={onExport}>
          Xuất dữ liệu…
        </button>
      </div>
    </section>
  );
}

function ClipboardConsentDialog({
  privacyVersion,
  busy,
  onCancel,
  onConfirm,
}: {
  privacyVersion: number;
  busy: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  const [agreed, setAgreed] = useState(false);
  return (
    <ConfirmDialog
      title="Bật theo dõi clipboard?"
      confirmLabel="Đồng ý và bật"
      confirmTone="primary"
      confirmDisabled={!agreed || busy}
      onCancel={onCancel}
      onConfirm={onConfirm}
    >
      <p>Nếu bật, Tsu Guard sẽ:</p>
      <ul>
        <li>
          Đọc <strong>nội dung chữ</strong> của clipboard mỗi 2 giây, chỉ quét khi nội dung đổi (tối đa 1 MiB, không đọc
          ảnh/tệp).
        </li>
        <li>
          Chỉ báo khi thấy secret mức trung bình trở lên, hiển thị <strong>bản che</strong> (vd. <code>ghp_…[40]</code>
          ), mỗi secret một lần.
        </li>
      </ul>
      <p>Tsu Guard sẽ không:</p>
      <ul>
        <li>Lưu nội dung clipboard ra đĩa hay nhật ký (chỉ giữ dấu băm trong bộ nhớ để biết nội dung đã đổi).</li>
        <li>Gửi bất cứ thứ gì ra khỏi máy.</li>
        <li>Sửa hay xoá clipboard của bạn.</li>
      </ul>
      <p>
        Trên Windows, lịch sử clipboard (<kbd>Win</kbd>+<kbd>V</kbd>) có thể vẫn giữ secret sau khi bạn dán; khi có cảnh
        báo, hãy xoá mục đó trong <kbd>Win</kbd>+<kbd>V</kbd>. Bạn tắt lại được bất cứ lúc nào ở mục Quyền riêng tư hoặc
        bằng lệnh <code>tsuguard agent consent revoke clipboard</code>. Chi tiết: <code>PRIVACY.md</code> (phiên bản{" "}
        {privacyVersion}).
      </p>
      <label className="consent-check">
        <input type="checkbox" checked={agreed} onChange={(e) => setAgreed(e.target.checked)} />
        <span>Tôi đã đọc và đồng ý cho Tsu Guard đọc clipboard như mô tả ở trên (văn bản phiên bản {privacyVersion}).</span>
      </label>
    </ConfirmDialog>
  );
}

function AlertRow({
  alert,
  busy,
  onGitignore,
  onFalsePositive,
  onGuide,
}: {
  alert: Alert;
  busy: boolean;
  onGitignore: () => void;
  onFalsePositive: () => void;
  onGuide: (provider: string) => void;
}) {
  const severity = severityOf(alert.severity);
  const headingId = `alert-${alert.id}-title`;
  const actionable = alert.sensor === "S4" && !alert.resolution;
  return (
    <li className="alert" aria-labelledby={headingId}>
      <div className="alert-head">
        <span className={`badge badge-${severity.tone}`}>{severity.label}</span>
        <span className="badge badge-neutral">{SENSOR_LABEL[alert.sensor] ?? alert.sensor}</span>
        {alert.resolution && (
          <span className="badge badge-success">{RESOLUTION_LABEL[alert.resolution] ?? alert.resolution}</span>
        )}
        <h2 id={headingId} className="alert-title">
          {alert.title.replace(/^Tsu Guard: /, "")}
        </h2>
      </div>
      <p className="alert-location">
        <code>{alert.location}</code>
      </p>
      <p className="alert-body">{alert.body}</p>
      <p className="alert-meta">
        Lần đầu {formatDateTime(alert.first_seen)}
        {alert.count > 1 && ` · ${alert.count} lần, gần nhất ${formatDateTime(alert.last_seen)}`}
        {alert.delivery && ` · báo qua ${DELIVERY_LABEL[alert.delivery] ?? alert.delivery}`}
        {alert.resolved_at && ` · xử lý ${formatDateTime(alert.resolved_at)}`}
      </p>
      {(actionable || alert.guide) && (
        <div className="alert-actions">
          {actionable && (
            <>
              <button type="button" className="btn btn-primary" disabled={busy} onClick={onGitignore}>
                {busy ? "Đang ghi…" : "Thêm vào .gitignore"}
              </button>
              <button type="button" className="btn btn-secondary" disabled={busy} onClick={onFalsePositive}>
                Dương tính giả
              </button>
            </>
          )}
          {alert.guide && (
            <button type="button" className="btn btn-ghost" onClick={() => onGuide(alert.guide?.id ?? "")}>
              Thu hồi tại {alert.guide.provider} (mở trang chính thức)
            </button>
          )}
        </div>
      )}
    </li>
  );
}

function ConfirmDialog({
  title,
  confirmLabel,
  confirmTone = "danger",
  confirmDisabled = false,
  children,
  onCancel,
  onConfirm,
}: {
  title: string;
  confirmLabel: string;
  confirmTone?: "danger" | "primary";
  confirmDisabled?: boolean;
  children: ReactNode;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const cancelRef = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    // Ghi nút mở TRƯỚC khi hộp lấy focus; không dùng `autoFocus` (React focus trước `showModal`, rồi
    // `showModal` dời focus sang phần tử đầu tiên và nút mở bị ghi nhầm).
    const opener = document.activeElement as HTMLElement | null;
    if (!dialog.open) {
      if (typeof dialog.showModal === "function") dialog.showModal();
      else dialog.setAttribute("open", "");
    }
    cancelRef.current?.focus();
    return () => {
      if (dialog.open && typeof dialog.close === "function") dialog.close();
      opener?.focus();
    };
  }, []);
  return (
    <dialog
      ref={ref}
      className="modal"
      aria-labelledby={titleId}
      onCancel={(e) => {
        e.preventDefault();
        onCancel();
      }}
    >
      <header className="modal-head">
        <h2 id={titleId}>{title}</h2>
        <button type="button" className="btn btn-ghost btn-icon" aria-label="Đóng" onClick={onCancel}>
          ×
        </button>
      </header>
      <div className="modal-body">{children}</div>
      <footer className="modal-foot">
        <button type="button" className="btn btn-secondary" onClick={onCancel} ref={cancelRef}>
          Huỷ
        </button>
        <button type="button" className={`btn btn-${confirmTone}`} disabled={confirmDisabled} onClick={onConfirm}>
          {confirmLabel}
        </button>
      </footer>
    </dialog>
  );
}
