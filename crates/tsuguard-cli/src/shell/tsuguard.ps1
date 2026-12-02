# Tsu Guard - tích hợp PowerShell (S3 dòng lệnh, S5 phát hành). Sinh bởi `tsuguard shell init pwsh`.
# Gỡ: `tsuguard uninstall --shell pwsh`. Tắt tạm trong phiên: `$env:TSUGUARD_SHELL = 'off'`.
# Dòng lệnh chứa secret ⇒ cảnh báo + không ghi vào lịch sử PSReadLine (AddToHistoryHandler trả $false). Dòng lệnh chỉ
# đi qua stdin tới tsuguard cục bộ, không lưu, không gửi đi đâu (PRIVACY.md). Chạy được trên Windows PowerShell 5.1 và
# PowerShell 7.
if ($global:__TsuGuardShellLoaded) { return }
$global:__TsuGuardShellLoaded = $true
$global:__TsuGuardBin = @TSUGUARD@

function global:__TsuGuardCheck([string]$Line) {
    if ($env:TSUGUARD_SHELL -eq 'off' -or [string]::IsNullOrWhiteSpace($Line)) { return 0 }
    try {
        $OutputEncoding = New-Object System.Text.UTF8Encoding $false
        $null = $Line | & $global:__TsuGuardBin hook shell --shell pwsh
        return $LASTEXITCODE
    } catch {
        return 0
    }
}

if (Get-Command Set-PSReadLineOption -ErrorAction SilentlyContinue) {
    $global:__TsuGuardPrevHandler = (Get-PSReadLineOption).AddToHistoryHandler
    Set-PSReadLineOption -AddToHistoryHandler {
        param([string]$line)
        if ((__TsuGuardCheck $line) -eq 1) { return $false }
        $prev = $global:__TsuGuardPrevHandler
        if ($null -eq $prev) { return $true }
        if ($prev -is [scriptblock]) { return (& $prev $line) }
        return $prev.Invoke($line)
    }
}
#@PUBLISH@
