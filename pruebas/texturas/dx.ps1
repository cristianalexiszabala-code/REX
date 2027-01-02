# Texturas mejoradas en juegos de DirectX 11 y 9, en Windows de verdad: los juegos mínimos (64 y 32 bits)
# y Daggerfall Unity (Unity, libre). GitHub no tiene gráfica: dibuja el procesador (WARP). CAZU
param([string]$Salida = 'dx-salida')
$ErrorActionPreference = 'Stop'
$env:REX_TRAZA = '1'
New-Item -ItemType Directory -Force $Salida | Out-Null
$sal = (Resolve-Path $Salida).Path
$mejorar = (Resolve-Path rex-texturas\target\debug\examples\mejorar.exe).Path
$prog = "$sal\programa"; New-Item -ItemType Directory -Force $prog | Out-Null
Copy-Item rex-texturas\target\debug\examples\falso.exe "$prog\realesrgan-ncnn-vulkan.exe"
function Estado($d) { $h = @{}; $f = "$d\rex_hd\estado.txt"; if (Test-Path $f) { Get-Content $f | ForEach-Object { $k, $v = $_ -split '=', 2; if ($k) { $h[$k] = $v } } }; $h }
function Poner($d, $bits, $g = 'gancho') { $env:DLL = (Resolve-Path "rex-$g\target\$bits-pc-windows-msvc\release\rex_$g.dll").Path; & $mejorar $d $prog; if ($LASTEXITCODE) { throw "mejorar fallo en $d" } }

foreach ($bits in 'x86_64', 'i686') {
  $d = "$sal\escena_$bits"; New-Item -ItemType Directory -Force $d | Out-Null
  Copy-Item "rex-gancho\target\$bits-pc-windows-msvc\release\examples\escena.exe" $d
  & "$d\escena.exe" "$d\sin.ppm" 2 probar; if ($LASTEXITCODE) { & "$d\escena.exe" "$d\sin.ppm" 2 }; if ($LASTEXITCODE) { throw 'la escena no abre ni sin REX' }
  Poner $d $bits
  & "$d\escena.exe" "$d\primera.ppm" 4; if ($LASTEXITCODE) { throw "se cerro con el gancho ($bits)" }
  $e = Estado $d; Write-Host "$bits primera vez: $($e | Out-String)"
  if ([int]$e.anotadas -lt 5) { throw "anoto $($e.anotadas) de 5 ($bits)" }
  Poner $d $bits
  & "$d\escena.exe" "$d\segunda.ppm" 4; if ($LASTEXITCODE) { throw "se cerro con las mejoradas ($bits): {0:x}" -f $LASTEXITCODE }
  $e = Estado $d; Write-Host "$bits segunda vez: $($e | Out-String)"
  if ([int]$e.puestas -lt 5) { throw "puso $($e.puestas) de 5 ($bits)" }
}

# Un juego que dibuja desde varios hilos, y cuánto cuesta cada imagen con y sin REX.
$bits = 'x86_64'; $d = "$sal\diferido"; New-Item -ItemType Directory -Force $d | Out-Null
Copy-Item "rex-gancho\target\$bits-pc-windows-msvc\release\examples\escena.exe" $d
& "$d\escena.exe" "$d\sin.ppm" 2 medir
foreach ($v in 1, 2) { Poner $d $bits; & "$d\escena.exe" "$d\v$v.ppm" 4 diferido; if ($LASTEXITCODE) { throw 'se cerro dibujando en diferido' } }
$e = Estado $d; if ([int]$e.puestas -lt 5) { throw "en diferido puso $($e.puestas) de 5" }
& "$d\escena.exe" "$d\medir.ppm" 4 medir

# ── DirectX 9: dispositivo normal y Ex ──
foreach ($bits in 'x86_64', 'i686') {
  foreach ($modo in 'normal', 'ex') {
    $d = "$sal\escena9_${bits}_$modo"; New-Item -ItemType Directory -Force $d | Out-Null
    Copy-Item "rex-gancho9\target\$bits-pc-windows-msvc\release\examples\escena9.exe" $d
    & "$d\escena9.exe" "$d\sin.ppm" 2 $modo; if ($LASTEXITCODE) { throw "la escena 9 no abre ni sin REX ($bits $modo)" }
    Poner $d $bits 'gancho9'
    & "$d\escena9.exe" "$d\primera.ppm" 4 $modo; if ($LASTEXITCODE) { throw "se cerro con el gancho 9 ($bits $modo)" }
    $e = Estado $d; Write-Host "9 $bits $modo primera vez: $($e | Out-String)"
    if ([int]$e.anotadas -lt 7) { throw "anoto $($e.anotadas) de 7 (9 $bits $modo)" }
    Poner $d $bits 'gancho9'
    $dice = & "$d\escena9.exe" "$d\segunda.ppm" 4 $modo; if ($LASTEXITCODE) { throw "se cerro con las mejoradas (9 $bits $modo): {0:x}" -f $LASTEXITCODE }
    Write-Host $dice
    if ("$dice" -notmatch 'al cerrar: 0') { throw "quedaron referencias sin soltar (9 $bits $modo)" }
    $e = Estado $d; Write-Host "9 $bits $modo segunda vez: $($e | Out-String)"
    if ([int]$e.puestas -lt 7) { throw "puso $($e.puestas) de 7 (9 $bits $modo)" }
  }
}

