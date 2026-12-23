/**
 * Phase PK4 (ADR-0015 mục 2.3-2.4, APP_INTEGRITY 2.2 + I6): modal khoá "Cần cập nhật ứng dụng" và hộp "Xuất dữ liệu".
 *
 * - Văn bản modal khoá do phần Rust soạn (`tsuguard_core::update::lock_text_of`) - ở đây CHỈ hiển thị nguyên văn.
 * - Modal khoá: phủ toàn bộ cửa sổ CỦA Tsu Guard (không phải toàn màn hình), `role="alertdialog"`; trong cửa sổ không gỡ được
 *   modal (Esc, bấm nền, `closedby="none"`; bị đóng bằng cách khác ⇒ mở lại ngay), bẫy focus, đúng hai nút. Cửa sổ vẫn thu nhỏ,
 *   chuyển sang app khác, X/Alt+F4 đóng vào khay được; không luôn-trên-cùng (APP_INTEGRITY 2.2 v2.8.0, HD-0205; test
 *   `cua_so_modal_khoa_khong_che_phan_mem_khac`).
 * - Xuất dữ liệu: mật khẩu nhập hai lần ở đây; nơi lưu chọn bằng hộp của HỆ THỐNG mở từ phía Rust (WebView không truyền
 *   đường dẫn); mật khẩu chuyển cho CLI qua stdin và bị xoá khỏi trạng thái giao diện ngay khi gửi.
 */
import { type FormEvent, type KeyboardEvent, useEffect, useId, useRef, useState } from "react";
import type { Api } from "./api";
import { errorText } from "./api";
import type { ExportResult, GateState, LockText, UpdateErrorKind, UpdateProgress } from "./types";

/** Độ dài tối thiểu của mật khẩu xuất dữ liệu (CLI kiểm lại, theo ký tự sau NFKC). */
export const MIN_PASSWORD = 10;

const TEXT = {
  verifying: "Đang kiểm chữ ký gói…",
  downloading: "Đang tải bản mới…",
  verified: "Gói hợp lệ. Đang chuẩn bị cài…",
  installing: "Đang cài bản mới. Tsu Guard sẽ tự mở lại sau ít giây.",
  current: "Bạn đã dùng bản mới nhất.",
  updateCancelled: "Đã huỷ cập nhật. Chưa có gì thay đổi.",
  cancelUpdate: "Huỷ",
  retry: "Thử lại",
  manual: "Tải thủ công",
  progressLabel: "Tiến trình tải bản mới",
  size: (done: string, total: string) => `${done} / ${total} MB`,
  errors: {
    network: "Không kết nối được tới máy chủ cập nhật. Kiểm tra mạng rồi thử lại.",
    signature: "Gói tải về không có chữ ký hợp lệ của Tsu Guard nên đã bị bỏ.",
    version: "Gói tải về không mới hơn bản đang dùng nên đã bị bỏ.",
    integrity: "Tệp tải về bị hỏng hoặc không khớp bản đã ký nên đã bị bỏ.",
    disk: "Không ghi được tệp cập nhật (ổ đầy hoặc tệp đang bị khoá).",
    cancelled: "Đã huỷ cập nhật. Chưa có gì thay đổi.",
    unavailable: "Bản này chưa tự cập nhật được. Hãy tải bản mới thủ công.",
    unsupported: "Bản này không tự cập nhật được. Hãy tải bản mới thủ công.",
    install: "Cài bản mới chưa thành công. Bản đang dùng vẫn chạy bình thường.",
  } satisfies Record<UpdateErrorKind, string>,
  exportTitle: "Xuất dữ liệu",
  exportIntro:
    "Tsu Guard ghi lịch sử phát hiện (đã che, không có giá trị secret), cảnh báo, đồng ý, cấu hình và chính sách vào một tệp .tsubak. Bạn chọn nơi lưu ở bước sau.",
  windowsNote:
    "Khay Windows xuất dữ liệu phía Windows. Dữ liệu của Tsu Guard trong WSL xuất riêng bằng lệnh tsuguard export chạy trong WSL.",
  encrypt: "Mã hoá bằng mật khẩu (khuyên dùng)",
  plainWarning:
    "Tệp sẽ KHÔNG được mã hoá: ai có tệp đều đọc được lịch sử phát hiện và cấu hình của bạn. Chỉ chọn khi bạn tự giữ tệp ở nơi an toàn.",
  password: "Mật khẩu",
  passwordHint: `Ít nhất ${MIN_PASSWORD} ký tự. Mất mật khẩu thì không mở được tệp.`,
  confirm: "Nhập lại mật khẩu",
  tooShort: `Mật khẩu cần ít nhất ${MIN_PASSWORD} ký tự.`,
  mismatch: "Hai lần nhập mật khẩu không khớp.",
  submit: "Chọn nơi lưu và xuất…",
  busy: "Đang xuất…",
  cancel: "Huỷ",
  close: "Đóng",
  cancelled: "Bạn đã huỷ chọn nơi lưu - chưa ghi tệp nào.",
  done: (r: Extract<ExportResult, { out: string }>) =>
    `Đã xuất ${r.files.length} tệp (${r.bytes.toLocaleString("vi-VN")} byte${r.encrypted ? ", đã mã hoá" : ", KHÔNG mã hoá"}) ra ${r.out}.`,
  error: (e: string) => `Không xuất được: ${e}`,
} as const;

