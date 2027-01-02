# Ray tracing en juegos de PC (rex-gancho, rex-gancho9), en Windows de verdad y sin gráfica: el cuarto en 3D de
# examples/escena3d.rs en todas sus formas de dibujar, comparado con y sin REX. CAZU
param([string]$Salida = 'dx-salida')
$ErrorActionPreference = 'Stop'
$env:REX_TRAZA = '1'
New-Item -ItemType Directory -Force $Salida | Out-Null
$sal = (Resolve-Path $Salida).Path
function Foto($f) { $b = [IO.File]::ReadAllBytes($f); [pscustomobject]@{ d = $b; i = $b.Length - 960 * 540 * 3 } }
# Cuánto cambia, de 0 a 255, una zona de la imagen.
function Cambio($a, $b, $x0, $y0, $x1, $y1) { $s = 0; $n = 0; for ($y = $y0; $y -lt $y1; $y += 6) { for ($x = $x0; $x -lt $x1; $x += 6) { $k = ($y * 960 + $x) * 3 + 1; $s += [Math]::Abs([int]$a.d[$a.i + $k] - [int]$b.d[$b.i + $k]); $n++ } }; $s / $n }
function Probar($g, $dll, $bits, $modos) {
  foreach ($modo in $modos) {
    $d = "$sal\rayos_${g}_${bits}_$modo"; New-Item -ItemType Directory -Force "$d\rex_hd" | Out-Null
    $exe = if ($g -eq 'gancho9') { 'escena3d9' } else { 'escena3d' }
    Copy-Item "rex-$g\target\$bits-pc-windows-msvc\release\examples\$exe.exe" $d
    & "$d\$exe.exe" "$d\sin.ppm" 1 $modo; if ($LASTEXITCODE) { throw "la escena no abre ni sin REX ($g $bits $modo)" }
    Copy-Item "rex-$g\target\$bits-pc-windows-msvc\release\rex_$g.dll" "$d\$dll"
    Set-Content "$d\rex_hd\rayos.txt" 'nivel=3'
    & "$d\$exe.exe" "$d\con.ppm" 20 $modo; if ($LASTEXITCODE) { throw ("se cerro con los rayos ($g $bits $modo): {0:x}" -f $LASTEXITCODE) }
    $e = Get-Content -Raw "$d\rex_hd\rayos_estado.txt"; $a = Foto "$d\sin.ppm"; $b = Foto "$d\con.ppm"
    $todo = Cambio $a $b 0 0 960 540; $marcas = (Cambio $a $b 30 20 234 38) + (Cambio $a $b 748 464 930 508)
    Write-Host ("$g $bits {0}: cambia {1:n2}, marcadores {2:n2}, {3}" -f $modo, $todo, $marcas, ($e -replace '\s+', ' '))
    if ($modo -eq 'plano') { if ($todo -gt 0.01) { throw 'cambio algo en un juego sin 3D' }; continue }
    # El DirectX 9 por programa de Windows no da profundidades que se puedan leer: aquí solo se ve que avise, no cambie nada y
    # no se cierre. La luz en DirectX 9 la prueba rayos9.sh.
    if ($g -eq 'gancho9' -and $e -match 'error=profundidad') { if ($todo -gt 0.01) { throw "cambio algo sin poder ($bits $modo)" }; continue }
    if ($todo -lt 2) { throw "no se noto la luz ($g $bits $modo)" }
    if ($modo -notin 'diferido', 'sinmarcas' -and $marcas -gt 0) { throw "toco los marcadores ($g $bits $modo)" }
    if ($e -notmatch 'piso=1') { throw "no encontro el piso ($g $bits $modo)" }
  }
}
Probar 'gancho' 'd3d11.dll' 'x86_64' ('directo', 'copia', 'reves', 'muestras', 'arma', 'diferido', 'plano', 'sinmarcas', 'unavez', 'cielo')
Probar 'gancho' 'd3d11.dll' 'i686' ('directo', 'copia')
Probar 'gancho9' 'd3d9.dll' 'x86_64' ('directo', 'copia', 'reves', 'arma', 'propia', 'reinicio', 'ex', 'plano', 'sinmarcas')
Probar 'gancho9' 'd3d9.dll' 'i686' ('directo', 'copia', 'reinicio')
