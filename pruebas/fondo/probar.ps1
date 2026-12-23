# Prueba rex-fondo en un escritorio de Windows de verdad: cada fondo se pone, se fotografía, se mide y se quita.
# Uso: probar.ps1 EXE CONFIGS SALIDA
param($exe, $configs, $sal)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $sal | Out-Null
$exe = (Resolve-Path $exe).Path; $configs = (Resolve-Path $configs).Path; $sal = (Resolve-Path $sal).Path
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$fallos = @(); $tabla = @()
function Falla($t) { Write-Host "FALLA: $t"; $script:fallos += $t }
function Foto($n) {
  $r = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $b = New-Object System.Drawing.Bitmap $r.Width, $r.Height
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size)
  if ($n) { $b.Save("$sal\$n.png") }
  $b
}
function Dif($a, $b) { # diferencia media por canal en una rejilla, sin la barra de tareas
  $s = 0; $n = 0
  for ($y = 20; $y -lt $a.Height - 80; $y += 24) { for ($x = 20; $x -lt $a.Width; $x += 24) {
    $p = $a.GetPixel($x, $y); $q = $b.GetPixel($x, $y)
    $s += [Math]::Abs($p.R - $q.R) + [Math]::Abs($p.G - $q.G) + [Math]::Abs($p.B - $q.B); $n += 3 } }
  [Math]::Round($s / $n, 1)
}
function Estado($d) {
  Remove-Item "$d\estado.json" -ErrorAction Ignore
  Start-Process $exe -ArgumentList '--estado', '--carpeta', $d -Wait
  for ($i = 0; $i -lt 60 -and !(Test-Path "$d\estado.json"); $i++) { Start-Sleep -Milliseconds 100 }
  if (Test-Path "$d\estado.json") { Get-Content "$d\estado.json" -Raw | ConvertFrom-Json }
}
function Vivos { @(Get-Process rex-fondo -ErrorAction Ignore).Count }
function Poner($d) { Start-Process $exe -ArgumentList '--carpeta', $d }
function Quitar($d) { Start-Process $exe -ArgumentList '--quitar', '--carpeta', $d -Wait }
function Cambiar($d, $h) { $c = Get-Content "$d\config.json" -Raw | ConvertFrom-Json; $h.GetEnumerator() | % { $c | Add-Member -Force $_.Key $_.Value }; $c | ConvertTo-Json -Compress | Set-Content "$d\config.json" }
function EnRun { (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run').'REX fondo del escritorio' }

(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 3
$antes = Foto 'antes'
Copy-Item -Recurse $configs "$sal\cfg"

foreach ($d in Get-ChildItem "$sal\cfg" -Directory) {
  $n = $d.Name; Poner $d.FullName; Start-Sleep 8
  $e = Estado $d.FullName
  if (!$e) { Falla "$n no arrancó: $(Get-Content "$($d.FullName)\error.txt" -Raw -ErrorAction Ignore)"; continue }
  $dif = Dif $antes (Foto $n)
  if ($dif -lt 3) { Falla "$n no se ve (diferencia $dif)" }
  $tabla += [pscustomobject]@{ fondo = $n; ram = $e.ram_mb; reservada = $e.reservada_mb; por = $e.por; cuadros = $e.cuadros; escala = $e.escala; ms = [Math]::Round($e.ms, 1); dif = $dif; elevado = $e.elevado; pausa = $e.pausa }
}
$gpu = $e.gpu

# Con otra ventana encima se para, y sigue al quitarla.
$d = "$sal\cfg\agujero"
Poner $d; Start-Sleep 6
$f = New-Object System.Windows.Forms.Form; $f.WindowState = 'Maximized'; $f.Show(); [System.Windows.Forms.Application]::DoEvents(); Start-Sleep 2
$a = Estado $d; $c1 = (Get-Process rex-fondo).CPU; Start-Sleep 5; $b = Estado $d; $c2 = (Get-Process rex-fondo).CPU
if ($a.pausa -ne 'tapado por otra ventana' -or $a.cuadros -ne $b.cuadros) { Falla "tapado no se para: $($a.pausa), $($a.cuadros) -> $($b.cuadros)" }
$tapado = "Tapado: $($b.ram_mb) MB de RAM, $([Math]::Round(($c2 - $c1) * 20, 2)) % de un núcleo"
$f.Close(); [System.Windows.Forms.Application]::DoEvents(); Start-Sleep 3
if ((Estado $d).cuadros -le $b.cuadros) { Falla 'no siguió al destaparse' }

# El Explorador se reinicia: el fondo vuelve solo.
Stop-Process -Name explorer -Force; Start-Sleep 5
if (!(Get-Process explorer -ErrorAction Ignore)) { Start-Process explorer; Start-Sleep 8 }
Start-Sleep 10; (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 4
$x = Estado $d; $dif = Dif $antes (Foto 'tras_explorador')
if (!$x -or $dif -lt 3) { Falla "tras reiniciar el Explorador no se ve (diferencia $dif)" }

# Quitar: vuelve el fondo de Windows y no queda nada.
Quitar $d; Start-Sleep 3
$dif = Dif $antes (Foto 'despues')
if ((Vivos) -or (Test-Path "$d\config.json") -or $dif -gt 3) { Falla "quitar: vivos $(Vivos), diferencia con el de antes $dif" }

# Quieto, siempre (arranca con Windows) y con hora de salida.
$d = "$sal\cfg\galaxia"; Cambiar $d @{ quieto = $true; siempre = $true }
Poner $d; Start-Sleep 12
$q = Estado $d; $dif = Dif $antes (Foto 'quieto')
if (!$q.quieto -or $dif -lt 3) { Falla "quieto no se ve (diferencia $dif)" }
if ((Vivos) -ne 1) { Falla "quieto dejó $(Vivos) procesos" }
if ((EnRun) -notlike '*rex-fondo.exe*') { Falla 'siempre no quedó en el arranque' }
Start-Process $exe -ArgumentList '--parar' -Wait
if ((Vivos) -or !(EnRun) -or !(Test-Path "$d\config.json")) { Falla 'parar (al actualizar) lo olvidó' }
Quitar $d
if (EnRun) { Falla 'quitar dejó la entrada de arranque' }
$d = "$sal\cfg\neon"; Cambiar $d @{ hasta = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds() + 8 }
Poner $d; Start-Sleep 4; if ((Vivos) -ne 1) { Falla 'con hora no arrancó' }
Start-Sleep 8; if ((Vivos) -or (Test-Path "$d\config.json")) { Falla 'no se quitó a su hora' }

$md = "### rex-fondo en $((Get-CimInstance Win32_OperatingSystem).Caption) $([Environment]::OSVersion.Version)`n`nGráfica: $gpu`n`n|fondo|RAM MB|reservada MB|por|cuadros|escala|ms|diferencia|elevado|pausa|`n|-|-|-|-|-|-|-|-|-|-|`n"
$tabla | % { $md += "|$($_.fondo)|$($_.ram)|$($_.reservada)|$($_.por)|$($_.cuadros)|$($_.escala)|$($_.ms)|$($_.dif)|$($_.elevado)|$($_.pausa)|`n" }
$md += "`n$tapado`n`nQuieto: $($q.ram_mb) MB de RAM, $($q.reservada_mb) MB reservada`n`nTamaño: $([Math]::Round((Get-Item $exe).Length / 1MB, 2)) MB`n`n"
$md += $(if ($fallos) { "**Fallos:**`n" + (($fallos | % { "- $_" }) -join "`n") } else { 'Todo bien.' })
$md | Set-Content "$sal\informe.md"; Write-Host $md
if ($env:GITHUB_STEP_SUMMARY) { $md | Add-Content $env:GITHUB_STEP_SUMMARY }
if ($fallos) { exit 1 }
