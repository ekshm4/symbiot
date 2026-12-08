$ErrorActionPreference = 'Stop'

try {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = [Security.Principal.WindowsPrincipal]::new($identity)
    if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Open Install-Symbiot.cmd normally from the Windows account that will use Symbiot.'
    }

    $agentScript = Join-Path $PSScriptRoot 'install-agent.ps1'
    $agentBinary = Join-Path $PSScriptRoot 'symbiotd-windows.exe'
    $desktopSetup = Join-Path $PSScriptRoot 'Symbiot-Desktop-Setup.exe'
    foreach ($file in @($agentScript, $agentBinary, $desktopSetup)) {
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "Missing package file: $file. Extract the entire ZIP before starting setup."
        }
    }

    # Quoted PowerShell literals preserve spaces and apostrophes in paths and names.
    $scriptLiteral = "'" + $agentScript.Replace("'", "''") + "'"
    $operatorLiteral = "'" + $identity.Name.Replace("'", "''") + "'"
    $command = '$ErrorActionPreference = "Stop"; try {{ & {0} -Operator {1}; exit 0 }} catch {{ Write-Error -ErrorAction Continue $_; exit 1 }}' -f $scriptLiteral, $operatorLiteral
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($command))
    Write-Host 'Approve the Windows elevation prompt to install the Symbiot Agent service.'
    $arguments = '-NoProfile', '-ExecutionPolicy', 'RemoteSigned', '-EncodedCommand', $encoded
    $agent = Start-Process (Join-Path $PSHOME 'powershell.exe') -Verb RunAs -Wait -PassThru -ArgumentList $arguments
    if ($agent.ExitCode -ne 0) {
        throw "Agent setup did not complete (exit code $($agent.ExitCode))."
    }

    Write-Host 'Installing the Symbiot desktop for your account.'
    $desktop = Start-Process -FilePath $desktopSetup -ArgumentList '/S' -Wait -PassThru
    if ($desktop.ExitCode -ne 0) {
        throw "Desktop setup failed (exit code $($desktop.ExitCode)). The Agent is installed. Run setup again to retry."
    }

    Write-Host 'Setup complete. Sign out of Windows and back in to refresh Agent access, then open Symbiot from Start.'
    exit 0
} catch {
    Write-Error -ErrorAction Continue $_
    exit 1
}
