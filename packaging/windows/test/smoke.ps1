#Requires -RunAsAdministrator
param(
    [Parameter(Mandatory)][string]$DesktopArtifact,
    [Parameter(Mandatory)][string]$AgentArtifact,
    [string]$ResultPath = "$PWD/smoke-result.json"
)

$ErrorActionPreference = 'Stop'
$result = @{ status = 'fail'; failed_step = 'preflight'; details = '' }
$root = Join-Path $env:ProgramData 'Symbiot'
$user = 'SymbiotSmoke'
$group = 'SymbiotOperators'
$work = $null
$ownsInstall = $false
$ownsUser = $false
try {
    if ((Test-Path $root) -or (Get-Service SymbiotAgent -ErrorAction SilentlyContinue) -or
        (Get-LocalGroup $group -ErrorAction SilentlyContinue) -or
        (Get-LocalUser $user -ErrorAction SilentlyContinue)) {
        throw 'Smoke test requires a clean disposable Windows installation.'
    }
    $installer = @(Get-ChildItem $DesktopArtifact -Recurse -Filter '*.exe')
    $agent = @(Get-ChildItem $AgentArtifact -Recurse -Filter 'symbiotd-windows.exe')
    $installAgent = @(Get-ChildItem $AgentArtifact -Recurse -Filter 'install-agent.ps1')
    if ($installer.Count -ne 1 -or $agent.Count -ne 1 -or $installAgent.Count -ne 1) {
        throw 'Expected one desktop installer, one Agent executable and one Agent install script.'
    }

    $result.failed_step = 'install-agent'
    $work = New-Item -ItemType Directory (Join-Path $env:PUBLIC ([guid]::NewGuid().ToString()))
    $password = ConvertTo-SecureString ("aZ9!" + [guid]::NewGuid()) -AsPlainText -Force
    New-LocalUser $user -Password $password | Out-Null
    $ownsUser = $true
    $account = "$env:COMPUTERNAME\$user"
    $ownsInstall = $true
    & $installAgent[0].FullName -Binary $agent[0].FullName -Operator $account
    if ((Get-Service SymbiotAgent).Status -ne 'Running') { throw 'Agent service did not start.' }

    $result.failed_step = 'desktop-and-pipe'
    Copy-Item $installer[0].FullName (Join-Path $work 'setup.exe')
    Copy-Item (Join-Path $PSScriptRoot 'operator.ps1') $work
    & icacls.exe $work.FullName '/grant' "${account}:(OI)(CI)M" | Out-Null
    if ($LASTEXITCODE) { throw 'Could not grant the test operator access to the smoke directory.' }
    $credential = [pscredential]::new($account, $password)
    $worker = Start-Process (Get-Command powershell.exe).Source -Credential $credential -LoadUserProfile -PassThru -WorkingDirectory $work.FullName -ArgumentList '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File operator.ps1'
    # Retain the cross-user process handle before the worker exits.
    $null = $worker.Handle
    if (-not $worker.WaitForExit(240000)) {
        & taskkill.exe /PID $worker.Id /T /F | Out-Null
        throw 'Standard-user smoke test timed out.'
    }
    $workerError = Join-Path $work 'failure.txt'
    if (Test-Path $workerError) { throw (Get-Content $workerError -Raw) }
    if (-not (Test-Path (Join-Path $work 'success.txt'))) {
        $exitCode = if ($null -eq $worker.ExitCode) { 'unavailable' } else { $worker.ExitCode }
        throw "Standard-user worker did not report a result (exit code: $exitCode). Check whether Windows PowerShell could load operator.ps1 under the test account."
    }
    if ($null -ne $worker.ExitCode -and $worker.ExitCode -ne 0) {
        throw "Standard-user smoke test exited with code $($worker.ExitCode)."
    }
    $result = @{ status = 'pass'; failed_step = ''; details = 'Standard user saw the observed process and captured TCP endpoint in Globe. Desktop uninstalled.' }
} catch {
    $result.details = $_.Exception.Message
} finally {
    try {
        if ($ownsInstall) {
            if (Get-Service SymbiotAgent -ErrorAction SilentlyContinue) {
                Stop-Service SymbiotAgent
                & sc.exe delete SymbiotAgent | Out-Null
                if ($LASTEXITCODE) { throw 'Service removal failed.' }
            }
            if (Get-LocalGroup $group -ErrorAction SilentlyContinue) { Remove-LocalGroup $group }
            if (Test-Path $root) { Remove-Item $root -Recurse -Force }
            if ((Get-Service SymbiotAgent -ErrorAction SilentlyContinue) -or
                (Get-LocalGroup $group -ErrorAction SilentlyContinue) -or (Test-Path $root)) {
                throw 'Agent install state remains after cleanup.'
            }
        }
    } catch {
        if ($result.status -eq 'pass') { $result.failed_step = 'cleanup-agent' }
        $result.status = 'fail'
        $result.details += " Cleanup: $($_.Exception.Message)"
    }
    try {
        if ($ownsUser) { Remove-LocalUser $user }
        if ($work) { Remove-Item $work.FullName -Recurse -Force }
    } finally {
        $result | ConvertTo-Json -Compress | Set-Content $ResultPath -Encoding utf8
    }
}
if ($result.status -ne 'pass') { throw $result.details }
