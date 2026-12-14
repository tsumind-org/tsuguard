import { type ReactNode, useCallback, useEffect, useId, useRef, useState } from "react";
import type { Api } from "./api";
import { errorText } from "./api";
import { trapTab } from "./Gate";

/** Kênh ủng hộ công bố duy nhất tại tsumind.com (UNG_HO_VA_MO_NGOAI_APP.md mục 2); không kèm tham số nào khác. */
export const SUPPORT_URL = "https://tsumind.com/ung-ho?app=tsuguard";
const PRODUCT = "Tsu Guard";

/**
 * Hộp thoại có bẫy focus, Esc/bấm ra ngoài = Huỷ, trả focus về nút gốc khi đóng. `role="alertdialog"` cho hộp xác nhận
 * mở ra ngoài app (mục 3 điểm 3); nút an toàn (`initialFocus`) nhận focus trước.
 */
function Dialog({
  title,
  role = "dialog",
  describedBy,
  initialFocus,
  onCancel,
  children,
}: {
  title: string;
  role?: "dialog" | "alertdialog";
  describedBy?: string;
  initialFocus: React.RefObject<HTMLElement | null>;
  onCancel: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    const opener = document.activeElement as HTMLElement | null;
    if (!dialog.open) {
      if (typeof dialog.showModal === "function") dialog.showModal();
      else dialog.setAttribute("open", "");
    }
    initialFocus.current?.focus();
    return () => {
      if (dialog.open && typeof dialog.close === "function") dialog.close();
      opener?.focus();
    };
  }, [initialFocus]);
  return (
    <dialog
      ref={ref}
      className="modal"
      role={role}
      aria-labelledby={titleId}
      {...(describedBy ? { "aria-describedby": describedBy } : {})}
      onCancel={(e) => {
        e.preventDefault();
        onCancel();
      }}
      onClick={(e) => {
        // Bấm vào lớp nền (chính phần tử dialog, không phải nội dung) = Huỷ.
        if (e.target === ref.current) onCancel();
      }}
      onKeyDown={(e) => trapTab(e, ref.current)}
    >
      <header className="modal-head">
        <h2 id={titleId}>{title}</h2>
        <button type="button" className="btn btn-ghost btn-icon" aria-label="Đóng" onClick={onCancel}>
          ×
        </button>
      </header>
      {children}
    </dialog>
  );
}

/** Dòng địa chỉ: phông mono, chọn/sao chép được, tên miền in đậm. */
function UrlLine({ url, host }: { url: string; host: string }) {
  const at = host ? url.indexOf(host) : -1;
  return (
    <p className="url-line">
      <code>
        {at < 0 ? (
          url
        ) : (
          <>
            {url.slice(0, at)}
            <strong>{host}</strong>
            {url.slice(at + host.length)}
          </>
        )}
      </code>
    </p>
  );
}

interface Target {
  dich: string;
  url: string;
  host: string;
}

/** Modal xác nhận mở ra ngoài app (mục 3): focus mặc định ở Huỷ; không có "Đừng hỏi lại". */
function ExternalDialog({ target, busy, onCancel, onOpen }: { target: Target; busy: boolean; onCancel: () => void; onOpen: () => void }) {
  const cancelRef = useRef<HTMLButtonElement>(null);
  const descId = useId();
  return (
    <Dialog
      title={`Mở ${target.dich} trên ${target.host}?`}
      role="alertdialog"
      describedBy={descId}
      initialFocus={cancelRef}
      onCancel={onCancel}
    >
      <div className="modal-body" id={descId}>
        <p>{PRODUCT} sẽ mở trình duyệt của bạn tới địa chỉ dưới đây. Bạn có thể quay lại {PRODUCT} bất cứ lúc nào.</p>
        <UrlLine url={target.url} host={target.host} />
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn btn-secondary" ref={cancelRef} onClick={onCancel}>
          Huỷ
        </button>
        <button type="button" className="btn btn-primary" disabled={busy} onClick={onOpen}>
          Mở {target.dich}
        </button>
      </footer>
    </Dialog>
  );
}

