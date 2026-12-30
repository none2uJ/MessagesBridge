# Installs or repairs the Python Bluetooth transport component. app\data is never touched.
param([string]$Dir = (Join-Path $env:USERPROFILE 'iPhoneBridge'))
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$commit = 'd26a4a5983ccd9ef0fa359274539c0ca03a41407'   # the version Messages was made for
$lock = New-Object Threading.Mutex($false, 'MessagesBridgeInstall')
try { [void]$lock.WaitOne() } catch [Threading.AbandonedMutexException] {}

$log = Join-Path $env:USERPROFILE 'MessagesSetup.log'
Set-Content $log "Messages setup, $(Get-Date)" -ErrorAction SilentlyContinue
function Log($text) { Write-Host $text; Add-Content $log "$text" -ErrorAction SilentlyContinue }
# Runs a program, keeping everything it prints in the log. Its warnings must not stop the script.
function Run($exe, [string[]]$arguments) {
    $ErrorActionPreference = 'Continue'
    & $exe @arguments 2>&1 | ForEach-Object { Log "$_" }
    Log "(exit code $LASTEXITCODE)"
}

# Messages looks for Python in the current user's registry, so only that counts
function Find-Python {
    foreach ($v in '3.14', '3.13') {
        $p = (Get-ItemProperty "HKCU:\Software\Python\PythonCore\$v\InstallPath" -ErrorAction SilentlyContinue).ExecutablePath
        if ($p -and (Test-Path $p)) { return $p }
    }
}

$tmp = Join-Path ([IO.Path]::GetTempPath()) ('messagesbridge-transport-' + [guid]::NewGuid().ToString('N'))
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Log 'Setting up the Bluetooth transport component. This can take a few minutes. Keep this window open.'
    $py = Find-Python
    if (-not $py) {
        Log 'Installing Python 3.13...'
        if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { throw 'Install Python 3.13 from python.org, then try again.' }
        Run 'winget' @('install', '--id', 'Python.Python.3.13', '--exact', '--source', 'winget', '--scope', 'user', '--silent', '--accept-package-agreements', '--accept-source-agreements')
        $py = Find-Python
        if (-not $py) { throw 'Python did not install.' }
    }
    Log "Using $py"
    Log 'Downloading the Bluetooth transport component...'
    New-Item -ItemType Directory -Path $tmp | Out-Null
    Invoke-WebRequest -UseBasicParsing -Uri "https://github.com/geographerj/iphone-bridge/archive/$commit.zip" -OutFile "$tmp\code.zip"
    Expand-Archive "$tmp\code.zip" $tmp
    New-Item -ItemType Directory -Force -Path $Dir | Out-Null
    Copy-Item (Join-Path $tmp "iphone-bridge-$commit\*") $Dir -Recurse -Force
    New-Item -ItemType Directory -Force -Path "$Dir\app\data" | Out-Null
    Log 'Installing the packages it needs...'
    $pip = @('-m', 'pip', 'install', '--disable-pip-version-check', '-r', "$Dir\requirements.txt")
    Run $py $pip
    if ($LASTEXITCODE -ne 0) { Log 'Trying once more...'; Run $py ($pip + '--user') }
    if ($LASTEXITCODE -ne 0) { throw 'The packages did not install.' }
} catch {
    Log "FAILED: $($_.Exception.Message)"
    Read-Host 'Press Enter to close'
    exit 1
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
