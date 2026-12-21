# Solo en el runner hospedado de este workflow. La VM se descarta al terminar.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_REPOSITORY -ne 'Mastermindjr/WindowsExplorerPersonal') { throw 'Solo CI desechable' }
auditpol /set '/subcategory:{0CCE9226-69AE-11D9-BED3-505054503030}' /success:enable /failure:enable
if ($LASTEXITCODE) { throw 'auditpol' }
wevtutil sl Microsoft-Windows-DNS-Client/Operational /e:true
if ($LASTEXITCODE) { throw 'DNS' }
function Read-Flow($Since, $Name) {
    $events = Get-WinEvent -FilterHashtable @{LogName='Security'; Id=5156,5157; StartTime=$Since} -ErrorAction SilentlyContinue
    foreach ($event in $events) {
        $fields = @{}
        foreach ($item in ([xml]$event.ToXml()).Event.EventData.Data) { $fields[$item.Name] = $item.'#text' }
        if ($fields.Application -like "*\$Name") { "$($event.Id) protocolo=$($fields.Protocol) puerto=$($fields.DestPort)" }
    }
}
function Block-Program($Exe, $Label) {
    New-NetFirewallRule -DisplayName "Audit-$Label" -Direction Outbound -Program $Exe -Action Block -Profile Any | Out-Null
}
$control = (Get-Command curl.exe).Source
Block-Program $control 'control'
$start = Get-Date
& $control --noproxy '*' --connect-timeout 2 --silent http://192.0.2.1/ -o NUL
$global:LASTEXITCODE = 0
Start-Sleep -Seconds 3
if (!(Read-Flow $start 'curl.exe' | Where-Object { $_ -like '5157 *' })) { throw 'Control WFP no validado' }
Write-Output 'Control 5157 confirmado'
$invalid = $false
foreach ($mode in 'original','local') {
    $dir = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP "Teka-$mode")
    $exe = Join-Path $dir.FullName 'Teka.exe'
    Copy-Item teka/target/release/Teka.exe $exe
    if ($mode -eq 'local') {
        '{"welcomed":true,"nav":{"update_check":false,"autostart":false,"background":false,"events_on":false,"index_on":false,"backup_auto":false}}' | Set-Content (Join-Path $dir.FullName 'teka.json') -Encoding utf8NoBOM
    }
    Block-Program $exe $mode
    $start = Get-Date
    $proc = Start-Process -FilePath $exe -WorkingDirectory $dir.FullName -WindowStyle Hidden -PassThru
    Start-Sleep -Seconds 35
    $proc.Refresh()
    Write-Output "$mode exited=$($proc.HasExited) window=$($proc.MainWindowHandle -ne 0)"
    if ($proc.HasExited) { $invalid = $true }
    else {
        [void]$proc.CloseMainWindow()
        if (!$proc.WaitForExit(5000)) { $proc.Kill(); $proc.WaitForExit() }
    }
    Start-Sleep -Seconds 3
    $flows = @(Read-Flow $start 'teka.exe')
    $dns = @(Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-DNS-Client/Operational';StartTime=$start} -ErrorAction SilentlyContinue | Where-Object { $_.ProcessId -eq $proc.Id })
    $github = @($dns | Where-Object { $_.ToXml() -match 'api\.github\.com' })
    Write-Output "$mode WFP=$($flows.Count) DNS=$($dns.Count) api.github.com=$($github.Count)"
    $flows | Group-Object | Select-Object Name,Count | Format-Table
    if ($mode -eq 'original' -and !$github.Count -and !$flows.Count) { $invalid = $true }
    if ($mode -eq 'local' -and ($flows.Count -or $dns.Count)) { $invalid = $true }
}
if ($invalid) { throw 'Verificar actividad o arranque inconcluso' }
