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

# A release shows up a few minutes before its files do, and GitHub answers with a whole web page then.
function Get-ReleaseFile($name) {
  foreach ($try in 1..20) {
    try { Invoke-WebRequest "$base/$name" -OutFile "$tmp\$name" -UseBasicParsing; return }
    catch {
      if ([int]$_.Exception.Response.StatusCode -ne 404) { throw "Could not download ${name}: $($_.Exception.Message)" }
      Write-Host "$name is not there yet, trying again in 30 seconds ($try of 20)"
      Start-Sleep 30
    }
  }
  throw "$name is still not there. Look at https://github.com/nguyenhailong000/smooth-hl/releases"
}
Get-ReleaseFile $file
Get-ReleaseFile 'SHA256SUMS.txt'
$line = Get-Content "$tmp\SHA256SUMS.txt" | Where-Object { $_ -match "^[0-9a-fA-F]{64} [ *]$([regex]::Escape($file))$" }
if (-not $line) { throw "No sum for $file" }
if ((Get-FileHash "$tmp\$file" -Algorithm SHA256).Hash -ne $line.Substring(0, 64)) { throw 'The download does not match its sum' }

$data = Join-Path $env:LOCALAPPDATA 'Smooth'
if (Test-Path $data) {
  $copy = "$data-backup-" + (Get-Date -Format 'yyyyMMdd-HHmmss')
  Copy-Item $data $copy -Recurse
  Write-Host "Settings copied to $copy"
}

# The running copy would write over what is brought back.
Start-Process "$tmp\$file" '--quit' -Wait
Start-Process "$tmp\$file" '--recover' -Wait -RedirectStandardOutput "$tmp\recover.txt"
Get-Content "$tmp\recover.txt"

# Not -Wait: that would also wait for the copy that the installer starts, which runs on.
$p = Start-Process "$tmp\$file" '--install' -PassThru
$null = $p.Handle
$p.WaitForExit()
if ($p.ExitCode -ne 0) { throw "The installer ended with $($p.ExitCode)" }

# Start with Windows, so that nothing has to be set up again after a restart. The settings can switch it off.
$exe = Join-Path $env:LOCALAPPDATA 'Programs\Smooth\smooth.exe'
Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name Smooth -Value "`"$exe`""
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run' -Name Smooth -ErrorAction SilentlyContinue
Write-Host 'Installed, and set to start with Windows. smooth.exe --uninstall removes it again.'