# ── Filtro de suelos y paredes: el fondo de un piso tiene más contraste con él que sin él ──
foreach ($bits in 'x86_64', 'i686') {
  foreach ($g in 'gancho', 'gancho9') {
    $exe = if ($g -eq 'gancho') { 'escena' } else { 'escena9' }
    $c = @{}
    foreach ($filtro in 0, 8) {
      $d = "$sal\piso_${g}_${bits}_$filtro"; New-Item -ItemType Directory -Force "$d\rex_hd" | Out-Null
      Copy-Item "rex-$g\target\$bits-pc-windows-msvc\release\examples\$exe.exe" $d
      Copy-Item "rex-$g\target\$bits-pc-windows-msvc\release\rex_$g.dll" "$d\$(if ($g -eq 'gancho') { 'd3d11' } else { 'd3d9' }).dll"
      Set-Content "$d\rex_hd\gancho.txt" "memoria=64`nvistas=0`nfiltro=$filtro"
      $dice = & "$d\$exe.exe" "$d\piso.ppm" 2 piso; if ($LASTEXITCODE) { throw "el piso se cerro ($g $bits filtro $filtro)" }
      $c[$filtro] = [double](("$dice" -replace '.*contraste ([\d.]+).*', '$1'))
      $e = Estado $d
      if ($filtro -and [int]$e.filtros -lt 1) { throw "no cambio ningun filtro ($g $bits)" }
    }
    Write-Host "piso $g ${bits}: contraste sin $($c[0]), con $($c[8])"
    if ($c[8] -lt $c[0] * 1.3 + 3) { throw "el filtro no se nota ($g $bits)" }
  }
}

# ── Unity de verdad ──
$f = (Get-Content pruebas\juegos\fuentes.json | ConvertFrom-Json).unity
$zip = "$env:RUNNER_TEMP\unity.zip"
curl.exe -fsSL --retry 3 -o $zip $f.url
if ((Get-FileHash $zip).Hash -ne $f.sha256) { throw 'Daggerfall Unity con otra huella' }
$d = "$env:RUNNER_TEMP\unity"; Expand-Archive $zip $d
Add-Type -AssemblyName System.Drawing
function Jugar($nombre, $seg) {
  $exe = Get-ChildItem $d -Recurse -Filter DaggerfallUnity.exe | Select-Object -First 1
  $p = Start-Process $exe.FullName -ArgumentList '-screen-fullscreen', '0', '-screen-width', '1280', '-screen-height', '720', '-force-d3d11', '-logFile', "$sal\unity_$nombre.log" -PassThru -WorkingDirectory $exe.DirectoryName
  for ($i = 0; $i -lt $seg -and -not $p.HasExited; $i += 5) { Start-Sleep 5 }
  $b = New-Object System.Drawing.Bitmap 1280, 800
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size); $b.Save("$sal\unity_$nombre.png")
  if ($p.HasExited) { throw "Unity se cerro solo ($nombre): $($p.ExitCode)" }
  Stop-Process $p; $p.WaitForExit()
  $exe.DirectoryName
}
$dir = Jugar 'sin' 60
Poner $d 'x86_64'
Jugar 'primera' 70 | Out-Null
$e = Estado $dir; Write-Host "Unity primera vez: $($e | Out-String)"
if ([int]$e.miradas -lt 1) { throw 'Unity no uso el gancho' }
Poner $d 'x86_64'
Jugar 'segunda' 70 | Out-Null
$e = Estado $dir; Write-Host "Unity segunda vez: $($e | Out-String)"
if ([int]$e.puestas -lt 1) { throw 'Unity no recibio ninguna mejorada' }

# Todo en su sitio: por zonas de 16 puntos las dos fotos son iguales; de cerca se nota el tramado.
function Zonas($f, $n) { $b = New-Object System.Drawing.Bitmap $f; $c = New-Object System.Drawing.Bitmap $b, ([int]($b.Width / $n)), ([int]($b.Height / $n)); $b.Dispose(); $c }
foreach ($n in 16, 1) {
  $a = Zonas "$sal\unity_primera.png" $n; $b = Zonas "$sal\unity_segunda.png" $n; $s = 0; $k = 0
  for ($y = 0; $y -lt $a.Height; $y += [Math]::Max(1, [int](24 / $n))) { for ($x = 0; $x -lt $a.Width; $x += [Math]::Max(1, [int](24 / $n))) { $p = $a.GetPixel($x, $y); $q = $b.GetPixel($x, $y); $s += [Math]::Abs($p.G - $q.G); $k++ } }
  Write-Host ("Unity, diferencia media con zonas de {0}: {1:n2} de 255" -f $n, ($s / $k))
}
