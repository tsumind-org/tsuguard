; Móc vào mẫu NSIS mặc định của Tauri CLI 2.13.1 (không ôm cả mẫu). Nâng CLI thì đối chiếu lại tên macro/hàm
; trong installer.nsi: NSIS_HOOK_PREFINISHPAGE, NSIS_HOOK_POSTINSTALL, RunMainBinary.

; Phông bộ cài: Segoe UI thay phông Tahoma/MS Shell Dlg của NSIS (chữ đậm dính nhau, dấu lệch).
SetFont "Segoe UI" 9

; Ô "Chạy Tsu Guard" ở màn cuối: mở cửa sổ chính bằng --open. Mặc định của Tauri chạy không đối số,
; mà Tsu Guard chạy ngầm ở khay (ADR-0014) nên người vừa cài không thấy gì. Khởi động cùng Windows và
; cập nhật im lặng (/R trong .onInstSuccess) không đi qua hàm này nên vẫn chạy ngầm.
!macro NSIS_HOOK_PREFINISHPAGE
  !undef MUI_FINISHPAGE_RUN_FUNCTION
  !define MUI_FINISHPAGE_RUN_FUNCTION RunMainBinaryOpenWindow
!macroend

Function RunMainBinaryOpenWindow
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--open"
FunctionEnd

; Bỏ màn "Cài đặt hoàn tất" (trang tiến trình): chép xong tự sang màn cuối. Lỗi thì Abort vẫn giữ trang lại.
!macro NSIS_HOOK_POSTINSTALL
  SetAutoClose true
!macroend
