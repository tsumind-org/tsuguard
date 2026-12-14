import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import type { Api } from "./api";
import { MIN_PASSWORD, passwordLength } from "./Gate";
import { createMockApi, mockGate } from "./mockApi";
import type { UpdateProgress, UpdateResult } from "./types";

/** Bảng nguyên văn APP_INTEGRITY 2.2 của bộ quy ước (cùng nguồn mà test Rust `lock_text_in` đối chiếu). */
function standardRow(label: string): [string, string] {
  const doc = readFileSync(resolve(__dirname, "../../../.standards/docs/APP_INTEGRITY.md"), "utf8");
  const section = doc.slice(doc.indexOf("### 2.2."), doc.indexOf("### 2.3."));
  const line = section
    .split("\n")
    .map((l) => l.trim())
    .find((l) => l.startsWith(`| ${label} |`));
  if (!line) throw new Error(`thiếu dòng ${label}`);
  const cells = line
    .replace(/^\||\|$/g, "")
    .split("|")
    .map((c) => c.trim());
  const sub = (s: string) => s.replaceAll("{mới}", "26.12.1501").replaceAll("{cũ}", "26.12.0101");
  return [sub(cells[1] ?? ""), sub(cells[2] ?? "")];
}

function setup(api: Api) {
  const user = userEvent.setup();
  render(<App api={api} />);
  return { user, api };
}

