# REX · crea la llave para firmar el APK de Android. Se corre UNA sola vez en tu PC.
# - No necesita Java ni Android Studio: usa el propio Windows.
# - La contraseña es al azar, no se muestra ni se guarda en ningún archivo: va directo al
#   portapapeles para pegarla en GitHub (Settings › Secrets and variables › Actions).
# - Deja una copia de la llave en Documentos\REX_llave_android: el .pfx y su contraseña CIFRADA
#   con tu usuario de Windows (DPAPI: solo tu usuario en este PC puede descifrarla).
#   Guárdala: si se pierde, el REX del teléfono no se podrá actualizar.
# Firmado: CAZU
$ErrorActionPreference = "Stop"
$carpeta = Join-Path ([Environment]::GetFolderPath("MyDocuments")) "REX_llave_android"
if (Test-Path (Join-Path $carpeta "rex_android.pfx")) {
  Write-Host "Ya existe una llave en $carpeta. No creo otra (cambiarla rompe las actualizaciones)." -ForegroundColor Yellow
  exit 1
}
New-Item -ItemType Directory -Force $carpeta | Out-Null

$cert = New-SelfSignedCertificate -Subject "CN=CAZU REX, O=REX" -KeyAlgorithm RSA -KeyLength 2048 `
  -KeyExportPolicy Exportable -NotAfter (Get-Date).AddYears(30) -CertStoreLocation Cert:\CurrentUser\My

# Contraseña al azar (solo en memoria, en el portapapeles y cifrada con tu usuario de Windows).
$bytes = New-Object byte[] 24; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
$clave = [Convert]::ToBase64String($bytes) -replace '[+/=]', 'x'
$segura = ConvertTo-SecureString $clave -AsPlainText -Force
$pfx = Join-Path $carpeta "rex_android.pfx"
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $segura -CryptoAlgorithmOption AES256_SHA256 | Out-Null
$segura | ConvertFrom-SecureString | Set-Content (Join-Path $carpeta "contrasena_cifrada.txt")
$b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($pfx))

Remove-Item ("Cert:\CurrentUser\My\" + $cert.Thumbprint) -Force   # la llave ya no queda suelta en Windows

Write-Host ""
Write-Host "Abre tu repositorio en GitHub › Settings › Secrets and variables › Actions › New repository secret" -ForegroundColor Cyan
Set-Clipboard -Value $b64
Read-Host "1) Nombre: ANDROID_KEY_BASE64 · Valor: pega (Ctrl+V). Ya está copiado. Pulsa Enter cuando lo guardes"
Set-Clipboard -Value $clave
Read-Host "2) Nombre: ANDROID_KEY_PASSWORD · Valor: pega (Ctrl+V). Ya está copiado. Pulsa Enter cuando lo guardes"
Set-Clipboard -Value " "
$clave = $null; $b64 = $null
Write-Host "Listo. Portapapeles borrado. Copia de seguridad en $carpeta (guárdala en una USB)." -ForegroundColor Green
