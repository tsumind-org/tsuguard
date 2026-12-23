# Nghiệm thu PB7 trên Windows thật (BRAND_ASSETS 15.2 điểm 5): chạy bộ cài, chụp TỪNG TRANG bằng PrintWindow (chỉ cửa sổ của
# tiến trình đó, không chụp màn hình), kiểm lối tắt + mục gỡ + thông tin tệp, chụp cửa sổ khay, rồi gỡ và kiểm sạch.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\chup-nghiem-thu-windows.ps1 -BoCai <setup.exe> -Ra <thư mục>
# Lỗi giữa chừng có thể để lại bản thử đã cài: gỡ bằng "Cài đặt > Ứng dụng" rồi chạy lại. Ảnh trùng tên trong -Ra bị ghi đè.
# Từ chối chạy khi máy đã cài Tsu Guard (không đụng bản đang dùng). Khay mở với bản WSL không tồn tại ⇒ ảnh không có dữ liệu thật.
param(
  [Parameter(Mandatory)][string]$BoCai,
  [Parameter(Mandatory)][string]$Ra
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Cs {
  public delegate bool Goi(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool EnumWindows(Goi g, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr h, Goi g, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h, int id);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  public static string Chu(IntPtr h) { var s = new StringBuilder(512); GetWindowText(h, s, 512); return s.ToString(); }
  public static string Lop(IntPtr h) { var s = new StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
  public static List<IntPtr> CuaSo(uint pid) {
    var ds = new List<IntPtr>();
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); if (p == pid && IsWindowVisible(h)) ds.Add(h); return true; }, IntPtr.Zero);
    return ds;
  }
  public static string NoiDung(IntPtr h) {
    var s = new StringBuilder();
    EnumChildWindows(h, (c, l) => { if (IsWindowVisible(c)) { var t = Chu(c); if (t.Length > 0) s.Append(t).Append(" | "); } return true; }, IntPtr.Zero);
    return s.ToString();
  }
}
'@
[void][Cs]::SetProcessDPIAware()
$ten = 'Tsu Guard'
$goc = Join-Path $env:LOCALAPPDATA $ten
$khoaGo = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$ten"
if ((Test-Path $goc) -or (Test-Path $khoaGo)) { throw "$ten đã cài trên máy này, không chạy nghiệm thu" }
New-Item -ItemType Directory -Force $Ra | Out-Null

