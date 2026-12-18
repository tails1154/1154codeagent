$ErrorActionPreference = 'Stop'

$repo = if ($env:ROOKCODE_REPO) { $env:ROOKCODE_REPO } else { 'tails1154/rookcode' }
$installDir = Join-Path $env:LOCALAPPDATA 'rookcode\bin'
$installPath = Join-Path $installDir 'rookcode.exe'
$api = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers @{ 'User-Agent' = 'rookcode-installer' }
$asset = $api.assets | Where-Object { $_.name -eq 'rookcode-windows-x86_64.exe' } | Select-Object -First 1
if (-not $asset) { throw 'The latest release has no Windows x86_64 binary.' }

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
$temporary = Join-Path $env:TEMP ("rookcode-{0}.exe" -f ([guid]::NewGuid()))
try {
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $temporary
    Move-Item -Force $temporary $installPath
} finally {
    if (Test-Path $temporary) { Remove-Item -Force $temporary }
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not (($userPath -split ';') -contains $installDir)) {
    [Environment]::SetEnvironmentVariable('Path', (($userPath.TrimEnd(';') + ';' + $installDir).Trim(';')), 'User')
}

Write-Host "Installed $installPath"
Write-Host 'Open a new PowerShell window, then run:'
Write-Host '  rookcode setup'
