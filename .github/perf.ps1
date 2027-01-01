# Runs copies of Smooth beside the taskbar, one at a time, and reports what each costs while nothing happens.
param([string]$Upstream, [string]$Fork)
$ErrorActionPreference = 'Stop'
$symbols = 'FMC HPG MWG ACB CTG MBB VPB TCB TV2 DP3 CTD FPT VHC FRT MSN SGN ABT PHP VCB STB HDB NNC F88'.Split(' ')
$list = ($symbols | ForEach-Object { "`"$_`"" }) -join ', '
$plain = "[general]`nwelcomed = true`nupdates = false`n"
$stocks = $plain + "[bar]`norder = [`"disk`", `"memory`", `"cpu`", `"status`", `"pill`", `"apps`", `"ai`", `"stocks`"]`n[feeds]`nstocks = [$list]`n"
$cases = @(
  @{ name = 'upstream 0.7.1'; exe = $Upstream; config = $plain },
  @{ name = 'fork'; exe = $Fork; config = $plain },
  @{ name = 'fork, stock island, 23 symbols, no key'; exe = $Fork; config = $stocks }
)
$rows = @()
foreach ($round in 1..3) {
  foreach ($case in $cases) {
    $dir = Join-Path $env:RUNNER_TEMP ([guid]::NewGuid())
    New-Item -ItemType Directory $dir | Out-Null
    [IO.File]::WriteAllText("$dir\config.toml", $case.config)
    $env:SMOOTH_HOME = $dir
    $env:SMOOTH_TEST = '1'
    $p = Start-Process $case.exe '--try' -PassThru -RedirectStandardError "$dir\err.txt"
    Start-Sleep 45
    if ($p.HasExited) { Get-Content "$dir\err.txt"; throw "$($case.name) ended with $($p.ExitCode)" }
    $p.Refresh(); $cpu = $p.TotalProcessorTime.TotalMilliseconds
    Start-Sleep 60
    $p.Refresh()
    $own = (Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($p.Id)").WorkingSetPrivate
    $rows += [pscustomobject]@{
      case = $case.name; round = $round
      private_ws_MB = [math]::Round($own / 1MB, 1)
      working_set_MB = [math]::Round($p.WorkingSet64 / 1MB, 1)
      cpu_ms_per_min = [math]::Round($p.TotalProcessorTime.TotalMilliseconds - $cpu)
      threads = $p.Threads.Count; handles = $p.HandleCount
    }
    Stop-Process -Id $p.Id -Force
    $p.WaitForExit()
  }
}
$rows | Format-Table -AutoSize | Out-String -Width 200 | Write-Host
$median = { param($g, $k) ($g.Group.$k | Sort-Object)[1] }
$md = "| case | private WS MB | working set MB | CPU ms per idle minute | threads | handles |`n|---|---|---|---|---|---|`n"
foreach ($g in $rows | Group-Object case) {
  $md += "| $($g.Name) | $(& $median $g private_ws_MB) | $(& $median $g working_set_MB) | $(& $median $g cpu_ms_per_min) | $(& $median $g threads) | $(& $median $g handles) |`n"
}
Write-Host "MEDIANS of 3 runs ($env:RUNNER_ARCH)"
Write-Host $md
$md | Add-Content $env:GITHUB_STEP_SUMMARY
