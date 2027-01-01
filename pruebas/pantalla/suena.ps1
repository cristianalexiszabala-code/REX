# Una ventana que repite un .wav, como un juego con voces. Firmado: CAZU
param([string]$Titulo, [string]$Wav)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$f = New-Object Windows.Forms.Form -Property @{ Text = $Titulo; ClientSize = '960,540'; StartPosition = 'CenterScreen'; BackColor = 'MidnightBlue'; TopMost = $true }
$s = New-Object Media.SoundPlayer $Wav
$f.add_Shown({ $s.PlayLooping() })
[void]$f.ShowDialog()
