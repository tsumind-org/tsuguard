; Móc vào mẫu NSIS mặc định của Tauri CLI 2.13.1 (không ôm cả mẫu). Nâng CLI thì đối chiếu lại tên macro/hàm
; trong installer.nsi: NSIS_HOOK_PREFINISHPAGE, NSIS_HOOK_POSTINSTALL, RunMainBinary.

; Phông bộ cài: Segoe UI thay phông Tahoma/MS Shell Dlg của NSIS (chữ đậm dính nhau, dấu lệch).
SetFont "Segoe UI" 9

; Bỏ màn chọn thư mục: còn màn chào, nhóm Start (nút "Cài đặt"), màn cuối = 3 lần bấm. Cài chỗ khác thì chạy bộ cài kèm /D=...
; Mẫu đã nạp MUI2 trước tệp này nên ghi đè được. Macro mới phải bỏ CUSTOMFUNCTION_PRE, nếu không màn kế khai trùng và makensis dừng.
!macroundef MUI_PAGE_DIRECTORY
!macro MUI_PAGE_DIRECTORY
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
!macroend

; Ô "Chạy Tsu Guard" ở màn cuối: mở cửa sổ chính bằng --open. Mặc định của Tauri chạy không đối số,
; mà Tsu Guard chạy ngầm ở khay (ADR-0014) nên người vừa cài không thấy gì. Cài và cập nhật im lặng (/S)
; không qua màn cuối nên không chạy hàm này.
; Hàm PHẢI nằm trong macro: mẫu nạp tệp này trước khi định nghĩa MAINBINARYNAME, để ngoài thì NSIS giữ nguyên
; chữ của biến và màn cuối chạy một tệp không tồn tại mà không báo lỗi.
!macro NSIS_HOOK_PREFINISHPAGE
  !ifndef MAINBINARYNAME
    !error "MAINBINARYNAME chưa được định nghĩa: mẫu NSIS của Tauri đã đổi, xem lại hooks.nsh"
  !endif
  Function RunMainBinaryOpenWindow
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--open"
  FunctionEnd
  !undef MUI_FINISHPAGE_RUN_FUNCTION
  !define MUI_FINISHPAGE_RUN_FUNCTION RunMainBinaryOpenWindow
!macroend

; Bỏ màn "Cài đặt hoàn tất" (trang tiến trình): chép xong tự sang màn cuối. Lỗi thì Abort vẫn giữ trang lại.
!macro NSIS_HOOK_POSTINSTALL
  SetAutoClose true
!macroend
