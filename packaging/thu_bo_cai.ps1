# Cài ngầm bộ cài NSIS vào tài khoản đang chạy, kiểm đủ tệp, chạy CLI, rồi gỡ. CHỈ dùng trên runner CI (ghi vào %LOCALAPPDATA%).
#   pwsh packaging/thu_bo_cai.ps1 -BoCai <tệp .exe> -Tep tsuguard.exe,LICENSE.txt
# Dùng PowerShell, không dùng Git Bash: MSYS đổi đối số `/S` thành `S:/`, bộ cài mất cờ ngầm và treo.
param(
  [Parameter(Mandatory)] [string] $BoCai,
  [Parameter(Mandatory)] [string[]] $Tep
)
$ErrorActionPreference = 'Stop'
$goc = Join-Path $env:LOCALAPPDATA 'Tsu Guard'

function Chay-Ngam([string] $exe) {
  $p = Start-Process -FilePath $exe -ArgumentList '/S' -PassThru
  $null = $p.Handle  # giữ handle, nếu không ExitCode có thể rỗng
  if (-not $p.WaitForExit(180000)) { $p.Kill(); throw "Quá 3 phút, có thể đang chờ giao diện: $exe" }
  if ($p.ExitCode -ne 0) { throw "Mã thoát $($p.ExitCode): $exe" }
}

Chay-Ngam (Resolve-Path $BoCai).Path
foreach ($f in $Tep + 'uninstall.exe') {
  if (-not (Test-Path (Join-Path $goc $f))) {
    Get-ChildItem $goc -Recurse -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }
    throw "Bộ cài thiếu $f"
  }
}
& (Join-Path $goc 'tsuguard.exe') --version
if ($LASTEXITCODE -ne 0) { throw "tsuguard --version lỗi $LASTEXITCODE" }

# Trình gỡ NSIS tự chép sang thư mục tạm rồi trả về ngay, nên phải chờ tệp biến mất.
Chay-Ngam (Join-Path $goc 'uninstall.exe')
$han = (Get-Date).AddSeconds(60)
while (Test-Path (Join-Path $goc 'tsuguard.exe')) {
  if ((Get-Date) -gt $han) { throw 'Gỡ xong mà tsuguard.exe vẫn còn' }
  Start-Sleep -Milliseconds 500
}
Write-Output 'Cài ngầm, đủ tệp, chạy được, gỡ sạch.'
