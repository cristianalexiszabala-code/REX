// Cuánta RAM gasta REX (él y su vista web) antes y durante un «juego» a pantalla completa.
// Uso (solo Windows): node medir.js <rex.exe>
// Sin puerto de depuración: con las herramientas de desarrollo conectadas WebView2 no se suspende.
// Firmado: CAZU
'use strict';
const { spawn, execFileSync } = require('child_process');
const path = require('path');
const fs = require('fs');
const S = ms => new Promise(r => setTimeout(r, ms));
const ps = cmd => execFileSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', cmd], { encoding: 'utf8' });

const exe = process.argv[2];
if (process.platform !== 'win32' || !exe) { console.error('Uso (en Windows): node medir.js <rex.exe>'); process.exit(2); }

// REX + los msedgewebview2.exe que cuelgan de él: RAM privada y total, en MB.
function medir(pid) {
  const salida = ps(`$p = Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name
$mios = @{ ${pid} = 1 }
do { $n = $mios.Count; foreach ($x in $p) { if ($mios.ContainsKey([int]$x.ParentProcessId)) { $mios[[int]$x.ProcessId] = 1 } } } while ($mios.Count -gt $n)
$ids = @($p | Where-Object { $mios.ContainsKey([int]$_.ProcessId) -and ($_.ProcessId -eq ${pid} -or $_.Name -eq 'msedgewebview2.exe') } | ForEach-Object { [int]$_.ProcessId })
$m = Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object { $ids -contains [int]$_.IDProcess }
"{0}|{1}|{2}" -f ($m | Measure-Object WorkingSetPrivate -Sum).Sum, ($m | Measure-Object WorkingSet -Sum).Sum, $ids.Count`);
  const [privada, total, procesos] = salida.trim().split('|').map(Number);
  return { privada: Math.round(privada / 1048576), total: Math.round(total / 1048576), procesos };
}

// Colores distintos que hay donde está la ventana de REX (una ventana vacía tiene muy pocos).
function seVe(pid, foto) {
  return +ps(`Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -Namespace W -Name R -MemberDefinition '[DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, int[] r);'
$r = New-Object 'int[]' 4; [W.R]::GetWindowRect((Get-Process -Id ${pid}).MainWindowHandle, $r) | Out-Null
$b = New-Object Drawing.Bitmap ([Math]::Max(1, $r[2]-$r[0])), ([Math]::Max(1, $r[3]-$r[1]))
[Drawing.Graphics]::FromImage($b).CopyFromScreen($r[0], $r[1], 0, 0, $b.Size); $b.Save('${foto}')
$c = @{}; for ($x = 5; $x -lt $b.Width; $x += 9) { for ($y = 45; $y -lt $b.Height; $y += 9) { $c[$b.GetPixel($x, $y).ToArgb()] = 1 } }; $c.Count`);
}

// Una ventana sin bordes que tapa toda la pantalla, como un juego. Windows solo deja pasar al
// frente a quien recibió una tecla: por eso el Alt.
const JUEGO = `Add-Type -AssemblyName System.Windows.Forms
Add-Type -Namespace W -Name V -MemberDefinition '[DllImport("user32")] public static extern void keybd_event(byte k, byte s, uint f, UIntPtr e); [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr h); [DllImport("user32")] public static extern IntPtr GetForegroundWindow(); [DllImport("shell32")] public static extern int SHQueryUserNotificationState(out int e);'
$f = New-Object Windows.Forms.Form
$f.FormBorderStyle = 'None'; $f.BackColor = 'Black'; $f.StartPosition = 'Manual'; $f.TopMost = $true
$f.Bounds = [Windows.Forms.Screen]::PrimaryScreen.Bounds
$t = New-Object Windows.Forms.Timer; $t.Interval = 3000
$t.Add_Tick({
  if ([W.V]::GetForegroundWindow() -ne $f.Handle) { [W.V]::keybd_event(18,0,0,[UIntPtr]::Zero); [W.V]::keybd_event(18,0,2,[UIntPtr]::Zero); [W.V]::SetForegroundWindow($f.Handle) | Out-Null }
  $e = 0; [W.V]::SHQueryUserNotificationState([ref]$e) | Out-Null
  [Console]::WriteLine("juego: al frente=" + ([W.V]::GetForegroundWindow() -eq $f.Handle) + " estado=" + $e)
})
$t.Start()
[Windows.Forms.Application]::Run($f)`;

(async () => {
  const rex = spawn(path.resolve(exe), [], { stdio: 'ignore' });
  let juego;
  try {
    await S(30000);
    const antes = medir(rex.pid);
    juego = spawn('powershell', ['-NoProfile', '-Command', JUEGO], { stdio: ['ignore', 'inherit', 'inherit'], windowsHide: true });
    await S(40000);
    const despues = medir(rex.pid);
    const linea = (que, a, d) => console.log(`${que}: antes=${a} MB despues=${d} MB (${d <= a ? '-' : '+'}${Math.abs(Math.round((1 - d / a) * 100))} %)`);
    linea('privada', antes.privada, despues.privada);
    linea('total', antes.total, despues.total);
    // Sin esta línea, la cifra no mide el reposo de REX sino otra cosa.
    const log = path.join(process.env.LOCALAPPDATA, 'com.cazu.rex', 'logs', 'rex.log');
    const reposo = fs.existsSync(log) && fs.readFileSync(log, 'utf8').includes('REX en reposo mientras juegas');
    console.log(`reposo: ${reposo ? 'sí' : 'NO'}`);
    if (!reposo) process.exitCode = 1;
    if (fs.existsSync(log)) console.log(fs.readFileSync(log, 'utf8').split('\n').filter(l => l.includes('reposo')).join('\n'));
    console.log(`procesos: ${antes.procesos} → ${despues.procesos}`);
    // Al cerrar el juego REX tiene que volver: se ve, contesta y no se queda en negro.
    juego.kill();
    await S(8000);
    const vuelta = medir(rex.pid);
    const foto = path.resolve('rex-vuelve.png');
    const claros = seVe(rex.pid, foto);
    console.log(`al volver: ${vuelta.privada} MB, ${claros} colores en pantalla ${claros > 30 ? '(se ve)' : '(EN BLANCO O NEGRO)'}`);
    if (claros <= 30) process.exitCode = 1;
    // Si WebView2 se cae entero, REX tiene que hacer su ventana de nuevo sin cerrarse.
    ps(`$p = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.ParentProcessId -eq ${rex.pid} -and $_.CommandLine -notmatch '--type=' }; $p | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }`);
    await S(15000);
    const otra = medir(rex.pid), colores = rex.exitCode === null ? seVe(rex.pid, path.resolve('rex-renace.png')) : 0;
    console.log(`tras caerse WebView2: REX ${rex.exitCode === null ? 'vivo' : 'CERRADO'}, ${otra.procesos} procesos, ${colores} colores`);
    if (fs.existsSync(log)) console.log(fs.readFileSync(log, 'utf8').split('\n').filter(l => /WebView2|ventana de REX/.test(l)).join('\n'));
    if (otra.procesos < 3 || colores <= 30) process.exitCode = 1;
  } finally {
    juego?.kill();
    rex.kill();
  }
})();
