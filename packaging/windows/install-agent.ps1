#Requires -RunAsAdministrator
param(
    [string]$Binary = (Join-Path $PSScriptRoot 'symbiotd-windows.exe'),
    [string]$Operator = [Security.Principal.WindowsIdentity]::GetCurrent().Name
)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $Binary -PathType Leaf)) {
    throw "Agent binary not found: $Binary"
}

$root = Join-Path $env:PROGRAMDATA 'Symbiot'
$bin = Join-Path $root 'bin'
$data = Join-Path $root 'data'
New-Item -ItemType Directory -Path $bin, $data -Force | Out-Null

# The service reads identity/observations as LocalSystem. The local operator
# group has pipe access, not direct access to the Agent's saved files.
& icacls.exe $data '/inheritance:r' '/grant:r' '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Could not protect the Agent data directory.' }

if (-not (Get-LocalGroup -Name 'SymbiotOperators' -ErrorAction SilentlyContinue)) {
    New-LocalGroup -Name 'SymbiotOperators' -Description 'Local access to the Symbiot monitoring Agent' | Out-Null
}
if (-not (Get-LocalGroupMember -Group 'SymbiotOperators' -ErrorAction SilentlyContinue |
    Where-Object { $_.Name -eq $Operator })) {
    Add-LocalGroupMember -Group 'SymbiotOperators' -Member $Operator
}

$installed = Join-Path $bin 'symbiotd-windows.exe'
$service = Get-Service -Name 'SymbiotAgent' -ErrorAction SilentlyContinue
if ($service -and $service.Status -ne 'Stopped') {
    Stop-Service -Name 'SymbiotAgent' -ErrorAction Stop
    $service.WaitForStatus('Stopped', [TimeSpan]::FromSeconds(30))
}
Copy-Item -LiteralPath $Binary -Destination $installed -Force
$command = '"' + $installed + '" --service'
if (-not $service) {
    New-Service -Name 'SymbiotAgent' -BinaryPathName $command -DisplayName 'Symbiot Agent' -StartupType Automatic | Out-Null
} else {
    & sc.exe config SymbiotAgent 'binPath=' $command 'start=' 'auto' | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Could not update the Symbiot Agent service path.' }
}
Start-Service -Name 'SymbiotAgent'
(Get-Service -Name 'SymbiotAgent').WaitForStatus('Running', [TimeSpan]::FromSeconds(30))

Write-Host "Symbiot Agent is running. Local pipe: \\.\pipe\SymbiotAgent"
Write-Host "Operator account: $Operator"
Write-Host 'Sign out and back in if this account was just added to SymbiotOperators.'
Write-Host 'For remote access, install OpenSSH Server separately and add its SSH account to SymbiotOperators.'
