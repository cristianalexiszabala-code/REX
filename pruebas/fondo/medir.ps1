# Mide cuánta RAM y gráfica gasta rex-fondo en un PC de verdad (unos dos minutos).
# Minimiza las ventanas para que el fondo se vea, y al final lo quita y las devuelve.
# Uso: node configs.js CONFIGS; medir.ps1 EXE CONFIGS
param($exe, $configs)
$exe = (Resolve-Path $exe).Path; $configs = (Resolve-Path $configs).Path
$cal = @{ ahorro = @(1, 15, 8); media = @(1, 24, 15); alta = @(1, 60, 30) }
$sh = New-Object -ComObject Shell.Application; $sh.MinimizeAll()
$filas = @()
function Estado($d) {
  Remove-Item "$d\estado.json" -ErrorAction Ignore; Start-Process $exe -ArgumentList '--estado', '--carpeta', "`"$d`"" -Wait
  for ($i = 0; $i -lt 30 -and !(Test-Path "$d\estado.json"); $i++) { Start-Sleep -Milliseconds 100 }
  Get-Content "$d\estado.json" -Raw | ConvertFrom-Json
}
function Medir($n, $d) { # gráfica según Windows (lo mismo que el Administrador de tareas), CPU y memoria privada en uso
  $p = Get-Process rex-fondo | Select-Object -First 1; $c = $p.CPU; $t = Get-Date
  $g = (Get-Counter "\GPU Engine(pid_$($p.Id)_*engtype_3D)\Utilization Percentage" -SampleInterval 1 -MaxSamples 4 -ErrorAction Ignore).CounterSamples
  $uso = if ($g) { ($g | Group-Object Path | % { ($_.Group.CookedValue | Measure-Object -Average).Average } | Measure-Object -Sum).Sum } else { 0 }
  $p.Refresh(); $cpu = ($p.CPU - $c) / ((Get-Date) - $t).TotalSeconds / [Environment]::ProcessorCount * 100
  $r = (Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($p.Id)").WorkingSetPrivate / 1MB
  $e = Estado $d
  $script:filas += [pscustomobject]@{ prueba = $n; ram_mb = [Math]::Round($r, 1); ram_total_mb = $e.ram_mb; reservada_mb = $e.reservada_mb; grafica_windows = [Math]::Round($uso, 1); grafica_rex = [Math]::Round($e.uso_gpu, 1); ms = [Math]::Round($e.ms, 2); fps = [Math]::Round($e.fps, 1); escala = $e.escala; cpu = [Math]::Round($cpu, 2); por = $e.por; elevado = $e.elevado; pausa = $e.pausa; gpu = $e.gpu }
}
try {
  foreach ($x in 'agujero media', 'agujero ahorro', 'agujero alta', 'neon media', 'pop media', 'montana media', 'ojo media', 'galaxia quieto') {
    $n, $q = $x.Split(' '); $d = "$configs\$n-$q"; Copy-Item -Recurse -Force "$configs\$n" $d
    $c = Get-Content "$d\config.json" -Raw | ConvertFrom-Json
    if ($q -eq 'quieto') { $c | Add-Member -Force quieto $true } else { $c.escala, $c.fps, $c.tope_gpu = $cal[$q] }
    [IO.File]::WriteAllText("$d\config.json", ($c | ConvertTo-Json -Compress))
    Start-Process $exe -ArgumentList '--carpeta', "`"$d`""; Start-Sleep 10; Medir $x $d
  }
} finally {
  Start-Process $exe -ArgumentList '--quitar', '--carpeta', "`"$d`"" -Wait; $sh.UndoMinimizeALL()
}
$filas | Format-Table -AutoSize | Out-String -Width 250
$s = Get-CimInstance Win32_VideoController | Select-Object Name, CurrentHorizontalResolution, CurrentVerticalResolution, DriverVersion
$s | Format-List | Out-String
Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' | Select-Object DisplayVersion, CurrentBuild | Format-List | Out-String
