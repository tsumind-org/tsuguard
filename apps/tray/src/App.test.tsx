import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import type { Api } from "./api";
import { createMockApi } from "./mockApi";

function setup(api: Api = createMockApi()) {
  const user = userEvent.setup();
  render(<App api={api} />);
  return { user, api };
}

describe("khay Tsu Guard", () => {
  beforeAll(() => {
    // jsdom chưa có showModal.
    HTMLDialogElement.prototype.showModal ??= function showModal(this: HTMLDialogElement) {
      this.setAttribute("open", "");
    };
  });

  // Bộ lọc/giao diện được lưu vào localStorage: mỗi test bắt đầu sạch để không phụ thuộc thứ tự.
  beforeEach(() => localStorage.clear());

  it("hiện cảnh báo đang mở, phân trang 10 bản ghi mặc định", async () => {
    const { user } = setup();
    const list = await screen.findByRole("list", { name: "Danh sách cảnh báo" });
    // 3 cảnh báo đầu mở + 5 cảnh báo chẵn mở (4,6,8,10,12,14 ⇒ 6) = 9 ⇒ một trang.
    expect(within(list).getAllByRole("listitem")).toHaveLength(9);
    expect(screen.getByText("Đang bảo vệ")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /Đang mở/ })).toHaveAttribute("aria-selected", "true");
    await user.click(screen.getByRole("tab", { name: /Tất cả/ }));
    expect(within(list).getAllByRole("listitem")).toHaveLength(10);
    expect(screen.getByText("1-10 / 14 cảnh báo")).toBeInTheDocument();
    expect(screen.getByLabelText("Số bản ghi")).toHaveValue("10");
  });

  it("daemon lỗi: khối lỗi + Thử lại đọc lại được dữ liệu, không kèm lời 'không có cảnh báo'", async () => {
    const api = createMockApi({ state: "error" });
    const good = createMockApi();
    const { user } = setup(api);
    const block = await screen.findByRole("alert");
    expect(within(block).getByRole("heading", { name: "Không đọc được dữ liệu từ daemon" })).toBeInTheDocument();
    expect(screen.queryByText("Không có cảnh báo nào đang mở")).not.toBeInTheDocument();
    vi.spyOn(api, "alerts").mockImplementation(good.alerts);
    vi.spyOn(api, "status").mockImplementation(good.status);
    await user.click(within(block).getByRole("button", { name: "Thử lại" }));
    expect(await screen.findByRole("list", { name: "Danh sách cảnh báo" })).toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("rỗng: lời riêng theo bộ lọc; đang tải: khung chờ aria-busy", async () => {
    const { user } = setup(createMockApi({ state: "empty" }));
    expect(await screen.findByRole("heading", { name: "Không có cảnh báo nào đang mở" })).toBeInTheDocument();
    await user.click(screen.getByRole("tab", { name: /Đã xử lý/ }));
    expect(screen.getByRole("heading", { name: "Chưa xử lý cảnh báo nào" })).toBeInTheDocument();
    cleanup();
    setup(createMockApi({ state: "loading" }));
    expect(document.querySelector("[aria-busy='true']")).not.toBeNull();
    expect(screen.getByText("Đang tải cảnh báo…")).toBeInTheDocument();
  });

  it("đổi Sáng/Tối đổi cả thanh tiêu đề cửa sổ; Hệ thống ⇒ để Windows quyết", async () => {
    const api = createMockApi();
    const spy = vi.spyOn(api, "setWindowTheme");
    const { user } = setup(api);
    await screen.findByRole("list", { name: "Danh sách cảnh báo" });
    await user.selectOptions(screen.getByLabelText("Giao diện"), "dark");
    expect(spy).toHaveBeenLastCalledWith("dark");
    await user.selectOptions(screen.getByLabelText("Giao diện"), "system");
    expect(spy).toHaveBeenLastCalledWith(null);
  });

  it("không bao giờ hiện giá trị secret: chỉ bản che", async () => {
    setup();
    await screen.findByRole("list", { name: "Danh sách cảnh báo" });
    expect(document.body.textContent).toContain("ghp_…[40]");
    expect(document.body.textContent).not.toMatch(/ghp_[A-Za-z0-9]{36}/);
  });

  it("thêm .gitignore gọi daemon theo id và báo kết quả", async () => {
    const api = createMockApi();
    const spy = vi.spyOn(api, "addGitignore");
    const { user } = setup(api);
    const first = (await screen.findAllByRole("button", { name: "Thêm vào .gitignore" }))[0];
    if (!first) throw new Error("thiếu nút");
    await user.click(first);
    expect(spy).toHaveBeenCalledWith(1);
    expect(await screen.findByText(/Đã ghi config-1\.js vào/)).toBeInTheDocument();
  });

  it("dương tính giả cần xác nhận; Huỷ không gọi daemon", async () => {
    const api = createMockApi();
    const spy = vi.spyOn(api, "markFalsePositive");
    const { user } = setup(api);
    const button = (await screen.findAllByRole("button", { name: "Dương tính giả" }))[0];
    if (!button) throw new Error("thiếu nút");
    await user.click(button);
    const dialog = screen.getByRole("dialog", { name: "Đánh dấu dương tính giả?" });
    await user.click(within(dialog).getByRole("button", { name: "Huỷ" }));
    expect(spy).not.toHaveBeenCalled();
    await user.click(button);
    await user.click(screen.getByRole("button", { name: "Đánh dấu dương tính giả" }));
    expect(spy).toHaveBeenCalledWith(1);
  });

  it("trang thu hồi: lấy URL theo mã nhà cung cấp, hiện modal xác nhận, chỉ mở khi bấm nút chính (đúng một lần)", async () => {
    const api = createMockApi();
    const guideUrl = vi.spyOn(api, "guideUrl");
    const open = vi.spyOn(api, "openExternal");
    const { user } = setup(api);
    const guide = (await screen.findAllByRole("button", { name: /Thu hồi tại GitHub/ }))[0];
    if (!guide) throw new Error("thiếu nút");
    await user.click(guide);
    expect(guideUrl).toHaveBeenCalledWith("github");
    // (a) modal hiện, CHƯA gọi mở URL; focus mặc định ở Huỷ; vai trò alertdialog.
    const dialog = await screen.findByRole("alertdialog", { name: "Mở trang thu hồi khoá trên github.com?" });
    expect(open).not.toHaveBeenCalled();
    expect(within(dialog).getByRole("button", { name: "Huỷ" })).toHaveFocus();
    expect(within(dialog).getByText("github.com", { selector: "strong" })).toBeInTheDocument();
    expect(dialog).toHaveAccessibleDescription(expect.stringContaining("https://github.com/settings/tokens"));
    // (c) bấm nút chính ⇒ mở đúng một lần với chuỗi đã tuần tự hoá lại.
    await user.click(within(dialog).getByRole("button", { name: "Mở trang thu hồi khoá" }));
    expect(open).toHaveBeenCalledTimes(1);
    expect(open).toHaveBeenCalledWith("https://github.com/settings/tokens");
  });

  it("modal mở ra ngoài: Huỷ và Esc đều không mở", async () => {
    const api = createMockApi();
    const open = vi.spyOn(api, "openExternal");
    const { user } = setup(api);
    const guide = (await screen.findAllByRole("button", { name: /Thu hồi tại GitHub/ }))[0];
    if (!guide) throw new Error("thiếu nút");
    await user.click(guide);
    const dialog = await screen.findByRole("alertdialog");
    await user.click(within(dialog).getByRole("button", { name: "Huỷ" }));
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    await user.click(guide);
    // jsdom không tự phát `cancel` khi nhấn Esc: giả lập đúng sự kiện trình duyệt gửi cho <dialog>.
    fireEvent(await screen.findByRole("alertdialog"), new Event("cancel", { cancelable: true }));
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(open).not.toHaveBeenCalled();
  });

  it("URL ngoài danh sách trắng ⇒ không modal, không mở, có thông báo", async () => {
    const api = createMockApi();
    vi.spyOn(api, "guideUrl").mockResolvedValue("https://tsumind.com.evil.vn/");
    const open = vi.spyOn(api, "openExternal");
    const { user } = setup(api);
    const guide = (await screen.findAllByRole("button", { name: /Thu hồi tại GitHub/ }))[0];
    if (!guide) throw new Error("thiếu nút");
    await user.click(guide);
    expect(await screen.findByText("Liên kết không nằm trong danh sách được phép.")).toBeInTheDocument();
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(open).not.toHaveBeenCalled();
  });

  it("Giới thiệu ⇒ Ủng hộ (nguyên văn) ⇒ modal xác nhận tới tsumind.com, không tự bật", async () => {
    const api = createMockApi();
    const open = vi.spyOn(api, "openExternal");
    const { user } = setup(api);
    await screen.findAllByRole("button", { name: "Thu hồi tại GitHub (mở trang chính thức)" });
    expect(screen.queryByText("Ủng hộ tính năng mới")).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Giới thiệu" }));
    const about = await screen.findByRole("dialog", { name: "Giới thiệu Tsu Guard" });
    await user.click(within(about).getByRole("button", { name: /Ủng hộ/ }));
    const support = await screen.findByRole("dialog", { name: "Ủng hộ tính năng mới" });
    expect(within(support).getByText(/mọi tính năng vẫn miễn phí cho tất cả mọi người/)).toBeInTheDocument();
    expect(within(support).getByText("Kênh ủng hộ được công bố duy nhất tại tsumind.com.")).toBeInTheDocument();
    await user.click(within(support).getByRole("button", { name: "Mở trang ủng hộ" }));
    const confirm = await screen.findByRole("alertdialog", { name: "Mở trang ủng hộ trên tsumind.com?" });
    expect(open).not.toHaveBeenCalled();
    await user.click(within(confirm).getByRole("button", { name: "Mở trang ủng hộ" }));
    expect(open).toHaveBeenCalledWith("https://tsumind.com/ung-ho?app=tsuguard");
  });

  it("daemon không chạy ⇒ thông báo rõ, không sập", async () => {
    const api = createMockApi();
    api.alerts = () => Promise.reject("Không kết nối được daemon Tsu Guard");
    setup(api);
    expect(await screen.findByRole("alert")).toHaveTextContent("Không kết nối được daemon");
    expect(screen.getByText("Daemon không chạy")).toBeInTheDocument();
  });

  it("lỗi từ daemon khi thao tác được báo lại", async () => {
    const api = createMockApi();
    api.addGitignore = () => Promise.reject("tệp nằm ngoài repo sau khi giải symlink - từ chối");
    const { user } = setup(api);
    const first = (await screen.findAllByRole("button", { name: "Thêm vào .gitignore" }))[0];
    if (!first) throw new Error("thiếu nút");
    await user.click(first);
    await waitFor(() => expect(screen.getByText(/Không thực hiện được: tệp nằm ngoài repo/)).toBeInTheDocument());
  });
  describe("quyền riêng tư: clipboard (S6)", () => {
    it("mặc định tắt; không bật được khi chưa tick đồng ý", async () => {
      const api = createMockApi();
      const spy = vi.spyOn(api, "setConsent");
      const { user } = setup(api);
      const panel = await screen.findByRole("region", { name: "Quyền riêng tư" });
      expect(within(panel).getByText("Đang tắt")).toBeInTheDocument();
      await user.click(within(panel).getByRole("button", { name: "Bật theo dõi clipboard…" }));
      const dialog = screen.getByRole("dialog", { name: "Bật theo dõi clipboard?" });
      const confirm = within(dialog).getByRole("button", { name: "Đồng ý và bật" });
      expect(confirm).toBeDisabled();
      await user.click(confirm);
      expect(spy).not.toHaveBeenCalled();
      // Huỷ ⇒ vẫn tắt, không gọi daemon.
      await user.click(within(dialog).getByRole("button", { name: "Huỷ" }));
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      expect(spy).not.toHaveBeenCalled();
    });

    it("tick đồng ý ⇒ gửi đúng phiên bản văn bản; tắt lại không cần phiên bản", async () => {
      const api = createMockApi();
      const spy = vi.spyOn(api, "setConsent");
      const { user } = setup(api);
      const panel = await screen.findByRole("region", { name: "Quyền riêng tư" });
      await user.click(within(panel).getByRole("button", { name: "Bật theo dõi clipboard…" }));
      const dialog = screen.getByRole("dialog", { name: "Bật theo dõi clipboard?" });
      expect(dialog.textContent).toContain("không");
      expect(dialog.textContent).toContain("Gửi bất cứ thứ gì ra khỏi máy");
      await user.click(within(dialog).getByRole("checkbox", { name: /Tôi đã đọc và đồng ý/ }));
      await user.click(within(dialog).getByRole("button", { name: "Đồng ý và bật" }));
      expect(spy).toHaveBeenCalledWith("clipboard", true, 1);
      expect(await within(panel).findByText("Đang bật")).toBeInTheDocument();
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      await user.click(within(panel).getByRole("button", { name: "Tắt theo dõi clipboard" }));
      expect(spy).toHaveBeenLastCalledWith("clipboard", false, undefined);
      expect(await within(panel).findByText("Đang tắt")).toBeInTheDocument();
    });

    it("daemon từ chối (văn bản cũ) ⇒ báo lỗi, giữ trạng thái tắt", async () => {
      const api = createMockApi();
      vi.spyOn(api, "setConsent").mockRejectedValue("văn bản đồng ý đã cũ (phiên bản 1, hiện hành 2)");
      const { user } = setup(api);
      const panel = await screen.findByRole("region", { name: "Quyền riêng tư" });
      await user.click(within(panel).getByRole("button", { name: "Bật theo dõi clipboard…" }));
      const dialog = screen.getByRole("dialog", { name: "Bật theo dõi clipboard?" });
      await user.click(within(dialog).getByRole("checkbox"));
      await user.click(within(dialog).getByRole("button", { name: "Đồng ý và bật" }));
      expect(await screen.findByText(/Không đổi được quyền: văn bản đồng ý đã cũ/)).toBeInTheDocument();
      expect(within(panel).getByText("Đang tắt")).toBeInTheDocument();
    });

    it("daemon cũ không có lệnh đồng ý ⇒ ẩn mục riêng tư, cảnh báo vẫn hiện", async () => {
      const api = createMockApi();
      vi.spyOn(api, "consent").mockRejectedValue("yêu cầu không hợp lệ");
      setup(api);
      await screen.findByRole("list", { name: "Danh sách cảnh báo" });
      await waitFor(() => expect(api.consent).toHaveBeenCalled());
      expect(screen.queryByRole("region", { name: "Quyền riêng tư" })).not.toBeInTheDocument();
    });
  });

  it("bộ lọc cảnh báo giữ qua lần mở lại (khay tự mở lại sau cập nhật)", async () => {
    localStorage.removeItem("tsumind.tsuguard.filter");
    const { user } = setup();
    await user.click(await screen.findByRole("tab", { name: /Đã xử lý/ }));
    cleanup();
    setup();
    expect(await screen.findByRole("tab", { name: /Đã xử lý/ })).toHaveAttribute("aria-selected", "true");
    localStorage.removeItem("tsumind.tsuguard.filter");
  });
});
