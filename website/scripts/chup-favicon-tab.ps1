# Chụp favicon trên tab trình duyệt (PB7, BRAND_ASSETS 15.2 điểm 5) - chạy trên Windows, gọi từ chup-favicon-tab.sh.
# Mở Edge bằng hồ sơ TẠM riêng (không dữ liệu người dùng, không đăng nhập, không đồng bộ), chụp đúng cửa sổ đó bằng
# PrintWindow (không chụp cả màn hình; --disable-gpu để vùng nội dung vẽ bằng phần mềm, PrintWindow mới chụp được), cắt dải tab, rồi đóng đúng các tiến trình của hồ sơ tạm.
param(
  [Parameter(Mandatory)][string]$Url,
  [Parameter(Mandatory)][ValidateSet('sang', 'toi')][string]$CheDo,
  [Parameter(Mandatory)][string]$Ra
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ChupCuaSo {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
'@
[void][ChupCuaSo]::SetProcessDPIAware()

$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$hoSo = Join-Path $env:TEMP ("tsuguard-chup-" + [guid]::NewGuid().ToString('N'))
$thamSo = @("--user-data-dir=`"$hoSo`"", '--no-first-run', '--no-default-browser-check', '--disable-sync',
  '--disable-extensions', '--disable-gpu', '--disable-features=msEdgeSidebarV2,msUndersideButton,EdgeCollections',
  '--window-position=40,40', '--window-size=900,600', '--new-window')
# Giao diện trình duyệt theo chế độ cần chụp, không theo Windows: ghi sẵn tuỳ chọn vào hồ sơ tạm (1 = Sáng, 2 = Tối).
$so = if ($CheDo -eq 'toi') { 2 } else { 1 }
New-Item -ItemType Directory -Force (Join-Path $hoSo 'Default') | Out-Null
$pref = '{"browser":{"theme":{"color_scheme":' + $so + ',"color_scheme2":' + $so + '}}}'
[IO.File]::WriteAllText((Join-Path $hoSo 'Default\Preferences'), $pref)
if ($CheDo -eq 'toi') { $thamSo += '--force-dark-mode' }
$thamSo += $Url

$p = Start-Process -FilePath $edge -ArgumentList $thamSo -PassThru
try {
  $h = [IntPtr]::Zero
  for ($i = 0; $i -lt 60 -and $h -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    $ung = Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" |
      Where-Object { $_.CommandLine -like "*$hoSo*" } | ForEach-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue } |
      Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -like '*Tsu Guard*' } | Select-Object -First 1
    if ($ung) { $h = $ung.MainWindowHandle }
  }
  if ($h -eq [IntPtr]::Zero) { throw 'không thấy cửa sổ Edge có tiêu đề Tsu Guard' }
  Start-Sleep -Seconds 3   # rồi vòng dưới đợi tới khi nội dung đã vẽ (tối đa ~60 s)

  # Chụp lại tới khi vùng nội dung (dưới thanh địa chỉ) đã vẽ - không còn một màu.
  $daDoi = $false
  for ($lan = 0; $lan -lt 30; $lan++) {
    $r = New-Object ChupCuaSo+RECT
    [void][ChupCuaSo]::GetWindowRect($h, [ref]$r)
    $w = $r.R - $r.L; $ht = $r.B - $r.T
    if ($bmp) { $bmp.Dispose() }
    $bmp = New-Object System.Drawing.Bitmap $w, $ht
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $hdc = $g.GetHdc()
    [void][ChupCuaSo]::PrintWindow($h, $hdc, 2)   # PW_RENDERFULLCONTENT
    $g.ReleaseHdc($hdc); $g.Dispose()
    $k = $w / 900.0; $mau = @{}
    for ($x = 20; $x -lt 880; $x += 10) { for ($y = 100; $y -lt 155; $y += 5) {
      $mau[$bmp.GetPixel([int]($x * $k), [int]($y * $k)).ToArgb()] = 1 } }
    # Đã vẽ: đợi thêm 2 s cho favicon thay biểu tượng đang tải rồi chụp lại MỘT lần nữa mới dừng.
    if ($mau.Count -gt 3) { if ($daDoi) { break }; $daDoi = $true }
    Start-Sleep -Seconds 2
  }
  if ($mau.Count -le 3) { throw 'trang chưa vẽ xong sau ~60 s - không ghi ảnh (máy quá tải? chạy lại)' }
  # Dải tab + thanh địa chỉ: 160 px logic phía trên (nhân theo DPI của cửa sổ).
  $tl = [Math]::Min($ht, [int](160 * ($w / 900.0)))
  $cat = $bmp.Clone((New-Object System.Drawing.Rectangle 0, 0, $w, $tl), $bmp.PixelFormat)
  $cat.Save($Ra, [System.Drawing.Imaging.ImageFormat]::Png)
  $cat.Dispose(); $bmp.Dispose()
  "ok $w x $tl -> $Ra"
} finally {
  Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" | Where-Object { $_.CommandLine -like "*$hoSo*" } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  # Tiến trình con của Edge nhả khoá tệp chậm: thử xoá hồ sơ tạm vài lần.
  for ($i = 0; $i -lt 10 -and (Test-Path $hoSo); $i++) {
    Start-Sleep -Seconds 1
    Remove-Item -Recurse -Force $hoSo -ErrorAction SilentlyContinue
  }
  if (Test-Path $hoSo) { Write-Warning "chưa xoá được hồ sơ tạm $hoSo" }
}
