# Installs the latest release of smooth-hl for the current user: checks the download, keeps a copy of the
# settings, then lets Smooth install itself.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$arm = $env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64'
$file = if ($arm) { 'smooth-arm64.exe' } else { 'smooth.exe' }
$base = 'https://github.com/nguyenhailong000/smooth-hl/releases/latest/download'
$tmp = Join-Path $env:TEMP ("smooth-hl-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null

Invoke-WebRequest "$base/$file" -OutFile "$tmp\$file" -UseBasicParsing
Invoke-WebRequest "$base/SHA256SUMS.txt" -OutFile "$tmp\SHA256SUMS.txt" -UseBasicParsing
$line = Get-Content "$tmp\SHA256SUMS.txt" | Where-Object { $_ -match "^[0-9a-fA-F]{64} [ *]$([regex]::Escape($file))$" }
if (-not $line) { throw "No sum for $file" }
if ((Get-FileHash "$tmp\$file" -Algorithm SHA256).Hash -ne $line.Substring(0, 64)) { throw 'The download does not match its sum' }

$data = Join-Path $env:LOCALAPPDATA 'Smooth'
if (Test-Path $data) {
  $copy = "$data-backup-" + (Get-Date -Format 'yyyyMMdd-HHmmss')
  Copy-Item $data $copy -Recurse
  Write-Host "Settings copied to $copy"
}

$p = Start-Process "$tmp\$file" '--install' -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "The installer ended with $($p.ExitCode)" }
Write-Host 'Installed. smooth.exe --uninstall removes it again.'
