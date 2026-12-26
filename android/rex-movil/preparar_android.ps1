# REX para Android: ajustes que Tauri no pone solo. Se corre UNA vez después de
# "npx tauri android init" (npm run iniciar ya lo hace). Hace copia .bak de todo.
# Firmado: CAZU
$ErrorActionPreference = "Stop"
$gen = Join-Path $PSScriptRoot "src-tauri/gen/android"
if (-not (Test-Path $gen)) { throw "Primero corre: npx tauri android init" }

function Copia($f) { if (-not (Test-Path "$f.bak")) { Copy-Item $f "$f.bak" } }

# 1) Permitir hablar con el PC por http en la red de casa (también en el APK final).
$gradle = Join-Path $gen "app/build.gradle.kts"
Copia $gradle
$t = Get-Content $gradle -Raw
$t = $t -replace 'manifestPlaceholders\["usesCleartextTraffic"\]\s*=\s*"false"', 'manifestPlaceholders["usesCleartextTraffic"] = "true"'
[IO.File]::WriteAllText($gradle, $t)

# 2) Que aparezca en la tele (Android TV / Google TV) y funcione sin pantalla táctil.
$man = Join-Path $gen "app/src/main/AndroidManifest.xml"
Copia $man
$t = Get-Content $man -Raw
# Tauri ya trae lo básico de Android TV (leanback). Falta: no exigir pantalla táctil
# ni cámara (la tele no tiene) y el cartel que se ve en el menú de la tele.
if ($t -notmatch 'android.hardware.touchscreen') {
  $t = $t -replace '(<application)', "<uses-feature android:name=`"android.hardware.touchscreen`" android:required=`"false`" />`n    <uses-feature android:name=`"android.hardware.camera`" android:required=`"false`" />`n`n    `$1"
}
if ($t -notmatch 'android:banner') {
  $t = $t -replace '<application', '<application android:banner="@drawable/banner_tv"'
}
if ($t -notmatch 'LEANBACK_LAUNCHER') {
  $t = $t -replace '(<category android:name="android.intent.category.LAUNCHER"\s*/>)', "`$1`n                <category android:name=`"android.intent.category.LEANBACK_LAUNCHER`" />"
}
# 3) Cámara para el QR: permiso explícito, y que no la exija (la tele no tiene).
#    El lector de QR pide "camera.any" obligatoria; aquí se vuelve opcional.
if ($t -notmatch 'xmlns:tools') {
  $t = $t -replace '<manifest ', '<manifest xmlns:tools="http://schemas.android.com/tools" '
}
if ($t -notmatch 'android.permission.CAMERA') {
  $t = $t -replace '(<application)', "<uses-permission android:name=`"android.permission.CAMERA`" />`n    `$1"
}
if ($t -notmatch 'android.hardware.camera.any') {
  $t = $t -replace '(<application)', "<uses-feature android:name=`"android.hardware.camera.any`" android:required=`"false`" tools:replace=`"android:required`" />`n    `$1"
}
# 4) Android 11+ esconde las demás apps: para abrir Moonlight o GameNative directo hay que nombrarlas.
if ($t -notmatch 'com.limelight') {
  $t = $t -replace '(<application)', "<queries><package android:name=`"com.limelight`" /><package android:name=`"app.gamenative`" /></queries>`n    `$1"
}
# 5) Mando de REX encima de Moonlight (kotlin/RexCapa.kt): ventana superpuesta + servicio en primer plano.
if ($t -notmatch 'SYSTEM_ALERT_WINDOW') {
  $t = $t -replace '(<application)', "<uses-permission android:name=`"android.permission.SYSTEM_ALERT_WINDOW`" />`n    <uses-permission android:name=`"android.permission.FOREGROUND_SERVICE`" />`n    <uses-permission android:name=`"android.permission.FOREGROUND_SERVICE_SPECIAL_USE`" />`n    <uses-permission android:name=`"android.permission.VIBRATE`" />`n    `$1"
}
if ($t -notmatch 'RexCapa') {
  $t = $t -replace '(</application>)', "    <service android:name=`"com.cazu.rex.movil.RexCapa`" android:exported=`"false`" android:foregroundServiceType=`"specialUse`">`n            <property android:name=`"android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE`" android:value=`"Mando tactil de REX encima de Moonlight`" />`n        </service>`n    `$1"
}
# 6) Juegos Android (kotlin/RexApps.kt): ver las apps que se pueden abrir e instalar un .apk elegido.
if ($t -notmatch 'REQUEST_INSTALL_PACKAGES') {
  $t = $t -replace '(<application)', "<uses-permission android:name=`"android.permission.REQUEST_INSTALL_PACKAGES`" />`n    `$1"
  $t = $t -replace '</queries>', '<intent><action android:name="android.intent.action.MAIN" /><category android:name="android.intent.category.LAUNCHER" /></intent></queries>'
}
# 7) PlayStation 1 (kotlin/RexPs1.kt): su pantalla va en otro proceso, así un juego que falle no cierra REX.
# Y en su propia tarea: MainActivity es singleTask y, en la misma, tocar el icono de REX cerraría el juego.
if ($t -notmatch 'RexPs1') {
  $t = $t -replace '(</application>)', "    <activity android:name=`"com.cazu.rex.movil.RexPs1`" android:exported=`"false`" android:process=`":ps1`" android:launchMode=`"singleTask`" android:taskAffinity=`"com.cazu.rex.juego`" android:autoRemoveFromRecents=`"true`" android:theme=`"@android:style/Theme.DeviceDefault.NoActionBar.Fullscreen`" android:configChanges=`"orientation|keyboardHidden|keyboard|screenSize|smallestScreenSize|screenLayout|navigation|uiMode|density`" />`n    `$1"
}
# En Android 16 atrás ya no llama a onBackPressed si la app apunta a él: sin esto, atrás cerraría el juego en vez de abrir su menú.
if ($t -notmatch 'enableOnBackInvokedCallback') { $t = $t -replace '(android:name="com\.cazu\.rex\.movil\.RexPs1")', '$1 android:enableOnBackInvokedCallback="false"' }
# 8) PlayStation (kotlin/RexPlay.kt): ver los emuladores instalados y el selector de carpetas.
if ($t -notmatch 'org.ppsspp.ppsspp') {
  $emu = 'org.ppsspp.ppssppgold','org.ppsspp.ppsspp','com.armsx2','come.nanodata.armsx2','com.cazu.rex.ps3','com.armsx3','com.armsx3.play' | ForEach-Object { "<package android:name=`"$_`" />" }
  $t = $t -replace '<queries>', ('<queries>' + ($emu -join ''))
}
if ($t -notmatch 'RexElegir') {
  $t = $t -replace '(</application>)', "    <activity android:name=`"com.cazu.rex.movil.RexElegir`" android:exported=`"false`" android:theme=`"@android:style/Theme.Translucent.NoTitleBar`" />`n    `$1"
}
# 9) Trucos en vivo encima de PPSSPP, ARMSX2 y «REX PS3» (kotlin/RexTrucos.kt).
if ($t -notmatch 'RexCapaTrucos') {
  $t = $t -replace '(</application>)', "    <service android:name=`"com.cazu.rex.movil.RexCapaTrucos`" android:exported=`"false`" android:process=`":trucos`" android:foregroundServiceType=`"specialUse`">`n            <property android:name=`"android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE`" android:value=`"Menu de trucos de REX encima del juego`" />`n        </service>`n    `$1"
}
# 10) «¿Cerrar las otras apps?» antes de jugar (Android 13 o menor).
if ($t -notmatch 'KILL_BACKGROUND_PROCESSES') {
  $t = $t -replace '(<application)', "<uses-permission android:name=`"android.permission.KILL_BACKGROUND_PROCESSES`" />`n    `$1"
}
# 13) Unity con GameNative (unity.rs): dejar el juego en su carpeta. El jugador lo activa en los ajustes de Android; sin él, va a Descargas.
if ($t -notmatch 'MANAGE_EXTERNAL_STORAGE') {
  $t = $t -replace '(<application)', "<uses-permission android:name=`"android.permission.MANAGE_EXTERNAL_STORAGE`" tools:ignore=`"ScopedStorage`" />`n    `$1"
}
# 14) Partidas al día con REX cerrado (kotlin/RexAlDia.kt): tarea de Android con wifi, en su propio proceso.
if ($t -notmatch 'RexAlDia') {
  $t = $t -replace '(<application)', "<uses-permission android:name=`"android.permission.ACCESS_NETWORK_STATE`" />`n    <uses-permission android:name=`"android.permission.RECEIVE_BOOT_COMPLETED`" />`n    `$1"
  $t = $t -replace '(</application>)', "    <service android:name=`"com.cazu.rex.movil.RexAlDia`" android:exported=`"false`" android:process=`":partidas`" android:permission=`"android.permission.BIND_JOB_SERVICE`" />`n    `$1"
}
# 11) Android trata a REX como juego: modo juego del celular y prioridad al jugar.
if ($t -notmatch 'appCategory') { $t = $t -replace '<application', '<application android:appCategory="game"' }
# 12) «Abrir con REX» desde las descargas (play_abrir.rs). Solo por tipo: las direcciones no traen extensión.
if ($t -notmatch 'Abrir con REX') {
  $tipos = 'application/zip','application/x-zip-compressed','application/x-7z-compressed','application/vnd.rar','application/rar','application/x-rar','application/x-rar-compressed','application/x-iso9660-image','application/x-cd-image','application/octet-stream' | ForEach-Object { "                <data android:mimeType=`"$_`" />" }
  $filtro = "            <intent-filter android:label=`"Abrir con REX`">`n                <action android:name=`"android.intent.action.VIEW`" />`n                <action android:name=`"android.intent.action.SEND`" />`n                <category android:name=`"android.intent.category.DEFAULT`" />`n" + ($tipos -join "`n") + "`n            </intent-filter>"
  $t = [regex]::new('(android:name="\.MainActivity"[\s\S]*?</intent-filter>)').Replace($t, "`$1`n$filtro", 1)
  if ($t -notmatch 'Abrir con REX') { throw "No encontré MainActivity en el manifiesto" }
}
[IO.File]::WriteAllText($man, $t)
# Rust llama a RexApps por su nombre: que el optimizador no la borre ni la renombre.
[IO.File]::WriteAllText((Join-Path $gen "app/rex-apps.pro"), "-keep class com.cazu.rex.movil.RexApps { *; }`n-keep class com.cazu.rex.movil.RexPlay { *; }`n-keep class com.cazu.rex.movil.RexElegir { *; }`n-keep class com.cazu.rex.movil.Ps1Nativo { *; }`n-keep class com.cazu.rex.movil.VivoNativo { *; }`n-keep class com.cazu.rex.movil.RexAlDia { *; }`n-keep class com.cazu.rex.movil.AlDiaNativo { *; }`n-keep class com.cazu.rex.movil.MainActivity { *; }`n")
$act = Get-ChildItem (Join-Path $gen "app/src/main/java") -Recurse -Filter MainActivity.kt | Select-Object -First 1
# Al volver desde Recientes, Android entrega otra vez el mismo archivo: no se vuelve a ofrecer.
$k = Get-Content $act.FullName -Raw
if ($k -notmatch 'LAUNCHED_FROM_HISTORY') {
  $no = 'if (savedInstanceState != null || intent.flags and android.content.Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) intent = android.content.Intent(android.content.Intent.ACTION_MAIN)'
  if ($k -match 'super\.onCreate\(savedInstanceState\)') { $k = $k -replace '(super\.onCreate\(savedInstanceState\))', "$no`n    `$1" }
  else { $k = $k -replace 'class MainActivity\s*:\s*TauriActivity\(\)(\s*\{\s*\})?', "class MainActivity : TauriActivity() {`n  override fun onCreate(savedInstanceState: android.os.Bundle?) {`n    $no`n    super.onCreate(savedInstanceState)`n  }`n}" }
  if ($k -notmatch 'LAUNCHED_FROM_HISTORY') { throw "No pude preparar MainActivity.kt" }
  [IO.File]::WriteAllText($act.FullName, $k)
}
# El botón atrás vuelve un paso dentro de REX (kotlin/atras.txt).
$k = Get-Content $act.FullName -Raw
if ($k -notmatch 'REX_ATRAS') {
  $trae = (Get-Content (Join-Path $PSScriptRoot "kotlin/atras.txt") -Raw).TrimEnd() + "`n}`n"
  $k = if ($k.TrimEnd().EndsWith('}')) { $k.TrimEnd().Substring(0, $k.TrimEnd().Length - 1) + $trae } else { throw "No pude preparar MainActivity.kt" }
  [IO.File]::WriteAllText($act.FullName, $k)
}
# Con un juego abierto, volver a REX (icono, Recientes o «Abrir con») trae el juego.
$k = Get-Content $act.FullName -Raw
if ($k -notmatch 'moveToFront') {
  $trae = "`n  override fun onStart() {`n    super.onStart()`n    try { (getSystemService(ACTIVITY_SERVICE) as android.app.ActivityManager).appTasks.firstOrNull { it.taskInfo?.let { t -> t.numActivities > 0 && t.baseActivity?.className?.endsWith(`".RexPs1`") == true } == true }?.moveToFront() } catch (_: Exception) {}`n  }`n}`n"
  $k = if ($k.TrimEnd().EndsWith('}')) { $k.TrimEnd() -replace '\}$', $trae.Replace('$', '$$') } else { throw "No pude preparar MainActivity.kt" }
  [IO.File]::WriteAllText($act.FullName, $k)
}
# Pantalla completa al jugar en el visor (capa.rs pantalla_completa llama a rexCompleta). Vale también para los juegos
# de RPG Maker XP/VX, que salen del visor, y se repone sola al volver a REX, al cerrar el teclado o un aviso.
$k = Get-Content $act.FullName -Raw
if ($k -notmatch 'rexCompleta') {
  $trae = (Get-Content (Join-Path $PSScriptRoot "kotlin/completa.txt") -Raw).TrimEnd() + "`n}`n"
  $k = if ($k.TrimEnd().EndsWith('}')) { $k.TrimEnd().Substring(0, $k.TrimEnd().Length - 1) + $trae } else { throw "No pude preparar MainActivity.kt" }
  [IO.File]::WriteAllText($act.FullName, $k)
}
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexCapa.kt") (Join-Path $act.DirectoryName "RexCapa.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexApps.kt") (Join-Path $act.DirectoryName "RexApps.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexPlay.kt") (Join-Path $act.DirectoryName "RexPlay.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexPs1.kt") (Join-Path $act.DirectoryName "RexPs1.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexMandos.kt") (Join-Path $act.DirectoryName "RexMandos.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexMandosPantalla.kt") (Join-Path $act.DirectoryName "RexMandosPantalla.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexTrucos.kt") (Join-Path $act.DirectoryName "RexTrucos.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexAlDia.kt") (Join-Path $act.DirectoryName "RexAlDia.kt") -Force
Copy-Item (Join-Path $PSScriptRoot "kotlin/RexLento.kt") (Join-Path $act.DirectoryName "RexLento.kt") -Force

$draw = Join-Path $gen "app/src/main/res/drawable"
New-Item -ItemType Directory -Force $draw | Out-Null
Copy-Item (Join-Path $PSScriptRoot "banner_tv.png") (Join-Path $draw "banner_tv.png") -Force

Write-Host "Listo: http en la red de casa + icono en la tele. Copias en *.bak" -ForegroundColor Green