function Chup([IntPtr]$h, [string]$tep) {
  $r = New-Object Cs+RECT
  [void][Cs]::GetWindowRect($h, [ref]$r)
  $bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
  $g = [System.Drawing.Graphics]::FromImage($bmp); $hdc = $g.GetHdc()
  [void][Cs]::PrintWindow($h, $hdc, 2)
  $g.ReleaseHdc($hdc); $g.Dispose()
  $bmp.Save((Join-Path $Ra $tep), [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
}
function Cho-CuaSo([int]$id, [int]$giay) {
  for ($i = 0; $i -lt $giay * 4; $i++) {
    $c = [Cs]::CuaSo($id) | Where-Object { [Cs]::Chu($_) } | Select-Object -First 1
    if ($c) { return $c }
    Start-Sleep -Milliseconds 250
  }
  throw "không thấy cửa sổ của tiến trình $id"
}
# Đi hết trình cài: chụp mỗi trang khi nội dung đổi, bấm nút chính (id 1) khi nút bật.
function Di-Het($p, [string]$tienTo) {
  $truoc = ''; $so = 0; $h = Cho-CuaSo $p.Id 30
  for ($i = 0; $i -lt 90 -and -not $p.HasExited; $i++) {
    Start-Sleep -Milliseconds 500
    $ds = @([Cs]::CuaSo($p.Id) | Where-Object { [Cs]::Lop($_) -eq '#32770' })
    if ($ds.Count -eq 0) { continue }
    $h = $ds[0]; $nd = [Cs]::NoiDung($h); $nut = [Cs]::GetDlgItem($h, 1)
    if (-not [Cs]::IsWindowEnabled($nut) -or $nd -eq $truoc) { continue }
    # Trang chọn thư mục Start: xoá danh sách (tên ứng dụng của máy) trước khi chụp.
    [Cs]::EnumChildWindows($h, { param($c, $l) if ([Cs]::Lop($c) -match 'ListBox') { [void][Cs]::PostMessage($c, 0x184, [IntPtr]0, [IntPtr]0) }; $true }, [IntPtr]::Zero) | Out-Null
    Start-Sleep -Milliseconds 400
    $so++; Chup $h ("{0}-{1}.png" -f $tienTo, $so); $truoc = $nd
    "TRANG $tienTo-$so [" + [Cs]::Chu($h) + '] ' + $nd | Write-Host
    # Trang cuối: bỏ chọn "chạy ngay", để script tự mở khay với bản WSL giả.
    [Cs]::EnumChildWindows($h, { param($c, $l)
      if ([Cs]::Lop($c) -eq 'Button' -and [Cs]::IsWindowVisible($c) -and [Cs]::Chu($c) -match '^&?Ch.{1,3}y ') { [void][Cs]::PostMessage($c, 0xF1, [IntPtr]0, [IntPtr]0) }
      $true }, [IntPtr]::Zero) | Out-Null
    Start-Sleep -Milliseconds 300
    # WM_COMMAND thay BM_CLICK: BM_CLICK bị bỏ qua khi hộp thoại không ở tiền cảnh.
    [void][Cs]::PostMessage($h, 0x111, [IntPtr]1, $nut)
  }
  if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force; throw "trình cài chưa xong sau ~45 giây, đã dừng: $truoc" }
}

$p = Start-Process -FilePath $BoCai -PassThru; $null = $p.Handle
Di-Het $p 'bo-cai'
"Mã thoát bộ cài: $($p.ExitCode)"
Get-ChildItem $goc -Recurse -File | ForEach-Object { "TỆP $($_.FullName.Substring($goc.Length + 1)) $($_.Length)" }
Get-ItemProperty $khoaGo | Select-Object DisplayName, DisplayVersion, Publisher, DisplayIcon, URLInfoAbout | Format-List | Out-String
$menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$sh = New-Object -ComObject WScript.Shell
Get-ChildItem $menu, ([Environment]::GetFolderPath('Desktop')) -Recurse -Filter "*$ten*.lnk" | ForEach-Object {
  $l = $sh.CreateShortcut($_.FullName); "LỐI TẮT $($_.FullName) => $($l.TargetPath) icon=$($l.IconLocation)" }
Get-StartApps | Where-Object Name -like "*$ten*" | ForEach-Object { "START $($_.Name) AppID=$($_.AppID)" }
Get-ChildItem $goc -Filter *.exe | ForEach-Object {
  $v = $_.VersionInfo; "CHI TIẾT $($_.Name): $($v.ProductName) | $($v.FileDescription) | $($v.ProductVersion) | $($v.CompanyName) | $($v.LegalCopyright)"
  $ic = [System.Drawing.Icon]::ExtractAssociatedIcon($_.FullName)
  $b = $ic.ToBitmap(); $b.Save((Join-Path $Ra ("bieu-tuong-" + $_.BaseName + '.png'))); $b.Dispose() }

$khay = Get-ChildItem $goc -Filter '*tray*.exe' | Select-Object -First 1
if ($khay) {
  $env:TSUGUARD_WSL_DISTRO = 'nghiem-thu-khong-co'
  $k = Start-Process -FilePath $khay.FullName -ArgumentList '--open' -PassThru
  try { $h = Cho-CuaSo $k.Id 40; Start-Sleep -Seconds 8; Chup $h 'cua-so-khay.png'; "KHAY [" + [Cs]::Chu($h) + ']' }
  finally { Stop-Process -Id $k.Id -Force -ErrorAction SilentlyContinue; Remove-Item Env:TSUGUARD_WSL_DISTRO }
  Start-Sleep -Seconds 2
}

# `_?=` giữ trình gỡ chạy tại chỗ (không tự chép sang thư mục tạm) để theo được đúng tiến trình.
$g = Start-Process -FilePath (Join-Path $goc 'uninstall.exe') -ArgumentList "_?=$goc" -PassThru; $null = $g.Handle
Di-Het $g 'go-cai'
"Mã thoát trình gỡ: $($g.ExitCode)"
# Với `_?=` trình gỡ không xoá được chính nó: chỉ dọn đúng tệp đó khi thư mục không còn gì khác.
$con = @(Get-ChildItem $goc -Recurse -File -ErrorAction SilentlyContinue)
if ($con.Count -eq 1 -and $con[0].Name -eq 'uninstall.exe') { Remove-Item $con[0].FullName; Remove-Item $goc }
foreach ($n in "$env:LOCALAPPDATA\com.tsumind.tsuguard", "$env:LOCALAPPDATA\TsuMIND\TsuGuard", 'HKCU:\Software\TsuMIND\Tsu Guard') {
  if (Test-Path $n) { "CÒN GIỮ (không chọn Xóa dữ liệu ứng dụng): $n" } }
"SAU KHI GỠ: thư mục=$(Test-Path $goc) khoá=$(Test-Path $khoaGo) lối tắt=$(@(Get-ChildItem $menu, ([Environment]::GetFolderPath('Desktop')) -Recurse -Filter "*$ten*.lnk").Count)"
