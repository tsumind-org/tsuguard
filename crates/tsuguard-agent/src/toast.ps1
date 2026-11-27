# Tsu Guard (P3, ADR-0003): nhận thông báo ĐÃ CHE dạng JSON, mỗi dòng một thông báo, qua STDIN; hiện toast Windows.
# Được nạp qua -EncodedCommand: argv chỉ chứa MÃ, không bao giờ chứa dữ liệu.
# Dựng XML bằng API DOM (InnerText) - không ghép chuỗi - nên dữ liệu không thể chèn thẻ XML.
# CHỈ dùng kiểu .NET/WinRT, KHÔNG dùng cmdlet của module Microsoft.PowerShell.Utility (ConvertFrom-Json,
# New-Object, Out-File...): trên máy thật module đó có thể hỏng (gặp 26/11/2026, DLL trong GAC bị xoá header).
$ErrorActionPreference = 'Stop'
[Console]::InputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$null = [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
$null = [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime]
$null = [System.Reflection.Assembly]::Load('System.Web.Extensions, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35')
$json = [System.Web.Script.Serialization.JavaScriptSerializer]::new()
# AUMID của PowerShell (có sẵn, không cần đăng ký). AUMID riêng TsuDEV.TsuGuard qua lối tắt Start menu: P7.
$appId = '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe'
$notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId)
[Console]::Out.WriteLine('READY')
[Console]::Out.Flush()
while ($null -ne ($line = [Console]::In.ReadLine())) {
    $sw = [Diagnostics.Stopwatch]::StartNew()
    try {
        $msg = $json.DeserializeObject($line)
        $xml = [Windows.Data.Xml.Dom.XmlDocument]::new()
        $toast = $xml.CreateElement('toast')
        $visual = $xml.CreateElement('visual')
        $binding = $xml.CreateElement('binding')
        $binding.SetAttribute('template', 'ToastGeneric')
        foreach ($key in @('title', 'body', 'source')) {
            $text = [string]$msg[$key]
            $node = $xml.CreateElement('text')
            $node.InnerText = $text.Substring(0, [Math]::Min($text.Length, 300))
            $null = $binding.AppendChild($node)
        }
        $null = $visual.AppendChild($binding)
        $null = $toast.AppendChild($visual)
        $null = $xml.AppendChild($toast)
        $notification = [Windows.UI.Notifications.ToastNotification]::new($xml)
        $notification.Tag = [string]$msg['id']
        $notification.Group = 'tsuguard'
        $notifier.Show($notification)
        [Console]::Out.WriteLine("OK $($sw.ElapsedMilliseconds)")
    } catch {
        # Chỉ in tên kiểu lỗi: thông điệp lỗi có thể chứa dữ liệu đầu vào.
        [Console]::Out.WriteLine("ERR $($_.Exception.GetType().Name)")
    }
    [Console]::Out.Flush()
}
