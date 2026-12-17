$ErrorActionPreference = 'Stop'

$repo = if ($env:CODEAGENT1154_REPO) { $env:CODEAGENT1154_REPO } else { 'tails1154/1154codeagent' }
$installDir = Join-Path $env:LOCALAPPDATA '1154codeagent\bin'
$installPath = Join-Path $installDir '1154codeagent.exe'
$api = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers @{ 'User-Agent' = '1154codeagent-installer' }
$asset = $api.assets | Where-Object { $_.name -eq '1154codeagent-windows-x86_64.exe' } | Select-Object -First 1
if (-not $asset) { throw 'The latest release has no Windows x86_64 binary.' }

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
$temporary = Join-Path $env:TEMP ("1154codeagent-{0}.exe" -f ([guid]::NewGuid()))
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
Write-Host '  1154codeagent setup'
