# Traduce dos juegos de Godot (3 y 4) de verdad en Windows: REX los prepara, los lee, los traduce y
# deshace. El programa de Godot hace de juego: abre el .pck que se llama como él. Muestras propias. CAZU
param([string]$Mesa)
$ErrorActionPreference = "Stop"
$aqui = Split-Path -Parent $MyInvocation.MyCommand.Path
$juegos = @(
  @{ v = "3.6"; pck = "godot3.pck"; h = "8a0fed1e88b54c37cd523203448f8ccf698beda31c25c32e7d8fbac6e85c5056" },
  @{ v = "4.4.1"; pck = "godot4.pck"; h = "1c729738f42e43036a7147838aa9fa56d62101cf90884f315e1ab525e8e69d61" }
)
foreach ($j in $juegos) {
  $zip = "$env:RUNNER_TEMP\godot_$($j.v).zip"
  curl.exe -sSfL --retry 3 -o $zip "https://github.com/godotengine/godot/releases/download/$($j.v)-stable/Godot_v$($j.v)-stable_win64.exe.zip"
  if ((Get-FileHash $zip).Hash -ne $j.h) { throw "La huella de Godot $($j.v) no coincide" }
  $d = "$env:RUNNER_TEMP\Juego ñandú $($j.v)"
  Expand-Archive $zip $d -Force
  Get-ChildItem $d -Filter "Godot_*.exe" | Where-Object Name -notlike "*console*" | Rename-Item -NewName "Juego.exe"
  Copy-Item "$aqui\$($j.pck)" "$d\Juego.pck"
  if ($Mesa) { Copy-Item "$Mesa\*.dll" $d }
  $env:REX_GODOT = $d
  cargo test --locked --manifest-path src-tauri/Cargo.toml --lib godot_real -- --ignored --nocapture
  if ($LASTEXITCODE) { Get-ChildItem $d; Get-Content "$d\override.cfg","$d\rex_t*.json" -ErrorAction SilentlyContinue; exit 1 }
}
