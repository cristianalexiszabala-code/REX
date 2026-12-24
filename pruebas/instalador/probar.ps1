# Instala, actualiza y desinstala REX (de mentira, ver armar.js) pulsando los botones de verdad.
# Uso: probar.ps1 <instalador viejo> <instalador nuevo> <carpeta de fotos>
# Firmado: CAZU
param([string]$Viejo, [string]$Nuevo, [string]$Fotos)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class V {
  delegate bool F(IntPtr h, IntPtr l);
  [DllImport("user32")] static extern bool EnumWindows(F f, IntPtr l);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr p, F f, IntPtr l);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h, int m, IntPtr w, StringBuilder l);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h, int m, IntPtr w, string l);
  [DllImport("user32")] public static extern IntPtr SendMessage(IntPtr h, int m, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern bool PostMessage(IntPtr h, int m, IntPtr w, IntPtr l);
  [DllImport("user32")] public static extern IntPtr GetDlgItem(IntPtr h, int id);
  [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32")] static extern bool GetWindowRect(IntPtr h, out R r);
  public struct R { public int a, b, c, d; }
  static string Clase(IntPtr h) { var s = new StringBuilder(64); GetClassName(h, s, 64); return s.ToString(); }
  public static string Texto(IntPtr h) { var s = new StringBuilder(2000); SendMessage(h, 13, (IntPtr)2000, s); return s.ToString(); }
  public static List<IntPtr> Dialogos() { var l = new List<IntPtr>(); EnumWindows((h, x) => { if (IsWindowVisible(h) && Clase(h) == "#32770" && Texto(h).Contains("REX")) l.Add(h); return true; }, IntPtr.Zero); return l; }
  public static List<IntPtr> Hijos(IntPtr p) { var l = new List<IntPtr>(); EnumChildWindows(p, (h, x) => { if (IsWindowVisible(h)) l.Add(h); return true; }, IntPtr.Zero); return l; }
  public static void Pulsar(IntPtr h, int id) { PostMessage(h, 0x111, (IntPtr)id, GetDlgItem(h, id)); }
  public static void Elegir(IntPtr combo, string t) { SendMessage(combo, 0x14D, (IntPtr)(-1), t); }
  public static int[] Caja(IntPtr h) { R r; GetWindowRect(h, out r); return new[] { r.a, r.b, r.c - r.a, r.d - r.b }; }
}
'@
New-Item -ItemType Directory -Force $Fotos | Out-Null
$app = "$env:LOCALAPPDATA\REX"; $datos = "$env:APPDATA\com.cazu.rex"; $log = "$env:TEMP\rex-instalador.log"
$clave = 'HKCU:\Software\CAZU\REX'; $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$script:mal = 0
function Ver($que, $ok) { if ($ok) { "OK   $que" } else { "MAL  $que"; $script:mal++ } }
# Espera una ventana de REX que tenga este texto dentro (o en el título).
function Ventana($texto, $s = 20) {
  $fin = (Get-Date).AddSeconds($s)
  while ((Get-Date) -lt $fin) {
    foreach ($h in [V]::Dialogos()) {
      $t = @([V]::Texto($h)) + @([V]::Hijos($h) | ForEach-Object { [V]::Texto($_) })
      if (($t -join "`n") -like "*$texto*") { Start-Sleep -Milliseconds 500; return $h }
    }
    Start-Sleep -Milliseconds 200
  }
  foreach ($h in [V]::Dialogos()) { Write-Host "VENTANA: $([V]::Texto($h)) :: $(([V]::Hijos($h) | ForEach-Object { [V]::Texto($_) }) -join ' | ')" }
  Foto 'fallo' ([IntPtr]::Zero)
  throw "No salió la ventana con «$texto»"
}
function Foto($n, $h) {
  if ($h -ne [IntPtr]::Zero) { [V]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 400; $c = [V]::Caja($h) } else { $c = 0, 0, 1000, 740 }
  $b = New-Object System.Drawing.Bitmap $c[2], $c[3]
  $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($c[0], $c[1], 0, 0, $b.Size); $b.Save("$Fotos\$n.png"); $g.Dispose(); $b.Dispose()
}
function Control($h, $texto) { [V]::Hijos($h) | Where-Object { [V]::Texto($_) -like "*$texto*" } | Select-Object -First 1 }
function Marcado($c) { [V]::SendMessage($c, 0xF0, 0, 0) -eq 1 }
function Terminar($p, $s = 40) { if (-not $p.WaitForExit($s * 1000)) { Foto 'colgado' ([IntPtr]::Zero); throw 'El instalador no terminó' } }
function SinVentanas { for ($i = 0; $i -lt 100 -and [V]::Dialogos().Count; $i++) { Start-Sleep -Milliseconds 200 } }

'--- 1. Instalar a mano en español'
Remove-Item $log -ErrorAction Ignore
$p = Start-Process $Viejo -PassThru
$h = Ventana 'Elige tu idioma'
[V]::Elegir(([V]::Hijos($h) | Where-Object { [V]::SendMessage($_, 0x146, 0, 0) -gt 1 } | Select-Object -First 1), 'Espa')
Foto '1-idioma' $h; [V]::Pulsar($h, 1)
$h = Ventana 'Vamos a instalar REX'; Foto '2-bienvenida' $h; [V]::Pulsar($h, 1)
$h = Ventana 'se guardan aparte'; Foto '3-carpeta' $h; [V]::Pulsar($h, 1)
$h = Ventana 'Completado'; Foto '4-instalando' $h; [V]::Pulsar($h, 1)
$h = Ventana 'REX está listo'; Foto '5-listo' $h; [V]::Pulsar($h, 1)
Terminar $p
Ver 'REX quedó instalado' (Test-Path "$app\REX.exe")
Ver 'guardó el idioma elegido' ((Get-ItemProperty $clave).Idioma -eq '1034')

'--- 2. Instalar una versión más nueva a mano'
New-Item -ItemType Directory -Force "$datos\fondo-escritorio" | Out-Null
Set-Content "$datos\biblioteca.json" '{}'; Set-Content "$datos\fondo-escritorio\config.json" '{}'
Set-ItemProperty $run REX 'x'
$p = Start-Process $Nuevo -PassThru
[V]::Pulsar((Ventana 'Elige tu idioma'), 1)
[V]::Pulsar((Ventana 'Vamos a instalar REX'), 1)
$h = Ventana 'Instalar encima'; Foto '6-ya-instalado' $h
Ver 'viene marcado «Instalar encima»' (Marcado (Control $h 'Instalar encima y conservar'))
[V]::Pulsar($h, 1)
[V]::Pulsar((Ventana 'se guardan aparte'), 1)
[V]::Pulsar((Ventana 'Completado'), 1)
[V]::Pulsar((Ventana 'REX está listo'), 1)
Terminar $p
Ver 'quedó la versión nueva' ((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\REX').DisplayVersion -eq '9.9.9')
Ver 'se conservan los datos' (Test-Path "$datos\biblioteca.json")

'--- 3. Actualización de un clic desde REX: sin preguntas'
Remove-ItemProperty $clave Idioma; Remove-Item $log -ErrorAction Ignore
Terminar (Start-Process $Nuevo -ArgumentList '/P', '/R', '/UPDATE' -PassThru)
Start-Sleep 2
Ver 'volvió a abrir REX y el fondo' ((Get-Content $log -Raw) -match 'REX\.exe' -and (Get-Content $log -Raw) -match 'rex-fondo\.exe --parar[\s\S]*rex-fondo\.exe')
Ver 'no anotó un idioma que nadie eligió' (-not (Get-ItemProperty $clave).Idioma)

'--- 4. Desinstalar y decir que No'
Set-ItemProperty $clave 'Installer Language' '1034'
Remove-Item $log -ErrorAction Ignore
Start-Process "$app\uninstall.exe"
$h = Ventana '¿Quieres desinstalar REX?'; Foto '7-pregunta' $h
Ver 'los botones dicen Sí y No' ([V]::Texto([V]::GetDlgItem($h, 1)) -eq 'Sí' -and [V]::Texto([V]::GetDlgItem($h, 2)) -eq 'No')
[V]::Pulsar($h, 2); SinVentanas
Ver 'con No todo sigue igual' ((Test-Path "$app\REX.exe") -and -not (Test-Path $log))

'--- 5. Desinstalar, marcar «borrar datos» y arrepentirse'
Start-Process "$app\uninstall.exe"
[V]::Pulsar((Ventana '¿Quieres desinstalar REX?'), 1)
$h = Ventana 'Borrar también'; [V]::SendMessage((Control $h 'Borrar también'), 0xF1, 1, 0) | Out-Null; Foto '8-que-borrar' $h
Ver 'el botón de cancelar vuelve a decir Cancelar' ([V]::Texto([V]::GetDlgItem($h, 2)) -eq 'Cancelar')
[V]::Pulsar($h, 1)
$h = Ventana 'no se puede deshacer'; Foto '9-aviso-datos' $h; [V]::Pulsar($h, 7)
$h = Ventana 'Completado'; Foto '10-desinstalado' $h; [V]::Pulsar($h, 1); SinVentanas
$t = Get-Content $log -Raw; $t
Ver 'quitó el fondo y devolvió Windows' ($t -match 'rex-fondo\.exe --quitar[\s\S]*REX\.exe --rex-desinstalar')
Ver 'se fue la carpeta de REX' (-not (Test-Path $app))
Ver 'los datos siguen' (Test-Path "$datos\biblioteca.json")
Ver 'ya no arranca con Windows' (-not (Get-ItemProperty $run).REX)
Ver 'no quedan accesos directos' (-not (Test-Path "$([Environment]::GetFolderPath('Desktop'))\REX.lnk") -and -not (Test-Path "$([Environment]::GetFolderPath('Programs'))\REX.lnk"))

'--- 6. Desinstalar borrando los datos'
New-Item -ItemType Directory -Force "$datos\partidas", "$datos\cofre" | Out-Null; Set-Content "$datos\partidas\a.txt" 'a'; Set-Content "$datos\cofre\b.txt" 'b'
Set-ItemProperty $clave Idioma '1034' # el PC de GitHub está en inglés
Terminar (Start-Process $Nuevo -ArgumentList '/P' -PassThru)
Start-Process "$app\uninstall.exe"
[V]::Pulsar((Ventana '¿Quieres desinstalar REX?'), 1)
$h = Ventana 'Borrar también'; [V]::SendMessage((Control $h 'Borrar también'), 0xF1, 1, 0) | Out-Null; [V]::Pulsar($h, 1)
[V]::Pulsar((Ventana 'no se puede deshacer'), 6)
$h = Ventana 'Quieres conservarlas'; Foto '11-partidas' $h; [V]::Pulsar($h, 6)
[V]::Pulsar((Ventana 'Completado'), 1); SinVentanas
Ver 'los datos se borraron' (-not (Test-Path "$datos\biblioteca.json"))
Ver 'las copias de partidas siguen' ((Test-Path "$datos\partidas\a.txt") -and (Test-Path "$datos\cofre\b.txt") -and -not (Test-Path "$datos.partidas"))

'--- 7. Borrar también las copias de partidas'
New-Item -Force $clave | Out-Null; Set-ItemProperty $clave Idioma '1034'
Terminar (Start-Process $Nuevo -ArgumentList '/P' -PassThru)
Start-Process "$app\uninstall.exe"
[V]::Pulsar((Ventana '¿Quieres desinstalar REX?'), 1)
$h = Ventana 'Borrar también'; [V]::SendMessage((Control $h 'Borrar también'), 0xF1, 1, 0) | Out-Null; [V]::Pulsar($h, 1)
[V]::Pulsar((Ventana 'no se puede deshacer'), 6)
[V]::Pulsar((Ventana 'Quieres conservarlas'), 7)
[V]::Pulsar((Ventana 'Completado'), 1); SinVentanas
Ver 'no quedó nada' (-not (Test-Path $datos))

if ($script:mal) { throw "$script:mal comprobaciones mal" }
