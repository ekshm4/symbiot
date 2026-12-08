$ErrorActionPreference = 'Stop'
$step = 'pipe'
$desktop = $null
$probe = $null
$listener = $null
$client = $null
$accepted = $null
$failure = $null
$installDir = Join-Path $PWD 'desktop'
try {
    $identity = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
    if ($identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Desktop smoke test requires a standard user.'
    }
    $pipe = [IO.Pipes.NamedPipeClientStream]::new('.', 'SymbiotAgent', [IO.Pipes.PipeDirection]::InOut)
    try {
        $pipe.Connect(10000)
        $reader = [IO.StreamReader]::new($pipe)
        $writer = [IO.StreamWriter]::new($pipe, [Text.UTF8Encoding]::new($false))
        $writer.AutoFlush = $true
        $writer.WriteLine('{"jsonrpc":"2.0","id":1,"method":"system.hello","params":{"protocol":"1.0"}}')
        $hello = $reader.ReadLineAsync()
        if (-not $hello.Wait(10000)) { throw 'Agent handshake timed out.' }
        $reply = $hello.Result | ConvertFrom-Json
        if ($reply.id -ne 1 -or $reply.result.protocol -ne '1.0' -or $reply.result.agent.platform -ne 'windows') {
            throw 'Unexpected Agent handshake.'
        }
        $writer.WriteLine('{"jsonrpc":"2.0","id":2,"method":"system.status","params":{}}')
        $status = $reader.ReadLineAsync()
        if (-not $status.Wait(10000)) { throw 'Agent status timed out.' }
        $reply = $status.Result | ConvertFrom-Json
        if ($reply.id -ne 2 -or $reply.result.platform -ne 'windows') { throw 'Unexpected Agent status.' }
    } finally {
        $pipe.Dispose()
    }

    $step = 'install-desktop'
    $setup = Start-Process "$PWD\setup.exe" -ArgumentList "/S /D=$installDir" -Wait -PassThru
    if ($setup.ExitCode -ne 0) { throw "Desktop installer exited with code $($setup.ExitCode)." }
    $exe = @(Get-ChildItem $installDir -Filter '*.exe' | Where-Object Name -ne 'uninstall.exe')
    if ($exe.Count -ne 1) { throw 'Expected one installed desktop executable.' }

    $step = 'desktop-observation'
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $probeName = 'SymbiotSmokeProbe'
    Copy-Item "$env:SystemRoot\System32\ping.exe" "$PWD\$probeName.exe"
    $probe = Start-Process "$PWD\$probeName.exe" -ArgumentList '-t 127.0.0.1' -WindowStyle Hidden -PassThru
    $desktop = Start-Process $exe[0].FullName -PassThru
    $deadline = [datetime]::UtcNow.AddSeconds(60)
    $found = $false
    $sawWindow = $false
    $sawServices = $false
    $sawSearch = $false
    $openServices = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Services tree')
    $searchPrograms = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Search apps and programs')
    while ([datetime]::UtcNow -lt $deadline -and -not $found) {
        $desktop.Refresh()
        if ($desktop.HasExited) { throw 'Desktop exited during smoke test.' }
        if ($desktop.MainWindowHandle) {
            $sawWindow = $true
            $window = [Windows.Automation.AutomationElement]::FromHandle($desktop.MainWindowHandle)
            $scope = [Windows.Automation.TreeScope]::Descendants
            $services = $window.FindFirst($scope, $openServices)
            $search = $window.FindFirst($scope, $searchPrograms)
            if ($search) {
                $sawSearch = $true
                $value = $null
                if ($search.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$value) -and
                    $value.Current.Value -ne $probeName) {
                    $value.SetValue($probeName)
                }
            } elseif ($services) {
                $sawServices = $true
                $invoke = $null
                if ($services.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) {
                    $invoke.Invoke()
                }
            }
            $elements = $window.FindAll($scope, [Windows.Automation.Condition]::TrueCondition)
            foreach ($element in $elements) {
                if ($element.Current.Name -like "*$probeName*") { $found = $true; break }
            }
        }
        if (-not $found) { Start-Sleep -Seconds 1 }
    }
    if (-not $found) {
        throw "Probe absent from accessibility tree (window: $sawWindow; Services navigation: $sawServices; program search: $sawSearch; probe exited: $($probe.HasExited))."
    }

    $step = 'globe-observation'
    # A real loopback TCP connection stays open across polling intervals.
    $listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $client = [Net.Sockets.TcpClient]::new()
    $client.Connect([Net.IPAddress]::Loopback, $listener.LocalEndpoint.Port)
    $accepted = $listener.AcceptTcpClient()
    $globeName = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Globe')
    $globe = $window.FindFirst($scope, $globeName)
    $navigate = $null
    if (-not $globe -or -not $globe.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$navigate)) {
        throw 'Globe navigation is missing.'
    }
    $navigate.Invoke()
    $deadline = [datetime]::UtcNow.AddSeconds(45)
    $found = $false
    while ([datetime]::UtcNow -lt $deadline -and -not $found) {
        foreach ($element in $window.FindAll($scope, [Windows.Automation.Condition]::TrueCondition)) {
            if ($element.Current.Name -like '*127.0.0.1*') { $found = $true; break }
        }
        if (-not $found) { Start-Sleep -Seconds 1 }
    }
    if (-not $found) { throw 'Globe did not show the captured loopback TCP endpoint.' }
} catch {
    $failure = "$step - $($_.Exception.Message)"
} finally {
    try {
        if ($accepted) { $accepted.Dispose() }
        if ($client) { $client.Dispose() }
        if ($listener) { $listener.Stop() }
        foreach ($process in @($desktop, $probe)) {
            if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id }
        }
        $uninstaller = Join-Path $installDir 'uninstall.exe'
        if (Test-Path $uninstaller) {
            $uninstall = Start-Process $uninstaller -ArgumentList '/S' -Wait -PassThru
            if ($uninstall.ExitCode -ne 0 -or (Test-Path $uninstaller)) {
                throw 'Desktop uninstall failed.'
            }
        } elseif (Test-Path $installDir) {
            throw 'Desktop installation exists without an uninstaller.'
        }
    } catch {
        $failure = "$failure Cleanup - $($_.Exception.Message)"
    }
}
if ($failure) {
    Set-Content failure.txt $failure
    exit 1
}
Set-Content success.txt 'Desktop observation and uninstall verified.'