describe("PK4: modal khoá + xuất dữ liệu", () => {
  beforeAll(() => {
    HTMLDialogElement.prototype.showModal ??= function showModal(this: HTMLDialogElement) {
      this.setAttribute("open", "");
    };
    HTMLDialogElement.prototype.close ??= function close(this: HTMLDialogElement) {
      this.removeAttribute("open");
      this.dispatchEvent(new Event("close"));
    };
  });

  it("bản kê giả của giao diện khớp nguyên văn bảng APP_INTEGRITY 2.2 (vi + en)", () => {
    const vi = mockGate("warning", "vi").lock;
    const en = mockGate("warning", "en").lock;
    for (const [label, key] of [
      ["Tiêu đề", "title"],
      ["Thân", "body"],
      ["Nút chính", "update_now"],
      ["Nút phụ", "export"],
    ] as const) {
      const [wantVi, wantEn] = standardRow(label);
      expect(vi?.[key]).toBe(wantVi);
      expect(en?.[key]).toBe(wantEn);
    }
  });

  it("cổng không khoá ⇒ không có modal khoá", async () => {
    setup(createMockApi());
    await screen.findByRole("list", { name: "Danh sách cảnh báo" });
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
  });

  it("cổng khoá ⇒ modal phủ cửa sổ sản phẩm, nội dung nguyên văn, đúng hai nút, focus ở nút chính", async () => {
    setup(createMockApi({ gate: "warning" }));
    const dialog = await screen.findByRole("alertdialog");
    const lock = mockGate("warning", "vi").lock;
    expect(dialog).toHaveAttribute("aria-modal", "true");
    expect(dialog).toHaveAttribute("lang", "vi");
    expect(dialog).toHaveAccessibleName(lock?.title ?? "");
    expect(dialog).toHaveAccessibleDescription(lock?.body ?? "");
    const buttons = within(dialog).getAllByRole("button");
    expect(buttons.map((b) => b.textContent)).toEqual(["Cập nhật ngay", "Xuất dữ liệu"]);
    await waitFor(() => expect(buttons[0]).toHaveFocus());
  });

  it("tiếng Anh theo ngôn ngữ hệ thống", async () => {
    setup(createMockApi({ gate: "critical", lang: "en" }));
    const dialog = await screen.findByRole("alertdialog", { name: "Update required" });
    expect(dialog).toHaveAccessibleDescription(mockGate("critical", "en").lock?.body ?? "");
    expect(within(dialog).getAllByRole("button").map((b) => b.textContent)).toEqual(["Update now", "Export data"]);
  });

  it("trong cửa sổ không gỡ được modal: Esc bị chặn, bị đóng thì mở lại; Tab bị bẫy trong modal", async () => {
    const { user } = setup(createMockApi({ gate: "warning" }));
    const dialog = await screen.findByRole("alertdialog");
    const cancel = new Event("cancel", { cancelable: true });
    dialog.dispatchEvent(cancel);
    expect(cancel.defaultPrevented).toBe(true);
    await user.keyboard("{Escape}");
    expect(dialog).toHaveAttribute("open");
    // Trình duyệt vẫn đóng (CloseWatcher) ⇒ mở lại ngay.
    (dialog as HTMLDialogElement).close();
    expect(dialog).toHaveAttribute("open");
    const [primary, secondary] = within(dialog).getAllByRole("button");
    secondary?.focus();
    await user.tab();
    expect(primary).toHaveFocus();
    await user.tab({ shift: true });
    expect(secondary).toHaveFocus();
  });

  it("Cập nhật ngay lỗi ⇒ một câu + Thử lại + Tải thủ công; KHÔNG tự mở trình duyệt", async () => {
    const api = createMockApi({ gate: "warning" });
    const spy = vi.spyOn(api, "updateNow");
    const open = vi.spyOn(api, "openExternal");
    const { user } = setup(api);
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Cập nhật ngay" }));
    expect(spy).toHaveBeenCalledTimes(1);
    expect(await within(dialog).findByText("Bản này chưa tự cập nhật được. Hãy tải bản mới thủ công.")).toBeInTheDocument();
    expect(open).not.toHaveBeenCalled();
    const retry = within(dialog).getByRole("button", { name: "Thử lại" });
    expect(retry).toHaveFocus();
    await user.click(within(dialog).getByRole("button", { name: "Tải thủ công" }));
    // Tải thủ công cũng qua modal xác nhận: chưa mở cho tới khi bấm nút chính.
    const confirm = await screen.findByRole("alertdialog", { name: "Mở trang tải về trên github.com?" });
    expect(open).not.toHaveBeenCalled();
    await user.click(within(confirm).getByRole("button", { name: "Mở trang tải về" }));
    expect(open).toHaveBeenCalledTimes(1);
    expect(open).toHaveBeenCalledWith("https://github.com/tsumind-org/tsuguard/releases/latest");
    await waitFor(() => expect(screen.queryByRole("alertdialog", { name: /Mở trang tải về/ })).not.toBeInTheDocument());
    await user.click(retry);
    expect(spy).toHaveBeenCalledTimes(2);
    // Modal vẫn khoá suốt luồng.
    expect(dialog).toHaveAttribute("open");
  });

  it("Tiến trình % + dung lượng + Huỷ ⇒ về modal, không đổi gì", async () => {
    const api = createMockApi({ gate: "warning" });
    let emit: (ev: UpdateProgress) => void = () => {};
    let finish: (r: UpdateResult) => void = () => {};
    vi.spyOn(api, "onUpdateProgress").mockImplementation((listener) => {
      emit = listener;
      return Promise.resolve(() => {});
    });
    vi.spyOn(api, "updateNow").mockImplementation(() => new Promise((resolve) => (finish = resolve)));
    const cancel = vi.spyOn(api, "cancelUpdate").mockImplementation(() => {
      finish({ mode: "error", kind: "cancelled", manual_url: "https://github.com/tsumind-org/tsuguard/releases/latest" });
      return Promise.resolve();
    });
    const { user } = setup(api);
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Cập nhật ngay" }));
    await act(async () => emit({ event: "progress", stage: "downloading", done: 5 * 1024 * 1024, total: 10 * 1024 * 1024 }));
    const bar = within(dialog).getByRole("progressbar", { name: "Tiến trình tải bản mới" });
    expect(bar).toHaveAttribute("value", "50");
    expect(within(dialog).getByText("50% · 5.0 / 10.0 MB")).toBeInTheDocument();
    expect(within(dialog).getByRole("button", { name: "Xuất dữ liệu" })).toBeDisabled();
    await user.click(within(dialog).getByRole("button", { name: "Huỷ" }));
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(await within(dialog).findByText("Đã huỷ cập nhật. Chưa có gì thay đổi.")).toBeInTheDocument();
    expect(within(dialog).queryByRole("progressbar")).toBeNull();
    expect(within(dialog).getByRole("button", { name: "Cập nhật ngay" })).toBeEnabled();
    expect(dialog).toHaveAttribute("open");
  });

  it("Gói đạt kiểm ⇒ báo đang cài, tự mở lại; mở lại sau lần cài hỏng ⇒ báo ngay", async () => {
    const api = createMockApi({ gate: "warning" });
    vi.spyOn(api, "updateNow").mockResolvedValue({ mode: "handoff" });
    const { user } = setup(api);
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Cập nhật ngay" }));
    expect(await within(dialog).findByText(/Tsu Guard sẽ tự mở lại/)).toBeInTheDocument();
    expect(within(dialog).getByRole("button", { name: "Cập nhật ngay" })).toBeDisabled();
    cleanup();

    const again = createMockApi({ gate: "warning" });
    vi.spyOn(again, "updateFailedBefore").mockResolvedValue(true);
    setup(again);
    const d2 = await screen.findByRole("alertdialog");
    expect(await within(d2).findByText(/Cài bản mới chưa thành công/)).toBeInTheDocument();
    expect(within(d2).getByRole("button", { name: "Tải thủ công" })).toBeInTheDocument();
  });

  it("Xuất dữ liệu từ modal: mật khẩu ngắn/lệch bị chặn, đúng ⇒ gửi một lần rồi xoá ô nhập", async () => {
    const api = createMockApi({ gate: "warning" });
    const spy = vi.spyOn(api, "exportData");
    const { user } = setup(api);
    const lock = await screen.findByRole("alertdialog");
    await user.click(within(lock).getByRole("button", { name: "Xuất dữ liệu" }));
    const dialog = await screen.findByRole("dialog", { name: "Xuất dữ liệu" });
    const pw = within(dialog).getByLabelText("Mật khẩu");
    const again = within(dialog).getByLabelText("Nhập lại mật khẩu");
    expect(pw).toHaveFocus();
    expect(within(dialog).getByText(/Dữ liệu của Tsu Guard trong WSL xuất riêng/)).toBeInTheDocument();
    const submit = within(dialog).getByRole("button", { name: "Chọn nơi lưu và xuất…" });

    await user.type(pw, "ngan");
    await user.click(submit);
    expect(await within(dialog).findByRole("alert")).toHaveTextContent(`ít nhất ${MIN_PASSWORD} ký tự`);
    expect(pw).toHaveAttribute("aria-invalid", "true");

    await user.clear(pw);
    await user.type(pw, "mat-khau-thu-NOT-REAL");
    await user.type(again, "mat-khau-khac-NOT-REAL");
    await user.click(submit);
    expect(within(dialog).getByRole("alert")).toHaveTextContent("không khớp");
    expect(spy).not.toHaveBeenCalled();

    await user.clear(again);
    await user.type(again, "mat-khau-thu-NOT-REAL");
    await user.click(submit);
    expect(spy).toHaveBeenCalledWith("mat-khau-thu-NOT-REAL");
    expect(await within(dialog).findByText(/Đã xuất 3 tệp .*đã mã hoá/)).toBeInTheDocument();
    expect(pw).toHaveValue("");
    expect(again).toHaveValue("");

    await user.click(within(dialog).getByRole("button", { name: "Đóng" }));
    expect(screen.queryByRole("dialog", { name: "Xuất dữ liệu" })).not.toBeInTheDocument();
    // Về lại modal khoá - vẫn khoá.
    expect(within(lock).getByRole("button", { name: "Xuất dữ liệu" })).toHaveFocus();
    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
  });

  it("bỏ mã hoá ⇒ cảnh báo rõ, gửi null; huỷ hộp chọn nơi lưu ⇒ báo chưa ghi gì", async () => {
    const api = createMockApi();
    const spy = vi.spyOn(api, "exportData");
    const { user } = setup(api);
    await user.click(await screen.findByRole("button", { name: "Xuất dữ liệu…" }));
    const dialog = await screen.findByRole("dialog", { name: "Xuất dữ liệu" });
    await user.click(within(dialog).getByRole("checkbox", { name: /Mã hoá bằng mật khẩu/ }));
    expect(within(dialog).getByRole("alert")).toHaveTextContent("KHÔNG được mã hoá");
    expect(within(dialog).queryByLabelText("Mật khẩu")).not.toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Chọn nơi lưu và xuất…" }));
    expect(spy).toHaveBeenCalledWith(null);
    expect(await within(dialog).findByText(/KHÔNG mã hoá/)).toBeInTheDocument();

    spy.mockResolvedValueOnce({ cancelled: true });
    await user.click(within(dialog).getByRole("button", { name: "Chọn nơi lưu và xuất…" }));
    expect(await within(dialog).findByText(/chưa ghi tệp nào/)).toBeInTheDocument();
  });

  it("lỗi từ CLI hiện trong hộp, Esc đóng hộp xuất (không phải khoá)", async () => {
    const api = createMockApi();
    vi.spyOn(api, "exportData").mockRejectedValueOnce("mật khẩu quá yếu");
    const { user } = setup(api);
    await user.click(await screen.findByRole("button", { name: "Xuất dữ liệu…" }));
    const dialog = await screen.findByRole("dialog", { name: "Xuất dữ liệu" });
    await user.type(within(dialog).getByLabelText("Mật khẩu"), "mat-khau-thu-NOT-REAL");
    await user.type(within(dialog).getByLabelText("Nhập lại mật khẩu"), "mat-khau-thu-NOT-REAL");
    await user.click(within(dialog).getByRole("button", { name: "Chọn nơi lưu và xuất…" }));
    expect(await within(dialog).findByText("Không xuất được: mật khẩu quá yếu")).toBeInTheDocument();
    fireEvent(dialog, new Event("cancel", { cancelable: true }));
    expect(screen.queryByRole("dialog", { name: "Xuất dữ liệu" })).not.toBeInTheDocument();
  });

  it("đếm độ dài mật khẩu như CLI (NFKC, theo điểm mã)", () => {
    expect(passwordLength("ｍａｔｋｈａｕ１２")).toBe(9);
    expect(passwordLength("🔑🔑🔑")).toBe(3);
    expect(passwordLength("é")).toBe(1);
  });
});