/**
 * Mọi lối ra ngoài app đi qua đây: `ask` kiểm bằng danh sách trắng phía Rust; qua ⇒ hiện modal xác nhận; chỉ khi bấm
 * nút chính mới gọi `openExternal` (đúng một lần, với chuỗi đã tuần tự hoá lại). Không khớp ⇒ không modal, `ask` trả false.
 */
export function useExternalLink(api: Api, onError: (text: string) => void) {
  const [target, setTarget] = useState<Target | null>(null);
  const [busy, setBusy] = useState(false);
  const ask = useCallback(
    async (dich: string, rawUrl: string): Promise<boolean> => {
      try {
        const checked = await api.externalCheck(rawUrl);
        if (!checked) return false;
        setTarget({ dich, url: checked.url, host: checked.host });
        return true;
      } catch (error) {
        onError(errorText(error));
        return false;
      }
    },
    [api, onError],
  );
  const node = target ? (
    <ExternalDialog
      target={target}
      busy={busy}
      onCancel={() => setTarget(null)}
      onOpen={() => {
        setBusy(true);
        api
          .openExternal(target.url)
          .catch((error: unknown) => onError(errorText(error)))
          .finally(() => {
            setBusy(false);
            setTarget(null);
          });
      }}
    />
  ) : null;
  return { ask, node };
}

/** "Ủng hộ tính năng mới" (nguyên văn mục 2): không số tài khoản, không mã QR, không số tiền gợi ý, không đếm ngược. */
export function SupportDialog({ onClose, onOpenPage }: { onClose: () => void; onOpenPage: () => void }) {
  const closeRef = useRef<HTMLButtonElement>(null);
  return (
    <Dialog title="Ủng hộ tính năng mới" initialFocus={closeRef} onCancel={onClose}>
      <div className="modal-body">
        <p>{PRODUCT} được tác giả xây dựng từ nhu cầu thực tế hằng ngày và phát hành miễn phí, không quảng cáo, không thu thập dữ liệu.</p>
        <p>
          Nếu {PRODUCT} có ích với bạn, khoản ủng hộ giúp tác giả có thêm thời gian phát triển tính năng mới cho {PRODUCT}. Ủng hộ là tự
          nguyện và không mở khoá gì thêm: mọi tính năng vẫn miễn phí cho tất cả mọi người.
        </p>
        <p>Kênh ủng hộ được công bố duy nhất tại tsumind.com.</p>
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn btn-secondary" ref={closeRef} onClick={onClose}>
          Đóng
        </button>
        <button type="button" className="btn btn-primary" onClick={onOpenPage}>
          Mở trang ủng hộ
        </button>
      </footer>
    </Dialog>
  );
}

/** Màn "Giới thiệu": mô tả ngắn + nút Ủng hộ (chỉ ở đây và Cài đặt - không bật tự động, không chấm đỏ). */
export function AboutDialog({ onClose, onSupport }: { onClose: () => void; onSupport: () => void }) {
  const closeRef = useRef<HTMLButtonElement>(null);
  return (
    <Dialog title={`Giới thiệu ${PRODUCT}`} initialFocus={closeRef} onCancel={onClose}>
      <div className="modal-body">
        <p>
          {PRODUCT} chạy ngầm trên máy bạn, chặn bí mật (khoá, token, mật khẩu) trước khi lộ qua commit, đẩy mã, tệp <code>.env</code> hay lời nhắc
          gửi cho AI.
        </p>
        <p>Mọi dữ liệu ở lại trên thiết bị. {PRODUCT} chỉ kết nối mạng để kiểm tra phiên bản mới.</p>
        <p className="about-maker">Sản phẩm của TsuMIND.</p>
      </div>
      <footer className="modal-foot">
        <button type="button" className="btn btn-secondary" ref={closeRef} onClick={onClose}>
          Đóng
        </button>
        <button type="button" className="btn btn-secondary" onClick={onSupport}>
          <span aria-hidden="true">♡ </span>Ủng hộ
        </button>
      </footer>
    </Dialog>
  );
}
