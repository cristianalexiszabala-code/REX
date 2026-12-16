# REX · llave para firmar el APK de Android. Clic derecho › "Ejecutar con PowerShell".
# - Si aún no existe, la crea con el propio Windows (sin Java ni Android Studio).
# - Si ya existe, usa LA MISMA (nunca crea otra: cambiarla rompe las actualizaciones).
# - Abre una ventanita con 2 botones para copiar lo que va en GitHub. La contraseña
#   no se ve en pantalla: solo pasa por el portapapeles y se borra al cerrar.
# - Copia de la llave en Documentos\REX_llave_android (contraseña cifrada con tu usuario
#   de Windows). Guárdala en una USB.
# Firmado: CAZU
$ErrorActionPreference = "Stop"
try {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $carpeta = Join-Path ([Environment]::GetFolderPath("MyDocuments")) "REX_llave_android"
  $pfx = Join-Path $carpeta "rex_android.pfx"
  $cifrada = Join-Path $carpeta "contrasena_cifrada.txt"

  if ((Test-Path $pfx) -and (Test-Path $cifrada)) {
    # Ya existe: se reutiliza la misma llave.
    $segura = Get-Content $cifrada | ConvertTo-SecureString
    $clave = [Runtime.InteropServices.Marshal]::PtrToStringAuto([Runtime.InteropServices.Marshal]::SecureStringToBSTR($segura))
    $estado = "Usando tu llave de siempre (Documentos\REX_llave_android)."
  } else {
    New-Item -ItemType Directory -Force $carpeta | Out-Null
    $cert = New-SelfSignedCertificate -Subject "CN=CAZU REX, O=REX" -KeyAlgorithm RSA -KeyLength 2048 `
      -KeyExportPolicy Exportable -NotAfter (Get-Date).AddYears(30) -CertStoreLocation Cert:\CurrentUser\My
    $bytes = New-Object byte[] 24; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
    $clave = [Convert]::ToBase64String($bytes) -replace '[+/=]', 'x'
    $segura = ConvertTo-SecureString $clave -AsPlainText -Force
    try {
      Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $segura -CryptoAlgorithmOption AES256_SHA256 | Out-Null
    } catch {
      Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $segura | Out-Null   # Windows más viejo
    }
    $segura | ConvertFrom-SecureString | Set-Content $cifrada
    Remove-Item ("Cert:\CurrentUser\My\" + $cert.Thumbprint) -Force
    $estado = "Llave nueva creada en Documentos\REX_llave_android. Guárdala en una USB."
  }
  $b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($pfx))

  # ---------- ventanita ----------
  $f = New-Object Windows.Forms.Form
  $f.Text = "REX · llave del APK"; $f.Size = New-Object Drawing.Size(560, 430); $f.StartPosition = "CenterScreen"
  $f.BackColor = [Drawing.Color]::FromArgb(18, 10, 28); $f.ForeColor = [Drawing.Color]::White; $f.TopMost = $true
  $f.Font = New-Object Drawing.Font("Segoe UI", 11)
  $t = New-Object Windows.Forms.Label
  $t.Location = New-Object Drawing.Point(20, 15); $t.Size = New-Object Drawing.Size(510, 150)
  $t.Text = "$estado`n`nEn GitHub (Settings › Secrets and variables › Actions) pulsa`n«New repository secret» DOS veces:`n`n1) Name: ANDROID_KEY_BASE64   →  Secret: pulsa el botón 1 y pega (Ctrl+V)`n2) Name: ANDROID_KEY_PASSWORD  →  Secret: pulsa el botón 2 y pega (Ctrl+V)"
  $f.Controls.Add($t)
  $estadoL = New-Object Windows.Forms.Label
  $estadoL.Location = New-Object Drawing.Point(20, 330); $estadoL.Size = New-Object Drawing.Size(510, 30); $estadoL.ForeColor = [Drawing.Color]::FromArgb(89, 217, 157)
  $f.Controls.Add($estadoL)
  function Boton($texto, $y, $valor, $nombre) {
    $b = New-Object Windows.Forms.Button
    $b.Text = $texto; $b.Location = New-Object Drawing.Point(20, $y); $b.Size = New-Object Drawing.Size(510, 50)
    $b.BackColor = [Drawing.Color]::FromArgb(155, 109, 255); $b.FlatStyle = "Flat"
    $b.Add_Click({ [Windows.Forms.Clipboard]::SetText($valor); $estadoL.Text = "✓ Copiado. Pégalo en GitHub con el nombre $nombre" }.GetNewClosure())
    $f.Controls.Add($b)
  }
  Boton "1) Copiar ANDROID_KEY_BASE64" 180 $b64 "ANDROID_KEY_BASE64"
  Boton "2) Copiar ANDROID_KEY_PASSWORD" 245 $clave "ANDROID_KEY_PASSWORD"
  $f.Add_FormClosed({ [Windows.Forms.Clipboard]::SetText(" ") })
  [void]$f.ShowDialog()
  $clave = $null; $b64 = $null
  Write-Host "Listo. Portapapeles borrado." -ForegroundColor Green
} catch {
  Write-Host "Algo falló: $($_.Exception.Message)" -ForegroundColor Red
  Read-Host "Pulsa Enter para cerrar (mándale una foto de este mensaje a Claude)"
}
