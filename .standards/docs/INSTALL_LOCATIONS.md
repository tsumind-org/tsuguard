# VỊ TRÍ CÀI ĐẶT VÀ DỮ LIỆU CHUẨN (v1.4.2)

> **Bắt buộc cho mọi phần mềm, app, trò chơi, công cụ chạy trên máy người dùng của hệ TsuMIND** (chủ dự án 02/12/2026, quyết định
> D-NB3 phiếu `20261202-NB1`, Phase CN2, bộ quy ước v13.22.0). Mục tiêu: mọi sản phẩm cài ở **cùng một kiểu chỗ** trên ổ hệ thống, theo
> vị trí mặc định của hệ điều hành, **theo người dùng** (không quyền quản trị), và dữ liệu **không bao giờ** tự rơi lên đám mây.
> Ký hiệu `MUST`/`SHOULD`/`MAY` theo RFC 2119.
> Liên quan: [`APP_INTEGRITY.md`](APP_INTEGRITY.md) mục 2.7 (cập nhật một chạm) + 8.1 (`install_scope`),
> [ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md) (dữ liệu tuyệt đối ở thiết bị), [ADR-0009](adr/0009-thu-tu-nen-tang-website-windows-android.md)
> (thứ tự nền tảng), [`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md) mục 0.5-0.5.1 (đổi định danh quyết định thư mục),
> [`PACKAGING.md`](PACKAGING.md), [`NAMING_CONVENTION.md`](NAMING_CONVENTION.md).

> **v1.4.2** (15/12/2026, bộ quy ước v13.95.2, mẫu tsufiles LO-0040 PR #324, chủ dự án duyệt bổ sung): mục 1B điểm 5 thành mẫu
> đầy đủ "thư mục chỉ quản trị ghi" (thứ tự nâng quyền, OWNER RIGHTS, chủ sở hữu Administrators cho cả tệp chép vào, kiểm thư mục trống).

> **v1.4.1** (15/12/2026, bộ quy ước v13.95.1, kinh nghiệm LO-0040 từ tsufiles, AKB `LES-20261215-0818-5990`): bỏ ví dụ sai
> `%ProgramData%\TsuMIND\<Sp>` ở 1A.5 - người dùng thường TẠO TRƯỚC được thư mục con của `%ProgramData%` và làm chủ nó; thêm 1B điểm 5.

> **v1.4.0** (15/12/2026, bộ quy ước v13.95.0, phiếu XD-0066 + XD-0066-BS1 từ tsucwico): mục 1A nhận dạng nâng quyền thứ hai - **tự mở
> lại bằng `runas` theo yêu cầu** (`admin_required.elevation`), nhận **Tauri NSIS `perMachine`**, mẫu cập nhật Tauri cài theo máy **chặn hẳn
> TOCTOU** (không dùng `Update::install()`, chạy gói khi còn giữ handle trong thư mục chỉ quản trị ghi); mục 1B MỚI - mọi lời nâng quyền
> (manifest hay `runas`) chỉ nhắm tệp ở thư mục chỉ quản trị ghi được (rà toàn hệ 15/12: tsudisk, tsuswico, tsufiles có phiếu `LO`).

> **v1.3.0** (12/12/2026, bộ quy ước v13.89.0, phiếu XD-0059 từ tsuswico): mục 1A **ngoại lệ có điều kiện** - tệp chạy tự đòi quyền quản
> trị (`requireAdministrator`) cài theo máy vào Program Files (`install_scope: "per-machine"` + `admin_required`), vì đặt tệp tự nâng quyền
> vào thư mục người dùng ghi được là lỗ hổng leo thang quyền; cổng `check-install-update.sh` đảo kiểm B/C/D cho ca này.

> **v1.2.0** (09/12/2026, bộ quy ước v13.70.0, phiếu KN-0049 từ lotus-share): **chỉ đạo chủ dự án 09/12/2026** - mọi phần mềm/app/công cụ
> của hệ TsuMIND cài, lưu và cập nhật ở **chỗ thống nhất mang tên `TsuMIND`** để không xung đột với phần mềm khác; mọi lập trình viên/agent
> tuân thủ tuyệt đối. Thư mục chương trình + lối tắt Start Menu từ `SHOULD` lên `MUST` với công cụ đặt được (Inno Setup, NSIS, WiX, Tauri NSIS);
> cổng **chặn phát hành** `check-install-update.sh` (mục 7).

> **v1.1.0** (04/12/2026, bộ quy ước v13.24.0, phiếu XD-0001 từ tsuguard - phương án A): mục 5 - gốc `~/.config/tsumind/` dùng chung
> với tệp `*.env` thông tin xác thực của MÁY AGENT (`SECURITY_BASELINE.md` 12.6); sản phẩm chỉ đọc/ghi/xuất thư mục con `<sp>/` của mình.

## Mục lục

1. [Luật cứng](#1-luật-cứng)
2. [Bảng vị trí chuẩn](#2-bảng-vị-trí-chuẩn)
3. [Theo công cụ đóng gói](#3-theo-công-cụ-đóng-gói)
4. [Cấm](#4-cấm)
5. [Quyền thư mục, bí mật, sao lưu đám mây](#5-quyền-thư-mục-bí-mật-sao-lưu-đám-mây)
6. [Đổi vị trí của app đã phát hành](#6-đổi-vị-trí-của-app-đã-phát-hành)
7. [Kiểm thử và khai báo](#7-kiểm-thử-và-khai-báo)

## 1. Luật cứng

1. **Cài theo người dùng** (`MUST`, mọi máy tính): không Program Files, không `/usr`, không `/Applications` hệ thống bắt quyền quản trị,
   không UAC/sudo khi cài hay khi cập nhật. Khai `install_scope: "per-user"` ở `app-integrity.json` (`APP_INTEGRITY.md` mục 8.1).
2. **Dữ liệu người dùng ở đúng thư mục dữ liệu của hệ điều hành** theo bảng mục 2 (`MUST`), trên ổ hệ thống, chỉ người dùng hiện tại đọc
   được.
3. **Tách ba loại**: chương trình (thay được khi cập nhật), dữ liệu người dùng (giữ qua mọi bản), bộ đệm/nhật ký (xoá được bất cứ lúc
   nào). Cập nhật/gỡ chương trình `MUST NOT` xoá dữ liệu người dùng (gỡ cài đặt MAY hỏi "xoá cả dữ liệu?", mặc định KHÔNG xoá).
4. **Tên thư mục hiển thị** `TsuMIND`, sản phẩm `<Sp>` = tên chuẩn viết liền theo `NAMING_CONVENTION.md` (vd. `TsuCwico`, `TsuTramon`);
   dạng chữ thường `tsumind`/`<sp>` ở nơi hệ điều hành quen chữ thường (Linux, định danh reverse-DNS `com.tsumind.<sp>`).
5. **Thống nhất `TsuMIND`** (`MUST`, chỉ đạo chủ dự án 09/12/2026): chương trình, dữ liệu, bộ đệm, lối tắt đều nằm dưới một thư mục/nhóm
   tên `TsuMIND` theo bảng mục 2 - không thư mục mang tên riêng sản phẩm ở gốc Program Files/AppData/Start Menu. Ngoại lệ duy nhất: công cụ
   đóng gói không cho đặt (mục 3 cột "Ngoại lệ"), ghi lý do trong `docs/ARCHITECTURE.md`.
6. Tệp người dùng **tự chọn** lưu/xuất (hộp chọn tệp) theo lựa chọn của họ - luật này chỉ áp cho chỗ app tự chọn.

### 1A. Ngoại lệ: tệp chạy đòi quyền quản trị (`MUST` theo điều kiện, từ v1.3.0, phiếu XD-0059)

Lý do: tệp chạy tự xin quyền quản trị (UAC) mà nằm trong thư mục người dùng ghi được (`%LOCALAPPDATA%\Programs`) cho mã độc quyền thường
thay tệp (hoặc tệp luật/cấu hình nó nạp), rồi chờ lần UAC kế ⇒ **leo thang quyền**. Program Files chỉ quản trị viên ghi nên không có lỗ hổng
đó. Giữ luật 1 máy móc ở ca này là làm yếu bảo mật (`SECURITY_BASELINE.md` mục 12.4), nên luật 1 có ngoại lệ **hẹp** sau.

1. **Điều kiện** (`MUST` đủ cả): (a) tệp chạy của sản phẩm đòi quyền quản trị theo MỘT trong hai dạng:
   - (a1) `*.manifest` (do git theo dõi, được tệp dựng `csproj`/`.props`/`.rc`/`build.rs`/`Cargo.toml`/CMake tham chiếu bằng ĐƯỜNG DẪN của chính
     tệp đó, không tính chú thích) có đúng MỘT thẻ `requestedExecutionLevel` nằm ở `trustInfo/security/requestedPrivileges` với
     `level="requireAdministrator"` (cổng đọc XML thật);
   - (a2) (từ v1.4.0, XD-0066) app chạy quyền thường và **tự mở lại chính tệp chạy bằng quyền quản trị khi người dùng chọn thao tác cần
     quyền** (`ShellExecute(Ex)W` động từ `runas`, `Process.Start` `Verb = "runas"`, `Start-Process -Verb RunAs`): tệp mã gọi lời nâng quyền
     đó do git theo dõi và chứa lời gọi thật (không tính chú thích) - cổng kiểm;
   (b) chỉ Windows (`platforms` = `["windows"]`);
   (c) sản phẩm KHÔNG có lõi nâng quyền tách riêng thay được (nếu tách được: lõi nâng quyền ký, đặt Program Files, lớp ngoài cập nhật theo
   người dùng - làm theo ADR của sản phẩm, vẫn đạt luật 1). Ghi lý do trong `docs/ARCHITECTURE.md`.
2. **Khai** ở `app-integrity.json`: `"install_scope": "per-machine"` + `"admin_required": {"reason": "<lý do>", "manifest": "<đường dẫn manifest trong repo>"}`
   (a1), hoặc `"admin_required": {"reason": "<lý do>", "elevation": "runas-theo-yeu-cau", "source": "<tệp mã gọi runas>"}` (a2).
   Cổng đọc chính tệp khai, không có `requireAdministrator`/lời gọi `runas` ⇒ TRƯỢT (không tự khai suông để thoát luật 1).
3. **Cài đặt**: thư mục chương trình `%ProgramFiles%\TsuMIND\<Sp>` (vẫn nhóm `TsuMIND`, luật 5); bộ cài Inno `PrivilegesRequired=admin` +
   `DefaultDirName={autopf}\TsuMIND\<Sp>` hoặc `{commonpf64}` (không `PrivilegesRequiredOverridesAllowed`), lối tắt `{commonprograms}\TsuMIND\...`
   hoặc `{group}`; NSIS `RequestExecutionLevel admin` + `InstallDir "$PROGRAMFILES64\TsuMIND\<Sp>"`; WiX `Scope="perMachine"` +
   `ProgramFiles64Folder` (chỉ 64-bit, không `LocalAppDataFolder`/`ProgramFilesFolder`). **`MUST NOT` nới ACL** thư mục chương trình (kể cả
   thư mục con mà tiến trình nâng quyền nạp): cổng TRƯỢT với Inno `Permissions: users-/everyone-/authusers-/powerusers-/interactive-modify|full`,
   lệnh đổi ACL (`icacls`/`cacls`/`Set-Acl`/`takeown`/`SetACL`, kể cả trong `[Run]`/`[Code]`/`CustomAction`/`nsExec`), NSIS `AccessControl::`, WiX
   `Permission`/`PermissionEx` cấp quyền ngoài đọc cho Users/Everyone/Authenticated/INTERACTIVE hoặc đặt `Sddl`; cấm cài tệp vào
   `{commonappdata}`/`{localappdata}`/`{userappdata}`/`{tmp}`/`{userdocs}` (Inno `DestDir`) và `CommonAppDataFolder`/`LocalAppDataFolder`/`AppDataFolder`/`TempFolder` (WiX);
   đường dẫn cài có thành phần `..` bị từ chối. **Tauri NSIS** (từ v1.4.0): `bundle.windows.nsis.installMode: "perMachine"` +
   `startMenuFolder: "TsuMIND"`, không gói `msi`/`all`; thư mục chương trình do Tauri đặt (`$PROGRAMFILES64\<productName>`), không đặt được
   `TsuMIND\<Sp>` mà không vá mẫu NSIS ⇒ ngoại lệ luật 5 như Velopack (mục 3), ghi lý do trong `docs/ARCHITECTURE.md`.
4. **Giữ nguyên các luật khác**: dữ liệu người dùng vẫn ở thư mục dữ liệu theo người dùng (mục 2) - với tiến trình nâng quyền bằng
   TÀI KHOẢN QUẢN TRỊ KHÁC người đăng nhập thì đường dẫn `%APPDATA%` lệch: sản phẩm `MUST` xử lý rõ (hỏi/ghi nhận người dùng gốc), không
   ghi dữ liệu vào Program Files. Mã, bộ luật, plugin, script, DLL mà tiến trình nâng quyền nạp `MUST` nằm trong Program Files (hoặc đã kiểm
   chữ ký ngay trước khi dùng) - `MUST NOT` nạp từ thư mục người dùng ghi được. Dữ liệu người dùng ở `%APPDATA%` chỉ là dữ liệu, `MUST NOT`
   dùng làm đường dẫn mã/plugin/DLL và `MUST` kiểm hợp lệ như đầu vào không tin cậy.
5. **Cập nhật một chạm** (`APP_INTEGRITY.md` mục 2.7) vẫn `MUST`: tiến trình đã nâng quyền (người dùng chấp nhận UAC khi mở app) tự cài
   gói đã kiểm chữ ký vào Program Files, không thêm hộp thoại/UAC thứ hai; test 6 ca vẫn bắt buộc (`silent_update: true`). **Chống TOCTOU**
   (`MUST`): tải và kiểm chữ ký gói trong thư mục chỉ quản trị ghi được (Program Files, hoặc thư mục mới theo mục 1B điểm 5),
   HOẶC giữ handle khoá ghi từ lúc kiểm tới lúc chạy; `MUST NOT` kiểm rồi chạy gói nằm ở `%TEMP%`/thư mục người dùng ghi được.
   **Mẫu bắt buộc cho Tauri cài theo máy** (v1.4.0, XD-0066-BS1 - `tauri-plugin-updater` 2.14 ghi gói ra `%TEMP%` rồi `ShellExecuteW("open")`,
   bộ cài `RequestExecutionLevel admin` bật UAC cho tệp mà mã độc quyền thường thay được; không "chấp nhận rủi ro"):
   - `plugins.updater.requireSignedVersion: true` (phiên bản nằm trong phần chú thích đã ký của `.sig` ⇒ `latest.json` bị sửa không ghép được
     số bản mới với gói + chữ ký thật của bản CŨ). `MUST NOT` gọi `Update::install()`/`download_and_install()`/`downloadAndInstall()`; chỉ
     `check()` + `download()` (kiểm chữ ký trên bộ nhớ). Cổng TRƯỢT khi thấy các lời gọi đó hoặc thiếu `requireSignedVersion: true`.
   - App chưa nâng quyền: "Cập nhật ngay" ⇒ `ShellExecuteExW("runas", <chính tệp chạy ở Program Files>, "--cap-nhat")` - một UAC cho tệp chỉ
     quản trị viên ghi được; tiến trình nâng quyền tự cập nhật (app đã nâng quyền thì không UAC thứ hai).
   - Tiến trình nâng quyền: `download()` ⇒ tự kiểm lại chữ ký bằng khoá ghim + `version` ký == bản công bố và > bản đang chạy ⇒ ghi gói vào
     `<thư mục cài>\updates\` CHỈ khi thư mục cài nằm trong Program Files (lấy bằng `SHGetKnownFolderPath(FOLDERID_ProgramFilesX64)` - tiến
     trình 32-bit nhận `FOLDERID_ProgramFiles` là thư mục x86 - không lấy biến `%ProgramFiles%`; so bằng `GetFinalPathNameByHandle` trên handle
     thư mục đã mở, không so tiền tố chuỗi), từ chối reparse point, xoá gói cũ trước ⇒ mở lại tệp chỉ `GENERIC_READ`, chỉ chia sẻ đọc (không
     `FILE_SHARE_WRITE|DELETE`; handle có quyền ghi/xoá làm trình nạp ảnh báo vi phạm chia sẻ), băm SHA-256
     qua chính handle đó ⇒ `CreateProcess` bộ cài `/S /UPDATE /R` khi CÒN giữ handle, với `TEMP`/`TMP` = `updates\tmp` (DLL plug-in NSIS
     `$PLUGINSDIR` cũng nằm trong thư mục chỉ quản trị ghi) ⇒ thoát; bộ cài mở lại app bằng quyền người dùng (`/R`) - `MUST` thử trên máy
     thật rằng app mở lại KHÔNG mang quyền quản trị (`APP_INTEGRITY.md` 2.7.2, `device_check`).
   - Thư mục cài ngoài Program Files ⇒ không tự cập nhật, chỉ "Tải thủ công" (đóng an toàn). Hook `NSIS_HOOK_POSTUNINSTALL` xoá
     `$INSTDIR\updates` khi không phải chế độ cập nhật.
   - Test 6 ca mục 2.7 tách thành hàm thuần chạy trên Linux (chữ ký minisign sinh trong test, không khoá thật) + ca thư mục liên kết bị từ
     chối. Mẫu đã chạy: tsucwico `crates/cwico-core/src/selfupdate.rs`, `crates/cwico-win/src/selfupdate.rs`, `app/src-tauri/installer/hooks.nsh`.
6. Công cụ khác của hệ có `requireAdministrator` cần cùng ngoại lệ: rà `~/projects` 12/12/2026 chỉ thấy TsuSwico; 15/12/2026 thêm dạng (a2)
   `runas` thấy TsuCwico (đúng mục này) và 3 chỗ vi phạm mục 1B (phiếu `LO`). Phát sinh sau ⇒ dùng đúng mục này.

### 1B. Mọi lời nâng quyền chỉ nhắm tệp ở thư mục chỉ quản trị ghi được (`MUST`, từ v1.4.0, XD-0066)

"Đòi quyền quản trị" có hai dạng: manifest `requireAdministrator` và tự mở lại/chạy tệp khác bằng `runas`. Cả hai cùng lỗ hổng khi tệp được
nâng quyền nằm ở chỗ người dùng thường ghi được: mã độc quyền thường thay tệp trong khe trước UAC, người dùng bấm "Có" cho tệp của kẻ tấn công.

1. Tệp đích của mọi lời nâng quyền (`runas`, `requireAdministrator`, bộ cài chạy với quyền quản trị) `MUST` nằm trong Program Files, System32
   hoặc thư mục chỉ quản trị ghi được (ACL hạn chế) - hoặc được mở chặn ghi/xoá, kiểm chữ ký/băm qua chính handle và chạy khi còn giữ handle.
2. `MUST NOT`: tự `runas` lại chính tệp chạy khi app cài theo người dùng / bản di động (tệp nằm ở `%LOCALAPPDATA%`, Downloads, thư mục giải nén)
   ⇒ thao tác cần quyền phải tách thành lõi cài theo máy (1A điều kiện c) hoặc gọi công cụ hệ thống ở System32 với tham số cố định;
   `MUST NOT` chép tệp (trình gỡ, bộ cài cập nhật) ra `%TEMP%`/thư mục người dùng rồi `runas` nó.
3. Ngoại lệ duy nhất: **bộ cài lần đầu** người dùng tự tải và tự mở (Windows hỏi UAC cho chính tệp người dùng vừa chọn) - không có khe thay
   tệp do app tạo ra. Bộ cài/cập nhật do APP tự tải về rồi chạy không thuộc ngoại lệ này (theo điểm 1).
4. Gọi công cụ hệ thống bằng `runas` (`powershell.exe`, `cmd.exe`, `netsh`...) chỉ được khi tham số/script không nạp tệp từ thư mục người dùng
   ghi được (không `-File <đường dẫn người dùng>`, không `. <script>` từ `%APPDATA%`).
5. **`%ProgramData%` KHÔNG mặc nhiên là "chỉ quản trị ghi"** (kinh nghiệm LO-0040 tsufiles): ACL mặc định cho người dùng thường TẠO thư mục
   con và làm chủ nó ⇒ mã độc tạo trước `%ProgramData%\TsuMIND` (hoặc `<Sp>`) rồi đặt sẵn tệp/liên kết bên trong. `MUST NOT` dùng thư mục
   hãng/sản phẩm cố định dưới `%ProgramData%` làm nơi đặt tệp sẽ chạy với quyền quản trị. Ưu tiên thư mục con của Program Files. Cần thư mục
   riêng (vd. bản sao trình gỡ phải chạy ngoài thư mục cài để xoá được thư mục cài) ⇒ **mẫu bắt buộc** (`MUST` đủ các bước, mẫu đã chạy:
   tsufiles `src/TsuFiles.Setup/Platform/AdminOnlyFolder.cs` + `Program.cs` luồng gỡ, PR tsufiles #324):
   1. **Nâng quyền TRƯỚC, chép SAU**: `runas` chính tệp nằm trong thư mục cài ở Program Files (vd. `uninstall.exe`); tiến trình ĐÃ nâng quyền
      mới tạo thư mục, chép bản sao, rồi chạy bản sao KHÔNG `runas` lần nữa (bản sao thừa hưởng quyền của tiến trình cha, không UAC thứ hai).
   2. **Tên ngẫu nhiên, nằm thẳng dưới `%ProgramData%`** (`<Sp>-<GUID>`; cha do Windows đặt ACL: người thường không xoá/đổi tên được thư
      mục của người khác); trùng tên thì thử lại tên mới (tối đa vài lần), không dùng thư mục có sẵn.
   3. **Tạo kèm bảo mật trong MỘT bước** (`DirectoryInfo.Create(DirectorySecurity)` / `CreateDirectoryW` với `SECURITY_ATTRIBUTES`) - không
      có khoảnh khắc mang ACL của cha. DACL bảo vệ, không kế thừa: SYSTEM + Administrators `FullControl`; `BUILTIN\Users` chỉ
      `ReadAndExecute`; thêm mục **OWNER RIGHTS (`S-1-3-4`) chỉ `ReadAndExecute`** để người tạo tệp bên trong mất quyền ngầm định đổi ACL
      (`WRITE_DAC`); chủ sở hữu thư mục = nhóm **Administrators**.
   4. **Kiểm ngay sau khi tạo**, sai một điều là ném lỗi, không chạy gì: không phải reparse point; chủ sở hữu là Administrators hoặc SYSTEM;
      thư mục **trống** (người khác tạo trước cùng tên thì `Create` không báo lỗi - kiểm này bắt).
   5. **Tệp chép vào** đặt chủ sở hữu = nhóm Administrators (`SetOwner`), không để chủ là tài khoản đang chạy.
   6. Dọn thư mục khi xong/huỷ. Test: ca thư mục cùng tên có sẵn (khác chủ / không trống / là liên kết) ⇒ từ chối.

## 2. Bảng vị trí chuẩn

| Nền tảng | Chương trình | Dữ liệu người dùng | Bộ đệm / nhật ký | Lối tắt |
| --- | --- | --- | --- | --- |
| Windows | `%LOCALAPPDATA%\Programs\TsuMIND\<Sp>` (`MUST` khi công cụ đặt được - Inno/NSIS/WiX; công cụ tự chọn chỗ theo người dùng ⇒ mục 3) | `%APPDATA%\TsuMIND\<Sp>` (`MUST`, đã chốt ở `TSUMIND_MIGRATION.md` 0.5) | `%LOCALAPPDATA%\TsuMIND\<Sp>\Cache`, `%LOCALAPPDATA%\TsuMIND\<Sp>\Logs` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\TsuMIND\<Sp>.lnk` (`MUST` khi công cụ đặt được - Inno/NSIS/WiX/Tauri NSIS `startMenuFolder`; chỉ công cụ không cho đặt ⇒ gốc Start Menu, mục 3) |
| Android | hộp cát của hệ điều hành | hộp cát (`Context.getFilesDir()`/`getNoBackupFilesDir()`) | `getCacheDir()` | launcher |
| Linux ⏸ | AppImage `~/Applications/<Sp>.AppImage` hoặc `~/.local/share/tsumind/<sp>/app` | `$XDG_DATA_HOME/tsumind/<sp>` (mặc định `~/.local/share/...`); cấu hình `$XDG_CONFIG_HOME/tsumind/<sp>` | `$XDG_CACHE_HOME/tsumind/<sp>`, nhật ký `$XDG_STATE_HOME/tsumind/<sp>` | `~/.local/share/applications/com.tsumind.<sp>.desktop` |
| macOS ⏸ | `~/Applications/<Sp>.app` (hoặc `/Applications` khi cài qua App Store/DMG kéo thả) | `~/Library/Application Support/TsuMIND/<Sp>` (sandbox: container của Bundle ID) | `~/Library/Caches/com.tsumind.<sp>`, `~/Library/Logs/TsuMIND/<Sp>` | Launchpad |
| iOS ⏸ | hộp cát | `Application Support` của hộp cát | `Caches` của hộp cát | màn hình chính |
| Web/PWA | trình duyệt | IndexedDB/OPFS của nguồn gốc (origin) sản phẩm | Cache Storage | cài PWA |

⏸ = nền tảng đang dừng theo ADR-0009 (ghi sẵn; khi mở lại không soạn lại luật).

- Biến môi trường/API: lấy đường dẫn qua API của hệ điều hành (`SHGetKnownFolderPath(FOLDERID_RoamingAppData | LocalAppData)`,
  `path_provider`, `dirs`/`directories` của Rust, `Environment.GetFolderPath`, `appDataDir()` của Tauri) - `MUST NOT` ghép cứng
  `C:\Users\...`.
- Dữ liệu cần theo người dùng sang máy khác trong miền (roaming) ⇒ `%APPDATA%`; dữ liệu lớn/gắn với máy (CSDL lớn, mô hình, chỉ mục) MAY ở
  `%LOCALAPPDATA%\TsuMIND\<Sp>\Data` - ghi lý do trong `docs/ARCHITECTURE.md` của repo.
- Cài **chế độ di động** (portable, bản `.zip` chạy tại chỗ) MAY có nếu khai rõ trên trang tải; chỉ khi đó dữ liệu MAY nằm cạnh tệp chạy
  và chỉ khi người dùng chọn bản di động.

## 3. Theo công cụ đóng gói

Công cụ đóng gói tự quyết thư mục chương trình ⇒ dùng mặc định theo người dùng của công cụ, **không** vá công cụ để ép đúng bảng mục 2.
Dữ liệu người dùng vẫn `MUST` đúng bảng (đặt qua định danh/API của app, không qua công cụ cài).

| Công cụ | Thư mục chương trình thực tế | Cấu hình bắt buộc |
| --- | --- | --- |
| Tauri NSIS | thư mục theo người dùng của trình cài (`%LOCALAPPDATA%`); ngoại lệ 1A: `$PROGRAMFILES64\<productName>` (ngoại lệ luật 5) | `bundle.targets` không có `msi`/`all` (MSI của Tauri cài theo máy); `bundle.windows.nsis.installMode: "currentUser"`; `bundle.windows.nsis.startMenuFolder: "TsuMIND"`; `plugins.updater.windows.installMode: "quiet"` (ngoại lệ 1A: `installMode: "perMachine"` + `plugins.updater.requireSignedVersion: true` + mẫu cập nhật 1A.5, không `Update::install()`); `identifier` = `com.tsumind.<sp>` (quyết định `appDataDir`, xem `TSUMIND_MIGRATION.md` 0.5.1); `productName` = tên chuẩn |
| Velopack | `%LOCALAPPDATA%\<packId>` (ngoại lệ mục 1 luật 5: thư mục chương trình do Velopack đặt) | `packId` = `TsuMIND.<Sp>`; dữ liệu đặt ngoài thư mục Velopack (thư mục chương trình bị thay khi cập nhật); lối tắt: thử `--shortcuts StartMenu` + `--packAuthors TsuMIND` (đối chiếu tài liệu bản Velopack đang dùng - lối tắt vào thư mục con theo tên tác giả gói); không đặt được nhóm `TsuMIND` ⇒ ghi lý do `docs/ARCHITECTURE.md` |
| MSIX / Microsoft Store | `C:\Program Files\WindowsApps\...` do hệ điều hành quản lý | Cài theo người dùng của MSIX, không UAC ⇒ đạt luật 1; dữ liệu trong `ApplicationData.Current` (hệ điều hành ảo hoá `%APPDATA%`) chấp nhận |
| winget (bộ cài ở trên) | như bộ cài gốc | Manifest `Scope: user`; `InstallerSwitches` im lặng |
| Scoop | `~\scoop\apps\<app>\current` | Dữ liệu `MUST NOT` ở thư mục Scoop (bị thay khi `scoop update`); `persist` chỉ cho cấu hình di động nếu có |
| Flutter Windows (Runner.rc) | theo bộ cài (Velopack/MSIX/Inno theo người dùng) | `CompanyName` = `TsuMIND`, `ProductName` = `<Sp>` ⇒ `%APPDATA%\TsuMIND\<Sp>` (đổi trên app đã phát hành ⇒ mục 6) |
| .NET | theo bộ cài | `Environment.SpecialFolder.ApplicationData` + `TsuMIND\<Sp>` |

Bộ cài tự viết (`MUST`, cổng `check-install-update.sh` kiểm từng dòng, KN-0049):

| Công cụ | Bắt buộc | Cấm |
| --- | --- | --- |
| Inno Setup (`*.iss`) | `PrivilegesRequired=lowest` (không chú thích); `DefaultDirName={userpf}\TsuMIND\<Sp>` (`{autopf}` tương đương khi `lowest`); lối tắt `{autoprograms}\TsuMIND\<Sp>` hoặc `{group}\...` với `DefaultGroupName=TsuMIND` | `PrivilegesRequiredOverridesAllowed` (cho người dùng chọn cài theo máy ⇒ UAC); `{commonprograms}`/`{commondesktop}` |
| NSIS tự viết (`*.nsi`) | `RequestExecutionLevel user`; `InstallDir "$LOCALAPPDATA\Programs\TsuMIND\<Sp>"`; `CreateShortCut "$SMPROGRAMS\TsuMIND\<Sp>.lnk"` | `SetShellVarContext all`; `$PROGRAMFILES*` |
| WiX (`*.wxs`) | v4+: `<Package Scope="perUser">` (bỏ trống = theo máy); v3: `<Package InstallScope="perUser">`; `<Directory Name="TsuMIND">` dưới `LocalAppDataFolder\Programs` | `perMachine`, `InstallPrivileges="elevated"`, `ProgramFiles*Folder` (cả `ProgramFiles6432Folder`) |

Bộ cài theo máy hiện có ⇒ chuyển sang theo người dùng ở bản phát hành kế tiếp, kèm bước chuyển mục 6 (Inno: `UsePreviousAppDir` giữ chỗ cũ
cho máy đã cài là chấp nhận; bản cài mới đi đúng chỗ mới; `[InstallDelete]` xoá lối tắt cũ ở gốc Start Menu).

## 4. Cấm

- `MUST NOT` lưu dữ liệu app vào **Documents, Desktop, Pictures, OneDrive** hay thư mục được Known Folder Move/iCloud Drive đồng bộ - các
  thư mục này có thể tự tải lên đám mây, trái ADR-0008.
- `MUST NOT` mặc định ổ khác ổ hệ thống, thư mục cạnh tệp chạy (trừ bản di động mục 2), `%TEMP%` cho dữ liệu cần giữ, registry cho dữ liệu
  lớn (registry chỉ giữ cấu hình nhỏ dưới `HKCU\Software\TsuMIND\<Sp>`).
- `MUST NOT` ghi vào `HKLM`, Program Files, `/usr`, `/etc`, thư mục hệ thống hay thư mục của sản phẩm khác.
- `MUST NOT` đặt dữ liệu người dùng trong thư mục chương trình (bị thay khi cập nhật một chạm - `APP_INTEGRITY.md` 2.7).

## 5. Quyền thư mục, bí mật, sao lưu đám mây

- Thư mục dữ liệu: chỉ người dùng hiện tại (Windows: ACL kế thừa hồ sơ người dùng, không cấp `Everyone`/`Users`; Linux/macOS: `700`).
- Bí mật trên máy (khoá mã hoá, mã PIN, token cục bộ): kho khoá của hệ điều hành - DPAPI/Credential Manager, Keychain, libsecret, Android
  Keystore - không tệp rõ (`SECURITY_BASELINE.md`).
- **Tắt sao lưu đám mây của hệ điều hành** cho dữ liệu app (`MUST`): Android `android:allowBackup="false"` + `dataExtractionRules` loại
  mọi miền (Android 12+); iOS `isExcludedFromBackup` cho thư mục dữ liệu. Người dùng sao lưu bằng `.tsubak` (`LOCAL_SYNC.md` mục 9) theo
  lựa chọn của họ.
- **Gốc `tsumind/` là gốc CHUNG, không phải của sản phẩm (`MUST`, phiếu XD-0001)**: trên máy phát triển, `~/.config/tsumind/` còn chứa tệp
  `*.env` thông tin xác thực tầng 1 của máy agent và thư mục `bws/` (`SECURITY_BASELINE.md` 12.6, ADR-0003). Sản phẩm chỉ đọc/ghi/liệt
  kê/theo dõi/sao lưu/xuất **đúng thư mục con `<sp>/` của mình** (mọi gốc ở mục 2: cấu hình, dữ liệu, bộ đệm, nhật ký); `MUST NOT` duyệt,
  liệt kê, nén, sao lưu (kể cả `.tsubak`), gửi báo cáo chẩn đoán hay đặt trình theo dõi tệp trên thư mục cha `tsumind/`. Đường dẫn dựng
  bằng một hàm duy nhất trả về `<gốc>/tsumind/<sp>` (mẫu tsuguard `crates/tsuguard-agent/src/paths.rs`), không ghép chuỗi rải rác.
  Test: hàm xuất/sao lưu từ chối đường dẫn nằm ngoài `<sp>/` (cả `..` và liên kết tượng trưng).
  **Kiểm "không theo liên kết" ở MỌI chặng** (từ v1.1.1, phiếu KN-0011): `symlink_metadata` trên tệp lá KHÔNG đủ - nếu một thư mục con
  bên dưới `<sp>/` là liên kết, `read_dir`/`open` vẫn đi theo nó ra ngoài. Đường dẫn tương đối chỉ gồm thành phần thường (Rust:
  `Component::Normal`; không `..`, không gốc tuyệt đối), và từng chặng từ `<sp>/` tới tệp lá kiểm không phải liên kết trước khi
  đọc/liệt kê (mẫu tsuguard `crates/tsuguard-cli/src/export.rs` hàm `inside`). Không dựa vào `canonicalize` + `starts_with` (hỏng khi gốc
  chính đáng là liên kết, lệch tiền tố `\\?\` trên Windows). Test `MUST` có ca "thư mục con là liên kết trỏ ra thư mục cha" (vd. trỏ tới
  `~/.config/tsumind/`) và chứng minh thử âm đỏ. Cửa sổ TOCTOU nhỏ giữa kiểm và mở được chấp nhận (dữ liệu do chính người dùng sở hữu).

## 6. Đổi vị trí của app đã phát hành

Bản đã phát hành đang lưu chỗ khác bảng mục 2 ⇒ bản kế tiếp:

1. Lần chạy đầu: chỗ mới trống mà chỗ cũ có dữ liệu ⇒ **chép** (không chuyển) sang chỗ mới, kiểm đủ, ghi dấu đã chuyển; giữ chỗ cũ ít
   nhất tới TM11 (`TSUMIND_MIGRATION.md` 0.5, D-10).
2. Khoá bí mật trong kho khoá gắn với định danh cũ ⇒ đọc khoá cũ, ghi khoá mới (mẫu qulythuchi `legacy_dir_native.dart`).
3. Test nâng cấp từ bản phát hành cuối (`MUST`, `TSUMIND_MIGRATION.md` 0.5.1); PR riêng, không gộp với PR đổi chữ thương hiệu.
4. Không làm được an toàn (sandbox macOS, Android đổi `applicationId`) ⇒ GIỮ chỗ cũ, ghi lý do trong `docs/ARCHITECTURE.md`.

## 7. Kiểm thử và khai báo

- `app-integrity.json` (`APP_INTEGRITY.md` mục 8.1): `install_scope` = `"per-user"` (máy tính), `"sandbox"` (chỉ Android/iOS/Web) hoặc
  `"per-machine"` kèm `admin_required` (ngoại lệ mục 1A).
- **Cổng chặn phát hành** (`MUST`, từ v1.2.0, KN-0049): workflow phát hành chạy `.standards/scripts/check-install-update.sh` TRƯỚC bước tạo
  Release/đẩy cửa hàng; mã thoát khác 0 ⇒ không phát hành. Cổng kiểm `app-integrity.json` (`install_scope`, `silent_update`,
  `update_gate.silent_test`) + bộ cài Inno/NSIS/WiX/Tauri theo mục 3; công cụ khác (electron-builder, Velopack, MSIX) ngoài phạm vi đọc ⇒ repo
  tự rà, ghi `docs/ARCHITECTURE.md`. `check-standards.sh` mục 5e chạy cùng cổng ở mọi PR: LƯU Ý tới hết
  22/12/2026, **từ 23/12/2026 TRƯỢT** (cả khi workflow phát hành chưa gọi cổng).
- `docs/ARCHITECTURE.md` của repo ghi bảng ba thư mục thật (chương trình, dữ liệu, bộ đệm) + công cụ đóng gói.
- Test (`MUST` khi app tự tính đường dẫn): đường dẫn dữ liệu dựng từ API hệ điều hành ra đúng `TsuMIND\<Sp>`; không nằm dưới thư mục
  chương trình; bước chép mục 6 (nếu có). Kiểm tay mỗi bản phát hành lớn trên Windows thật: cài không UAC, gỡ không xoá dữ liệu.
