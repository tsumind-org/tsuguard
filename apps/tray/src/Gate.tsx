/**
 * Phase PK4 (ADR-0015 mục 2.3-2.4, APP_INTEGRITY 2.2 + I6): modal khoá "Cần cập nhật ứng dụng" và hộp "Xuất dữ liệu".
 *
 * - Văn bản modal khoá do phần Rust soạn (`tsuguard_core::update::lock_text_in`) - ở đây CHỈ hiển thị nguyên văn.
 * - Modal khoá: toàn màn, `role="alertdialog"`, không đóng được (Esc, bấm nền, `closedby="none"`; bị đóng bằng cách khác
 *   ⇒ mở lại ngay), bẫy focus, đúng hai nút.
 * - Xuất dữ liệu: mật khẩu nhập hai lần ở đây; nơi lưu chọn bằng hộp của HỆ THỐNG mở từ phía Rust (WebView không truyền
 *   đường dẫn); mật khẩu chuyển cho CLI qua stdin và bị xoá khỏi trạng thái giao diện ngay khi gửi.
 */
import { type FormEvent, type KeyboardEvent, useEffect, useId, useRef, useState } from "react";
import type { Api } from "./api";
import { errorText } from "./api";
import type { ExportResult, GateState, LockText } from "./types";

type Lang = "vi" | "en";

/** Độ dài tối thiểu của mật khẩu xuất dữ liệu (CLI kiểm lại, theo ký tự sau NFKC). */
export const MIN_PASSWORD = 10;

const TEXT = {
  vi: {
    updating: "Đang cập nhật…",
    installing: "Đã mở bộ cài bản mới. Làm theo hướng dẫn trên màn hình.",
    browser: (reason: string) => `Chưa tự cài được (${reason}). Đã mở trang tải bản mới trong trình duyệt.`,
    failed: (e: string) => `Không cập nhật được: ${e}`,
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
  },
  en: {
    updating: "Updating…",
    installing: "The installer for the new version is open. Follow the on-screen steps.",
    browser: (reason: string) => `Could not install automatically (${reason}). The download page is open in your browser.`,
    failed: (e: string) => `Update failed: ${e}`,
    exportTitle: "Export data",
    exportIntro:
      "Tsu Guard writes its detection history (masked, no secret values), alerts, consents, configuration and policies into one .tsubak file. You choose where to save it next.",
    windowsNote:
      "The Windows tray exports the Windows-side data. Tsu Guard data inside WSL is exported separately with tsuguard export run in WSL.",
    encrypt: "Encrypt with a password (recommended)",
    plainWarning:
      "The file will NOT be encrypted: anyone with the file can read your detection history and configuration. Only choose this if you keep the file somewhere safe.",
    password: "Password",
    passwordHint: `At least ${MIN_PASSWORD} characters. Without the password the file cannot be opened.`,
    confirm: "Repeat password",
    tooShort: `The password needs at least ${MIN_PASSWORD} characters.`,
    mismatch: "The two passwords do not match.",
    submit: "Choose location and export…",
    busy: "Exporting…",
    cancel: "Cancel",
    close: "Close",
    cancelled: "You cancelled choosing a location - nothing was written.",
    done: (r: Extract<ExportResult, { out: string }>) =>
      `Exported ${r.files.length} files (${r.bytes.toLocaleString("en-US")} bytes${r.encrypted ? ", encrypted" : ", NOT encrypted"}) to ${r.out}.`,
    error: (e: string) => `Export failed: ${e}`,
  },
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

/** Modal khoá. Chỉ dựng khi `gate.lock` có (cổng `update_required`). */
export function LockModal({ gate, lock, api }: { gate: GateState; lock: LockText; api: Api }) {
  const ref = useRef<HTMLDialogElement>(null);
  const primaryRef = useRef<HTMLButtonElement>(null);
  const exportRef = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  const bodyId = useId();
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [exportOpen, setExportOpen] = useState(false);
  const exportWasOpen = useRef(false);
  const t = TEXT[gate.lang];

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

  const update = async () => {
    setBusy(true);
    setMessage(t.updating);
    try {
      const result = await api.updateNow();
      setMessage(result.mode === "install" ? t.installing : t.browser(result.reason));
    } catch (error) {
      setMessage(t.failed(errorText(error)));
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <dialog
        ref={ref}
        className="modal lock"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={bodyId}
        lang={gate.lang}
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
          <div className="lock-actions">
            <button type="button" className="btn btn-primary" ref={primaryRef} disabled={busy} onClick={() => void update()}>
              {lock.update_now}
            </button>
            <button type="button" className="btn btn-secondary" ref={exportRef} onClick={() => setExportOpen(true)}>
              {lock.export}
            </button>
          </div>
          <p className="lock-status" role="status" aria-live="polite">
            {message}
          </p>
        </div>
      </dialog>
      {exportOpen && (
        <ExportDialog
          api={api}
          lang={gate.lang}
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
  lang,
  windows,
  onClose,
}: {
  api: Api;
  lang: Lang;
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
  const t = TEXT[lang];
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
      lang={lang}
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
