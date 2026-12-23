# Prueba rex-fondo en un escritorio de Windows de verdad: cada fondo se pone, se fotografía, se mide y se quita.
# Uso: probar.ps1 EXE CONFIGS SALIDA
param($exe, $configs, $sal)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $sal | Out-Null
$exe = (Resolve-Path $exe).Path; $configs = (Resolve-Path $configs).Path; $sal = (Resolve-Path $sal).Path
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -Namespace X -Name U -MemberDefinition '[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string n); [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n); [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i); [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, int[] r); [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h); [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr h, IntPtr d); [DllImport("gdi32.dll")] public static extern bool BitBlt(IntPtr d, int x, int y, int w, int h, IntPtr s, int a, int b, uint r);'
$fallos = @(); $tabla = @()
function Falla($t) { Write-Host "FALLA: $t"; $script:fallos += $t }
function Foto($n) {
  $r = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $b = New-Object System.Drawing.Bitmap $r.Width, $r.Height
  # Con CAPTUREBLT (0x40CC0020): sin él pueden faltar las ventanas por capas, como la del fondo.
  $g = [System.Drawing.Graphics]::FromImage($b); $m = $g.GetHdc(); $s = [X.U]::GetDC(0)
  [X.U]::BitBlt($m, 0, 0, $r.Width, $r.Height, $s, 0, 0, 0x40CC0020) | Out-Null
  [X.U]::ReleaseDC(0, $s) | Out-Null; $g.ReleaseHdc($m)
  if ($n) {
    $b.Save("$sal\$n.png")
    # Miniatura en el registro, para revisarla sin bajar nada.
    $m = New-Object System.Drawing.Bitmap $b, 480, ([int](480 * $b.Height / $b.Width)); $s = New-Object IO.MemoryStream
    $m.Save($s, [System.Drawing.Imaging.ImageFormat]::Jpeg); Write-Host "FOTO $n $([Convert]::ToBase64String($s.ToArray()))"
  }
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
function Arbol { foreach ($c in 'Progman', 'WorkerW') { $h = [X.U]::FindWindowEx(0, 0, $c, [NullString]::Value); while ($h -ne 0) {
  $l = @(, @($h, '')); $k = [X.U]::FindWindowEx($h, 0, [NullString]::Value, [NullString]::Value); while ($k -ne 0) { $l += , @($k, '  '); $k = [X.U]::FindWindowEx($h, $k, [NullString]::Value, [NullString]::Value) }
  foreach ($x in $l) { $s = New-Object Text.StringBuilder 64; [X.U]::GetClassName($x[0], $s, 64) | Out-Null; $r = New-Object int[] 4; [X.U]::GetWindowRect($x[0], $r) | Out-Null
    Write-Host ("ARBOL {0}{1} estilo {2:x} ex {3:x} rect {4}" -f $x[1], $s, [X.U]::GetWindowLong($x[0], -16), [X.U]::GetWindowLong($x[0], -20), ($r -join ',')) }
  $h = [X.U]::FindWindowEx(0, $h, $c, [NullString]::Value) } } }
function EnRun { (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run').'REX fondo del escritorio' }

(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 3
$antes = Foto 'antes'
Copy-Item -Recurse $configs "$sal\cfg"

if ($env:VARIANTES) {
  Add-Type -Namespace X -Name V -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c); [DllImport("user32.dll", SetLastError = true)] public static extern bool GetLayeredWindowAttributes(IntPtr h, out uint k, out byte a, out uint f); [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr d, uint f); [DllImport("dwmapi.dll")] public static extern int DwmFlush();  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint f); [DllImport("user32.dll")] public static extern bool RedrawWindow(IntPtr h, IntPtr r, IntPtr g, uint f);'
  $nada = [NullString]::Value
  $d = "$sal\cfg\pop"; Poner $d; Start-Sleep 5
  $pm = [X.U]::FindWindowEx(0, 0, 'Progman', $nada); $dv = [X.U]::FindWindowEx($pm, 0, 'SHELLDLL_DefView', $nada); $ww = [X.U]::FindWindowEx($pm, 0, 'WorkerW', $nada); $rx = [X.U]::FindWindowEx($pm, 0, 'RexFondoVentana', $nada)
  $k = 0; $a = 0; $f = 0; $ok = [X.V]::GetLayeredWindowAttributes($rx, [ref]$k, [ref]$a, [ref]$f); Write-Host "VARIANTE atributos rex $rx ok $ok alfa $a flags $f"
  $ok = [X.V]::GetLayeredWindowAttributes($dv, [ref]$k, [ref]$a, [ref]$f); Write-Host "VARIANTE atributos iconos ok $ok alfa $a flags $f"
  function Prueba($n) { Start-Sleep 2; Write-Host "VARIANTE $n dif $(Dif $antes (Foto $n))" }
  Prueba 'normal'
  [X.V]::ShowWindow($dv, 0) | Out-Null; Prueba 'sin_iconos'
  [X.V]::ShowWindow($ww, 0) | Out-Null; Prueba 'sin_iconos_ni_worker'
  [X.V]::ShowWindow($dv, 8) | Out-Null; Prueba 'sin_worker'
  [X.V]::ShowWindow($ww, 8) | Out-Null; Prueba 'todo_otra_vez'
  Get-Process dwm | % { Write-Host "VARIANTE dwm $($_.Id) $($_.WorkingSet64)" }
  Get-CimInstance Win32_VideoController | % { Write-Host "VARIANTE video $($_.Name) $($_.DriverVersion)" }
  Start-Process explorer 'ms-settings:'; exit 0 }
foreach ($d in Get-ChildItem "$sal\cfg" -Directory) {
  $n = $d.Name; Poner $d.FullName; Start-Sleep 5
  $e = Estado $d.FullName
  if (!$e) { Falla "$n no arrancó: $(Get-Content "$($d.FullName)\error.txt" -Raw -ErrorAction Ignore)"; continue }
  $dif = Dif $antes (Foto $n)
  if ($dif -lt 3) { Falla "$n no se ve (diferencia $dif)" }
  $tabla += [pscustomobject]@{ fondo = $n; ram = $e.ram_mb; reservada = $e.reservada_mb; por = $e.por; cuadros = $e.cuadros; escala = $e.escala; ms = [Math]::Round($e.ms, 1); dif = $dif; elevado = $e.elevado; pausa = $e.pausa }
}
$gpu = $e.gpu
# Árbol del escritorio, para entender un fallo.
Arbol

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
