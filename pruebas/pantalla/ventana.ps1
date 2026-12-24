# Un «juego» de mentira con texto, para rex-pantalla. Firmado: CAZU
param([string]$Titulo, [string]$Texto, [string]$Letra = 'Segoe UI')
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$f = New-Object Windows.Forms.Form -Property @{ Text = $Titulo; ClientSize = '960,540'; StartPosition = 'CenterScreen'; BackColor = 'MidnightBlue'; TopMost = $true }
$l = New-Object Windows.Forms.Label -Property @{ Text = $Texto; ForeColor = 'White'; Dock = 'Fill'; Padding = '40,300,40,0'; Font = New-Object Drawing.Font($Letra, 18) }
$f.Controls.Add($l)
[void]$f.ShowDialog()
