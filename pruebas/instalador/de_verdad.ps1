# Con el instalador real: REX se instala, y al desinstalarlo Windows queda como estaba (sin preguntas: /S).
# Uso: de_verdad.ps1 <carpeta con el -setup.exe> · Firmado: CAZU
param([string]$Carpeta)
$ErrorActionPreference = 'Stop'
$exe = (Get-ChildItem "$Carpeta\*-setup.exe" | Select-Object -First 1).FullName
$app = "$env:LOCALAPPDATA\REX"; $datos = "$env:APPDATA\com.cazu.rex"; $dvr = 'HKCU:\System\GameConfigStore'; $mal = 0
function Ver($que, $ok) { if ($ok) { "OK   $que" } else { "MAL  $que"; $script:mal++ } }
function Correr($f, $a) { $p = Start-Process $f -ArgumentList $a -PassThru; if (-not $p.WaitForExit(120000)) { throw "$f no terminó" } }
Correr $exe '/S'
Ver 'REX instalado' (Test-Path "$app\REX.exe")
# Como si «Optimizar» hubiera apagado la grabación y el celular hubiera puesto su regla.
New-Item -Force $dvr | Out-Null; Set-ItemProperty $dvr GameDVR_Enabled 0 -Type DWord
New-Item -ItemType Directory -Force $datos | Out-Null; Set-Content "$datos\optimizar_antes.json" '{"v":2,"dvr":"0x1"}'
netsh advfirewall firewall add rule name="REX telefono" dir=in action=allow protocol=TCP localport=47990 | Out-Null
# Como el antivirus: otro programa de Windows (SYSTEM) tiene abierto REX.exe unos segundos.
$ocupa = "`$f=[IO.File]::Open('$app\REX.exe','Open','Read','ReadWrite,Delete'); Set-Content '$env:TEMP\rex-ocupado' 1; Start-Sleep 6; `$f.Close()"
$cod = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($ocupa))
Register-ScheduledTask 'REX-ocupa' -Force -User 'SYSTEM' -Action (New-ScheduledTaskAction powershell.exe "-NoProfile -EncodedCommand $cod") | Out-Null
Start-ScheduledTask 'REX-ocupa'
for ($i = 0; $i -lt 60 -and -not (Test-Path "$env:TEMP\rex-ocupado"); $i++) { Start-Sleep -Milliseconds 250 }
Ver 'REX.exe ocupado por otro programa' (Test-Path "$env:TEMP\rex-ocupado")
# _?= hace que el desinstalador no se copie a otro sitio y se pueda esperar.
Correr "$app\uninstall.exe" "/S _?=$app"
Unregister-ScheduledTask 'REX-ocupa' -Confirm:$false; Remove-Item "$env:TEMP\rex-ocupado" -ErrorAction SilentlyContinue
Ver 'REX desinstalado' (-not (Test-Path "$app\REX.exe"))
Ver 'la grabación volvió a como estaba' ((Get-ItemProperty $dvr).GameDVR_Enabled -eq 1)
netsh advfirewall firewall show rule name="REX telefono" | Out-Null
Ver 'sin la regla del Firewall' ($LASTEXITCODE -ne 0)
Ver 'los datos siguen' (Test-Path $datos)
$global:LASTEXITCODE = 0
if ($mal) { throw "$mal comprobaciones mal" }
