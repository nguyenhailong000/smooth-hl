# On a machine that is thrown away afterwards: brings settings back from where a packaged app would have left them,
# installs, then stops and starts the installed copy twice and looks whether everything is still there.
param([string]$Exe)
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'This writes over the settings of whoever runs it. It is for CI only.' }
$env:SMOOTH_TEST = '1'
$data = Join-Path $env:LOCALAPPDATA 'Smooth'
$hidden = Join-Path $env:LOCALAPPDATA 'Packages\Test_0\LocalCache\Local\Smooth'
New-Item -ItemType Directory -Force $data, $hidden | Out-Null
$calendar = Join-Path $env:RUNNER_TEMP 'a.ics'
Set-Content $calendar "BEGIN:VCALENDAR`r`nEND:VCALENDAR"
[IO.File]::WriteAllText("$data\config.toml", "[general]`nwelcomed = true`nupdates = false`nalt_space = false`n")
[IO.File]::WriteAllText("$hidden\config.toml", "[weather.town]`nname = `"Hanoi`"`nregion = `"Vietnam`"`nlat = 21.03`nlon = 105.85`n[feeds]`ncalendars = ['$calendar']`n")

function Run($file, $what) {
  $p = Start-Process $file $what -PassThru
  $null = $p.Handle
  if (-not $p.WaitForExit(60000)) { throw "$what did not end" }
  if ($p.ExitCode -ne 0) { throw "$what ended with $($p.ExitCode)" }
}
function Check($when) {
  $text = Get-Content "$data\config.toml" -Raw
  foreach ($want in 'name = "Hanoi"', 'a.ics', 'alt_space = false') {
    if (-not $text.Contains($want)) { throw "${when}: '$want' is gone" }
  }
  Write-Host "${when}: settings are there"
}

Run $Exe '--recover'
Check 'after recovery'
Run $Exe '--install'
$installed = Join-Path $env:LOCALAPPDATA 'Programs\Smooth\smooth.exe'
foreach ($round in 1, 2) {
  Start-Sleep 20
  if (-not (Get-Process smooth -ErrorAction SilentlyContinue)) { throw "round ${round}: the installed copy does not run" }
  Run $installed '--quit'
  Check "after stop $round"
  if ($round -eq 1) { Start-Process $installed }
}
