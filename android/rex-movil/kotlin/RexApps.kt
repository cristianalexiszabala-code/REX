// Juegos Android del teléfono: lista de los instalados (con su ícono) e instalación de un
// .apk/.apks/.xapk descargado, con la ventana de confirmación normal de Android.
// Rust (src/apk.rs) llama a estas funciones por JNI; preparar_android.ps1 copia el archivo.
// Firmado: CAZU
package com.cazu.rex.movil

import android.app.AppOpsManager
import android.app.PendingIntent
import android.content.ActivityNotFoundException
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.os.StatFs
import android.provider.Settings
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.InputStream
import java.util.zip.ZipInputStream

object RexApps {
    private const val ACCION = "com.cazu.rex.APK_INSTALADO"
    @Volatile private var estado = ""

    /** Apps que se pueden abrir (menos REX). `juego` = Android la marca como juego. */
    @JvmStatic
    fun lista(ctx: Context): String {
        val pm = ctx.packageManager
        val r = JSONArray()
        val vistos = HashSet<String>()
        for (x in pm.queryIntentActivities(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER), 0)) {
            val a = x.activityInfo.applicationInfo
            if (a.packageName == ctx.packageName || !vistos.add(a.packageName)) continue
            val juego = esJuego(a)
            // Las apps del sistema solo salen si son juegos.
            if (!juego && a.flags and ApplicationInfo.FLAG_SYSTEM != 0) continue
            r.put(JSONObject().put("paquete", a.packageName).put("nombre", a.loadLabel(pm).toString())
                .put("juego", juego).put("bytes", rutas(a).sumOf { File(it).length() })
                .put("icono", icono(pm, a)))
        }
        return r.toString()
    }

    @Suppress("DEPRECATION")
    private fun esJuego(a: ApplicationInfo) =
        a.flags and ApplicationInfo.FLAG_IS_GAME != 0 ||
            (Build.VERSION.SDK_INT >= 26 && a.category == ApplicationInfo.CATEGORY_GAME) ||
            // Muchos juegos descargados no se marcan: se reconocen por su motor.
            motorDeJuego(a)

    private fun motorDeJuego(a: ApplicationInfo): Boolean {
        val libs = File(a.nativeLibraryDir ?: return false).list() ?: return false
        return libs.any { it in MOTORES || it.startsWith("libcocos2d") }
    }
    private val MOTORES = setOf("libunity.so", "libUE4.so", "libUnreal.so", "libgodot_android.so", "libyoyo.so", "libgdx.so", "librenpython.so", "libmkxp.so", "libeasyrpg_android.so")

    private fun rutas(a: ApplicationInfo): List<String> = listOf(a.sourceDir) + (a.splitSourceDirs?.toList() ?: emptyList())

    private fun icono(pm: PackageManager, a: ApplicationInfo): String = try {
        val d = a.loadIcon(pm)
        val b = Bitmap.createBitmap(96, 96, Bitmap.Config.ARGB_8888)
        d.setBounds(0, 0, 96, 96)
        d.draw(Canvas(b))
        val s = ByteArrayOutputStream()
        @Suppress("DEPRECATION")
        b.compress(Bitmap.CompressFormat.WEBP, 80, s)
        b.recycle()
        "data:image/webp;base64," + Base64.encodeToString(s.toByteArray(), Base64.NO_WRAP)
    } catch (e: Throwable) { "" }

    /** Archivos .apk de una app instalada (el principal y sus partes), para copiarla al PC. */
    @JvmStatic
    fun archivos(ctx: Context, paquete: String): String {
        val a = ctx.packageManager.getApplicationInfo(paquete, 0)
        return JSONObject().put("nombre", a.loadLabel(ctx.packageManager).toString()).put("rutas", JSONArray(rutas(a))).toString()
    }

    /** Empieza a instalar. Android muestra su ventana; el resultado se lee con `estado()`. */
    @JvmStatic
    fun instalar(ctx: Context, origen: String) {
        estado = "copiando"
        val inst = ctx.packageManager.packageInstaller
        val id = inst.createSession(PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL))
        try {
            inst.openSession(id).use { s ->
                if (esApk(ctx, origen)) abrir(ctx, origen).use { escribir(s, "base.apk", it) }
                else ZipInputStream(abrir(ctx, origen).buffered()).use { z ->
                    var n = 0
                    while (true) {
                        val e = z.nextEntry ?: break
                        val nombre = e.name.lowercase()
                        if (nombre.endsWith(".obb")) throw Exception("Este juego trae datos aparte (.obb) y Android no deja que REX los ponga. Instálalo con la app de la tienda de donde lo bajaste.")
                        if (nombre.endsWith(".apk") && !nombre.contains('/')) escribir(s, "p${n++}.apk", z)
                    }
                    if (n == 0) throw Exception("Ese archivo no es un juego de Android (.apk, .apks o .xapk)")
                }
                escuchar(ctx.applicationContext)
                val i = Intent(ACCION).setPackage(ctx.packageName)
                val f = PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)
                s.commit(PendingIntent.getBroadcast(ctx, id, i, f).intentSender)
            }
            if (estado == "copiando") estado = "esperando"
        } catch (e: Throwable) {
            try { inst.abandonSession(id) } catch (_: Throwable) {}
            estado = "error:" + (e.message ?: "No pude leer el archivo")
        }
    }

    /** copiando · esperando · listo:<paquete> · error:<motivo> */
    @JvmStatic
    fun estado(): String = estado

    private fun abrir(ctx: Context, origen: String): InputStream =
        if (origen.startsWith("content://")) ctx.contentResolver.openInputStream(Uri.parse(origen)) ?: throw Exception("No pude abrir el archivo")
        else File(origen).inputStream()

    /** Un .apk tiene AndroidManifest.xml en la raíz; un .apks/.xapk tiene otros .apk. */
    private fun esApk(ctx: Context, origen: String): Boolean = ZipInputStream(abrir(ctx, origen).buffered()).use { z ->
        while (true) {
            val e = z.nextEntry ?: return false
            if (e.name == "AndroidManifest.xml") return true
            if (!e.name.contains('/') && e.name.lowercase().endsWith(".apk")) return false
        }
        @Suppress("UNREACHABLE_CODE") false
    }

    private fun escribir(s: PackageInstaller.Session, nombre: String, de: InputStream) {
        s.openWrite(nombre, 0, -1).use { a -> de.copyTo(a, 1 shl 18); s.fsync(a) }
    }

    /* ---- Unity de Windows con GameNative (src/unity.rs) ---- */

    /** "1" si la app ("" = REX) tiene acceso a todos los archivos. Antes de Android 11 ese permiso no existe. */
    @JvmStatic
    fun archivosDe(ctx: Context, paquete: String): String {
        if (Build.VERSION.SDK_INT < 30) return "0"
        if (paquete.isEmpty()) return if (Environment.isExternalStorageManager()) "1" else "0"
        return try {
            val ops = ctx.getSystemService(Context.APP_OPS_SERVICE) as AppOpsManager
            val uid = ctx.packageManager.getApplicationInfo(paquete, 0).uid
            if (ops.unsafeCheckOpNoThrow("android:manage_external_storage", uid, paquete) == AppOpsManager.MODE_ALLOWED) "1" else "0"
        } catch (e: Throwable) { "0" }
    }

    /** Bytes libres de verdad (Android puede vaciar cachés para una descarga grande). */
    @JvmStatic
    fun libres(@Suppress("UNUSED_PARAMETER") ctx: Context, ruta: String): String = StatFs(ruta).availableBytes.toString()

    @JvmStatic
    fun pedirArchivos(ctx: Context, paquete: String) {
        if (Build.VERSION.SDK_INT < 30) throw Exception("Hace falta Android 11 o más nuevo")
        val de = Uri.parse("package:" + paquete.ifEmpty { ctx.packageName })
        try { ctx.startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, de).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
        catch (e: ActivityNotFoundException) { ctx.startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
    }

    /** Pide a GameNative que abra un juego propio por su número, con argumentos de Unity. */
    @JvmStatic
    fun abrirUnity(ctx: Context, pedido: String) {
        val p = JSONObject(pedido)
        val i = Intent("app.gamenative.LAUNCH_GAME").setPackage("app.gamenative")
            .putExtra("app_id", p.getInt("app_id")).putExtra("game_source", "CUSTOM_GAME").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (p.getString("args").isNotEmpty()) i.putExtra("exec_args", p.getString("args"))
        ctx.startActivity(i)
    }

    private var receptor: BroadcastReceiver? = null
    private fun escuchar(app: Context) {
        if (receptor != null) return
        val r = object : BroadcastReceiver() {
            override fun onReceive(c: Context, i: Intent) {
                when (val n = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
                    PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                        @Suppress("DEPRECATION")
                        val pide = i.getParcelableExtra<Intent>(Intent.EXTRA_INTENT) ?: return
                        try { c.startActivity(pide.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) } catch (e: Throwable) { estado = "error:" + e.message }
                    }
                    PackageInstaller.STATUS_SUCCESS -> estado = "listo:" + (i.getStringExtra(PackageInstaller.EXTRA_PACKAGE_NAME) ?: "")
                    else -> estado = "error:" + when (n) {
                        PackageInstaller.STATUS_FAILURE_ABORTED -> "Cancelaste la instalación"
                        PackageInstaller.STATUS_FAILURE_INCOMPATIBLE -> "Este juego no es compatible con tu teléfono"
                        PackageInstaller.STATUS_FAILURE_STORAGE -> "No hay espacio en el teléfono"
                        PackageInstaller.STATUS_FAILURE_CONFLICT -> "Ya tienes ese juego con otra firma. Android no deja mezclarlos."
                        PackageInstaller.STATUS_FAILURE_BLOCKED -> "Android bloqueó la instalación"
                        else -> i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "Android no pudo instalarlo"
                    }
                }
            }
        }
        val f = IntentFilter(ACCION)
        if (Build.VERSION.SDK_INT >= 33) app.registerReceiver(r, f, Context.RECEIVER_NOT_EXPORTED)
        else @Suppress("UnspecifiedRegisterReceiverFlag") app.registerReceiver(r, f)
        receptor = r
    }
}