/** Số ký tự như CLI đếm (sau chuẩn hoá NFKC, theo điểm mã). */
export function passwordLength(password: string): number {
  return [...password.normalize("NFKC")].length;
}

const FOCUSABLE = 'button:not([disabled]), input:not([disabled]), select:not([disabled]), [href], [tabindex]:not([tabindex="-1"])';

/** Bẫy focus trong `root`: Tab ở phần tử cuối ⇒ về đầu, Shift+Tab ở đầu ⇒ về cuối (bổ sung cho `showModal`). */
export function trapTab(event: KeyboardEvent<HTMLElement>, root: HTMLElement | null) {
  if (event.key !== "Tab" || !root) return;
  const items = [...root.querySelectorAll<HTMLElement>(FOCUSABLE)];
  const first = items[0];
  const last = items[items.length - 1];
  if (!first || !last) {
    event.preventDefault();
    return;
  }
  const active = document.activeElement;
  // Focus nằm ở chính hộp (vd. sau khi bấm vào vùng trống) cũng coi như ngoài danh sách.
  const outside = active === root || !root.contains(active);
  if (event.shiftKey && (active === first || outside)) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && (active === last || outside)) {
    event.preventDefault();
    first.focus();
  }
}

function openModal(dialog: HTMLDialogElement) {
  if (dialog.open) return;
  if (typeof dialog.showModal === "function") dialog.showModal();
  else dialog.setAttribute("open", "");
}

/** Trang tải thủ công = `DOWNLOAD_PAGE` của lõi Rust. */
const DOWNLOAD_PAGE = "https://guard.tsumind.com/";

/** Trạng thái "Cập nhật ngay" trong modal (APP_INTEGRITY 2.7: mọi bước ở ngay trong modal, không mở cửa sổ khác). */
type Run =
  | { kind: "idle" }
  | { kind: "running"; stage: "verifying" | "downloading" | "verified"; done: number; total: number }
  | { kind: "handoff" }
  | { kind: "note"; text: string }
  | { kind: "error"; errorKind: UpdateErrorKind; url: string };

function mb(bytes: number): string {
  return (bytes / (1024 * 1024)).toFixed(1);
}

function statusText(run: Run, t: typeof TEXT): string {
  switch (run.kind) {
    case "idle":
      return "";
    case "running":
      return t[run.stage];
    case "handoff":
      return t.installing;
    case "note":
      return run.text;
    case "error":
      return t.errors[run.errorKind];
  }
}

