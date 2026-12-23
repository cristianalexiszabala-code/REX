# Prueba el .exe genérico de verdad en Windows: crear, aplicar, quitar y una foto de su ventana. CAZU
$ErrorActionPreference = 'Stop'
$gen = 'rex-parche/target/release/rex-parche.exe'
$t = Join-Path $env:RUNNER_TEMP 'parche'; $sal = Join-Path $PWD 'parche-prueba'
New-Item -ItemType Directory -Force $t, $sal | Out-Null
foreach ($d in 'original', 'traducido', 'amigo con espacios') {
  New-Item -ItemType Directory -Force "$t/$d/www/data" | Out-Null
  [IO.File]::WriteAllText("$t/$d/Game.exe", 'MZ de mentira')
  [IO.File]::WriteAllText("$t/$d/www/data/Map001.json", '{"displayName":"Dark Forest","note":"the same text in both files"}')
}
[IO.File]::WriteAllText("$t/traducido/www/data/Map001.json", '{"displayName":"Bosque Oscuro: ñ á ¿?","note":"the same text in both files"}')
$exe = "$sal/Parche de prueba.exe"
cargo run --quiet --manifest-path rex-parche/nucleo/Cargo.toml --example empaquetar -- "$t/original" "$t/traducido" $exe $gen
if ($LASTEXITCODE) { throw 'no se creó el parche' }
"genérico: $((Get-Item $gen).Length) bytes" | Tee-Object "$sal/resultado.txt"

function Correr([string]$extra, [int]$espera) {
  $p = Start-Process $exe -ArgumentList "--silencioso --carpeta `"$t/amigo con espacios`" --resultado `"$t/r.txt`" $extra" -Wait -PassThru
  $r = Get-Content "$t/r.txt" -Raw; "[$extra] código $($p.ExitCode): $r" | Tee-Object -Append "$sal/resultado.txt"
  if ($p.ExitCode -ne $espera) { throw "esperaba $espera" }
}
function Igual($a, $b) { if ((Get-FileHash "$t/$a/www/data/Map001.json").Hash -ne (Get-FileHash "$t/$b/www/data/Map001.json").Hash) { throw "$a y $b no son iguales" } }
Correr '' 0; Igual 'amigo con espacios' 'traducido'
Correr '--quitar' 0; Igual 'amigo con espacios' 'original'
if (Test-Path "$t/amigo con espacios/REX_parche") { throw 'quedaron restos' }
Correr '--quitar' 1
# Con el archivo abierto por otro programa (el juego en marcha) falla y no cambia nada.
$f = [IO.File]::Open("$t/amigo con espacios/www/data/Map001.json", 'Open', 'Read', 'Read')
Correr '' 1; $f.Close(); Igual 'amigo con espacios' 'original'

# La ventana, con el juego ya elegido.
$p = Start-Process $exe -ArgumentList "--carpeta `"$t/amigo con espacios`"" -PassThru
Start-Sleep 12
Add-Type -AssemblyName System.Drawing
$bmp = New-Object System.Drawing.Bitmap 1024, 768
[System.Drawing.Graphics]::FromImage($bmp).CopyFromScreen(0, 0, 0, 0, $bmp.Size)
$bmp.Save("$sal/ventana.png")
$vivo = !$p.HasExited; $p.Refresh(); "ventana abierta: $vivo, título: $($p.MainWindowTitle)" | Tee-Object -Append "$sal/resultado.txt"
if (!$vivo) { throw 'la ventana se cerró sola' }
$p.Kill()
