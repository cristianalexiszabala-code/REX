# «Mantener al máximo» con el ayudante de verdad: se pone, se quita al pedirlo y se quita
# solo si REX desaparece. Uso: ./mantener.ps1 rex.exe  (con administrador; GitHub ya lo es)
param([Parameter(Mandatory)][string]$Rex)
$ErrorActionPreference = 'Stop'
$soltar = [Threading.EventWaitHandle]::new($false, 'ManualReset', 'Local\CAZU-REX-soltar')
$listo = [Threading.EventWaitHandle]::new($false, 'ManualReset', 'Local\CAZU-REX-listo')
function Minimo {
  $v = [regex]::Matches((powercfg /qh SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMIN | Out-String), '0x[0-9a-fA-F]{8}')
  if ($v.Count -lt 2) { throw 'powercfg no dio el valor' }
  [Convert]::ToInt32($v[$v.Count - 2].Value, 16)
}
function Registro($n) { (Get-ItemProperty 'HKLM:\SOFTWARE\CAZU\REX' -Name $n -ErrorAction SilentlyContinue).$n }
function Comprobar($ok, $que) { if (-not $ok) { throw "FALLA: $que" }; "bien: $que" }

powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMIN 7
powercfg /setactive SCHEME_CURRENT
Comprobar ((Minimo) -eq 7) 'punto de partida'

foreach ($caso in 'lo pide el usuario', 'REX desaparece') {
  "== $caso"
  [void]$soltar.Reset(); [void]$listo.Reset()
  $dueno = Start-Process ping -ArgumentList '-n', '600', '127.0.0.1' -PassThru -WindowStyle Hidden
  $a = Start-Process $Rex -ArgumentList '--rex-admin', $dueno.Id, 'mantener,cpu,oc,vent', '-', '-' -PassThru
  Comprobar ($listo.WaitOne(30000)) 'el ayudante avisó que está listo'
  Comprobar ((Minimo) -eq 100) 'procesador al máximo'
  Comprobar ([bool](Registro 'admin_antes')) 'lo de antes quedó guardado'
  "aviso: $(Registro 'admin_aviso')"
  Start-Sleep 12
  Comprobar (-not $a.HasExited) 'sigue puesto'
  if ($caso -eq 'REX desaparece') { Stop-Process -Id $dueno.Id } else { [void]$soltar.Set() }
  Comprobar ($a.WaitForExit(20000)) 'el ayudante terminó'
  Comprobar ((Minimo) -eq 7) 'procesador como estaba'
  Comprobar (-not (Registro 'admin_antes')) 'no quedó nada pendiente'
  Stop-Process -Id $dueno.Id -ErrorAction SilentlyContinue
}