/** Modal khoá. Chỉ dựng khi `gate.lock` có (cổng `update_required`). */
export function LockModal({
  gate,
  lock,
  api,
  onExternal,
}: {
  gate: GateState;
  lock: LockText;
  api: Api;
  /** Lối ra ngoài app: App hiện modal xác nhận rồi mới mở (MO_NGOAI_APP.md mục 3). */
  onExternal: (dich: string, url: string) => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const primaryRef = useRef<HTMLButtonElement>(null);
  const exportRef = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  const bodyId = useId();
  const [run, setRun] = useState<Run>({ kind: "idle" });
  const busy = run.kind === "running" || run.kind === "handoff";
  const [exportOpen, setExportOpen] = useState(false);
  const exportWasOpen = useRef(false);
  const t = TEXT;

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    openModal(dialog);
    primaryRef.current?.focus();
    return () => {
      if (dialog.open && typeof dialog.close === "function") dialog.close();
    };
  }, []);

  // Trả focus về nút "Xuất dữ liệu" SAU khi hộp xuất đã đóng hẳn (lúc hộp còn mở, modal khoá đang inert).
  useEffect(() => {
    if (exportOpen) exportWasOpen.current = true;
    else if (exportWasOpen.current) {
      exportWasOpen.current = false;
      exportRef.current?.focus();
    }
  }, [exportOpen]);

  // Khay mở lại sau một lần cài không thành ⇒ báo ngay, kèm Thử lại + Tải thủ công.
  useEffect(() => {
    let live = true;
    void api.updateFailedBefore().then(
      (failed) => {
        if (live && failed) setRun({ kind: "error", errorKind: "install", url: gate.url ?? DOWNLOAD_PAGE });
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [api, gate.url]);

  const update = async () => {
    setRun({ kind: "running", stage: "verifying", done: 0, total: 0 });
    let stop: (() => void) | undefined;
    try {
      stop = await api.onUpdateProgress((ev: UpdateProgress) => {
        if (ev.event === "progress") {
          setRun({ kind: "running", stage: ev.stage, done: ev.done ?? 0, total: ev.total ?? 0 });
        } else if (ev.event === "handoff") {
          setRun({ kind: "handoff" });
        }
      });
      const result = await api.updateNow();
      if (result.mode === "handoff") setRun({ kind: "handoff" });
      else if (result.mode === "current") setRun({ kind: "note", text: t.current });
      else if (result.kind === "cancelled") setRun({ kind: "note", text: t.updateCancelled });
      else setRun({ kind: "error", errorKind: result.kind, url: result.manual_url });
    } catch {
      setRun({ kind: "error", errorKind: "network", url: gate.url ?? DOWNLOAD_PAGE });
    } finally {
      stop?.();
    }
  };

  useEffect(() => {
    if (run.kind === "idle" || run.kind === "note" || run.kind === "error") primaryRef.current?.focus();
  }, [run.kind]);

  const pct = run.kind === "running" && run.total > 0 ? Math.min(100, Math.floor((run.done * 100) / run.total)) : null;
  const canCancel = run.kind === "running" && run.stage !== "verified";

  return (
    <>
      <dialog
        ref={ref}
        className="modal lock"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={bodyId}
        // Không có cách đóng nào: Esc/yêu cầu đóng bị bỏ; nếu trình duyệt vẫn đóng (chống lạm dụng của CloseWatcher) ⇒ mở lại.
        {...{ closedby: "none" }}
        onCancel={(e) => e.preventDefault()}
        onClose={() => {
          const dialog = ref.current;
          if (dialog) {
            openModal(dialog);
            primaryRef.current?.focus();
          }
        }}
        onKeyDown={(e) => trapTab(e, ref.current)}
      >
        <div className="lock-inner">
          <img className="lock-mark brand-mark-dark" src="/brand/tsuguard-mark.svg" alt="" aria-hidden="true" width={56} height={56} />
          <img className="lock-mark brand-mark-light" src="/brand/tsuguard-mark-light.svg" alt="" aria-hidden="true" width={56} height={56} />
          <h2 id={titleId}>{lock.title}</h2>
          <p id={bodyId} className="lock-body">
            {lock.body}
          </p>
          {run.kind === "running" && (
            <div className="lock-progress">
              <progress
                aria-label={t.progressLabel}
                max={100}
                {...(pct === null ? {} : { value: pct })}
              />
              <p className="lock-progress-text">
                {pct === null ? "" : `${pct}% · `}
                {run.total > 0 ? t.size(mb(run.done), mb(run.total)) : ""}
              </p>
            </div>
          )}
          <div className="lock-actions">
            {canCancel ? (
              <button type="button" className="btn btn-secondary" ref={primaryRef} onClick={() => void api.cancelUpdate()}>
                {t.cancelUpdate}
              </button>
            ) : (
              <button type="button" className="btn btn-primary" ref={primaryRef} disabled={busy} onClick={() => void update()}>
                {run.kind === "error" ? t.retry : lock.update_now}
              </button>
            )}
            {run.kind === "error" && (
              <button type="button" className="btn btn-secondary" onClick={() => onExternal("trang tải về", run.url)}>
                {t.manual}
              </button>
            )}
            <button type="button" className="btn btn-secondary" ref={exportRef} disabled={busy} onClick={() => setExportOpen(true)}>
              {lock.export}
            </button>
          </div>
          <p className="lock-status" role="status" aria-live="polite">
            {statusText(run, t)}
          </p>
        </div>
      </dialog>
      {exportOpen && (
        <ExportDialog
          api={api}
          windows={gate.windows}
          onClose={() => setExportOpen(false)}
        />
      )}
    </>
  );
}

type Phase = { kind: "form" } | { kind: "busy" } | { kind: "done"; text: string; tone: "success" | "info" } | { kind: "error"; text: string };

/** Hộp "Xuất dữ liệu" (dùng ở modal khoá và ở mục Dữ liệu của cửa sổ chính). Esc/Huỷ đóng được - đây không phải khoá. */
export function ExportDialog({
  api,
  windows,
  onClose,
}: {
  api: Api;
  windows: boolean;
  onClose: () => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const firstRef = useRef<HTMLInputElement>(null);
  const titleId = useId();
  const pwId = useId();
  const pwHintId = useId();
  const confirmId = useId();
  const errorId = useId();
  const t = TEXT;
  const [encrypt, setEncrypt] = useState(true);
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [tried, setTried] = useState(false);
  const [phase, setPhase] = useState<Phase>({ kind: "form" });

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    openModal(dialog);
    firstRef.current?.focus();
    return () => {
      if (dialog.open && typeof dialog.close === "function") dialog.close();
    };
  }, []);

  const problem = !encrypt
    ? null
    : passwordLength(password) < MIN_PASSWORD
      ? t.tooShort
      : password !== confirm
        ? t.mismatch
        : null;
  const busy = phase.kind === "busy";

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setTried(true);
    if (problem || busy) return;
    const secret = encrypt ? password : null;
    // Xoá mật khẩu khỏi trạng thái giao diện ngay khi gửi đi.
    setPassword("");
    setConfirm("");
    setTried(false);
    setPhase({ kind: "busy" });
    try {
      const result = await api.exportData(secret);
      setPhase(
        "out" in result
          ? { kind: "done", tone: "success", text: t.done(result) }
          : { kind: "done", tone: "info", text: t.cancelled },
      );
    } catch (error) {
      setPhase({ kind: "error", text: t.error(errorText(error)) });
    }
  };

  const showError = tried && problem;
  return (
    <dialog
      ref={ref}
      className="modal"
      aria-labelledby={titleId}
      onCancel={(e) => {
        e.preventDefault();
        if (!busy) onClose();
      }}
      onKeyDown={(e) => trapTab(e, ref.current)}
    >
      <form onSubmit={(e) => void submit(e)} noValidate>
        <header className="modal-head">
          <h2 id={titleId}>{t.exportTitle}</h2>
        </header>
        <div className="modal-body">
          <p>{t.exportIntro}</p>
          {windows && <p className="privacy-note">{t.windowsNote}</p>}
          <label className="consent-check">
            <input type="checkbox" checked={encrypt} disabled={busy} onChange={(e) => setEncrypt(e.target.checked)} />
            <span>{t.encrypt}</span>
          </label>
          {encrypt ? (
            <div className="fields">
              <div className="field">
                <label htmlFor={pwId}>{t.password}</label>
                <input
                  id={pwId}
                  ref={firstRef}
                  type="password"
                  autoComplete="new-password"
                  spellCheck={false}
                  value={password}
                  disabled={busy}
                  aria-describedby={showError ? `${pwHintId} ${errorId}` : pwHintId}
                  aria-invalid={showError ? true : undefined}
                  onChange={(e) => setPassword(e.target.value)}
                />
                <p id={pwHintId} className="field-hint">
                  {t.passwordHint}
                </p>
              </div>
              <div className="field">
                <label htmlFor={confirmId}>{t.confirm}</label>
                <input
                  id={confirmId}
                  type="password"
                  autoComplete="new-password"
                  spellCheck={false}
                  value={confirm}
                  disabled={busy}
                  aria-describedby={showError ? errorId : undefined}
                  aria-invalid={showError ? true : undefined}
                  onChange={(e) => setConfirm(e.target.value)}
                />
              </div>
              {showError && (
                <p id={errorId} className="field-error" role="alert">
                  {problem}
                </p>
              )}
            </div>
          ) : (
            <div className="banner banner-warning" role="alert">
              {t.plainWarning}
            </div>
          )}
          <p className={`export-status${phase.kind === "error" ? " export-status-error" : ""}`} role="status" aria-live="polite">
            {phase.kind === "busy" ? t.busy : phase.kind === "done" || phase.kind === "error" ? phase.text : null}
          </p>
        </div>
        <footer className="modal-foot">
          <button type="button" className="btn btn-secondary" disabled={busy} onClick={onClose}>
            {phase.kind === "done" ? t.close : t.cancel}
          </button>
          <button type="submit" className="btn btn-primary" disabled={busy}>
            {busy ? t.busy : t.submit}
          </button>
        </footer>
      </form>
    </dialog>
  );
}
