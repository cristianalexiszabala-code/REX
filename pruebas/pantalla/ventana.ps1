# Un «juego» de mentira con texto, para rex-pantalla. Firmado: CAZU
param([string]$Titulo, [string]$Texto, [string]$Letra = 'Segoe UI', [string]$Texto2, [int]$Segundos)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$f = New-Object Windows.Forms.Form -Property @{ Text = $Titulo; ClientSize = '960,540'; StartPosition = 'CenterScreen'; BackColor = 'MidnightBlue'; TopMost = $true }
$l = New-Object Windows.Forms.Label -Property @{ Text = $Texto; ForeColor = 'White'; Dock = 'Fill'; Padding = '40,400,40,0'; Font = New-Object Drawing.Font($Letra, 18) }
$f.Controls.Add($l)
# Como un diálogo que avanza: a los N segundos cambia el texto.
if ($Segundos) { $r = New-Object Windows.Forms.Timer -Property @{ Interval = $Segundos * 1000 }; $r.add_Tick({ $l.Text = $Texto2; $r.Stop() }); $r.Start() }
[void]$f.ShowDialog()
