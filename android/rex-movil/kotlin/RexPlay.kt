// PlayStation en REX: la carpeta de juegos de la persona, abrirlos en PPSSPP/ARMSX2/ARMSX3 y leer
// o escribir los ajustes del emulador en la carpeta que ella elija.
// Rust (src/play.rs) llama a `orden` por JNI; preparar_android.ps1 copia el archivo.
// Firmado: CAZU
package com.cazu.rex.movil

import android.app.Activity
import android.app.ActivityManager
import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.OpenableColumns
import android.system.Os
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import org.json.JSONArray
import org.json.JSONObject

private const val PREFS = "rex_play"
private val JUEGOS = Regex(".*\\.(iso|bin|img|cue|cso|isz|chd|pbp|elf|zip|7z|rar|[rs]\\d\\d)$", RegexOption.IGNORE_CASE)

/** Ventana transparente solo para el selector de carpetas (desde JNI no llega onActivityResult). */
class RexElegir : Activity() {
    override fun onCreate(guardado: Bundle?) {
        super.onCreate(guardado)
        if (guardado != null) return
        try {
            // «archivo» = un juego suelto: ACTION_OPEN_DOCUMENT deja guardar el permiso y no hay que copiarlo.
            startActivityForResult(if (intent.getStringExtra("para") == "archivo")
                Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*")
            else Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), 1)
        } catch (e: Exception) {
            finish()
        }
    }

    override fun onActivityResult(codigo: Int, resultado: Int, datos: Intent?) {
        super.onActivityResult(codigo, resultado, datos)
        val uri = datos?.data
        if (intent.getStringExtra("para") == "archivo") {
            if (uri != null) {
                // También el de escribir, para poder borrar el juego desde REX; si no lo dan, basta con leer.
                val leer = Intent.FLAG_GRANT_READ_URI_PERMISSION
                try { contentResolver.takePersistableUriPermission(uri, leer or Intent.FLAG_GRANT_WRITE_URI_PERMISSION) } catch (e: SecurityException) {
                    try { contentResolver.takePersistableUriPermission(uri, leer) } catch (e: SecurityException) {}
                }
                RexPlay.archivo = uri.toString()
            }
            finish()
            return
        }
        val para = intent.getStringExtra("para")
        if (resultado == RESULT_OK && uri != null && para != null) {
            var permisos = Intent.FLAG_GRANT_READ_URI_PERMISSION
            permisos = permisos or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
            try {
                contentResolver.takePersistableUriPermission(uri, permisos)
                getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString(para, uri.toString()).apply()
            } catch (e: SecurityException) { }
        }
        finish()
    }

    override fun onDestroy() {
        if (isFinishing) RexPlay.eligiendo = false
        super.onDestroy()
    }
}

object RexPlay {
    @Volatile var eligiendo = false
    @Volatile var archivo = ""

    @JvmStatic
    fun orden(ctx: Context, texto: String): String = try {
        val o = JSONObject(texto)
        val r: Any? = when (o.getString("que")) {
            "elegir" -> elegir(ctx, o.getString("para"))
            "estado" -> estado(ctx)
            "propia" -> java.io.File(ctx.getExternalFilesDir(null) ?: ctx.filesDir, "juegos").let {
                it.mkdirs()
                JSONObject().put("ruta", it.absolutePath).put("libre", it.usableSpace)
            }
            "archivos" -> archivos(ctx)
            "fd" -> ctx.contentResolver.openFileDescriptor(Uri.parse(o.getString("uri")), "r")!!.detachFd()
            "abrir" -> abrir(ctx, Uri.parse(o.getString("uri")), o.getJSONArray("apps"))
            "hay" -> buscar(ctx, o.getString("para"), o.getString("ruta")) != null
            "leer" -> leer(ctx, o.getString("para"), o.getString("ruta"))
            "escribir" -> escribir(ctx, o.getString("para"), o.getString("ruta"), o.getString("texto"))
            "borrar" -> buscar(ctx, o.getString("para"), o.getString("ruta"))?.let { DocumentsContract.deleteDocument(ctx.contentResolver, it) }
            "listar" -> listar(ctx, o.getString("para"), o.getString("ruta"))
            "fd_en" -> ctx.contentResolver.openFileDescriptor(
                buscar(ctx, o.getString("para"), o.getString("ruta")) ?: throw IllegalStateException("Ese archivo ya no está"),
                o.getString("modo"),
            )!!.detachFd()
            "escribible" -> carpeta(ctx, o.getString("para")).let { u -> u != null && ctx.contentResolver.persistedUriPermissions.any { it.uri == u && it.isWritePermission } }
            "junto" -> junto(ctx, Uri.parse(o.getString("uri")), o.getString("nombre"), o.getString("parcial"), o.getLong("bytes"))
            "fd_escribir" -> ctx.contentResolver.openFileDescriptor(Uri.parse(o.getString("uri")), "wt")!!.detachFd()
            "renombrar" -> (DocumentsContract.renameDocument(ctx.contentResolver, Uri.parse(o.getString("uri")), o.getString("nombre"))?.toString() ?: o.getString("uri"))
            "crear" -> crear(ctx, o.getString("para"), o.getString("ruta"), o.getLong("bytes"))
            "uri" -> buscar(ctx, o.getString("para"), o.getString("ruta"))?.toString()
            "info" -> info(ctx, Uri.parse(o.getString("uri")))
            "fijar" -> try {
                ctx.contentResolver.takePersistableUriPermission(Uri.parse(o.getString("uri")), Intent.FLAG_GRANT_READ_URI_PERMISSION)
                true
            } catch (e: SecurityException) { false }
            "borrar_uri" -> DocumentsContract.deleteDocument(ctx.contentResolver, Uri.parse(o.getString("uri")))
            "telefono" -> telefono(ctx)
            "jugando" -> (ctx.getSystemService(Context.ACTIVITY_SERVICE) as android.app.ActivityManager).appTasks.any {
                try { it.taskInfo!!.let { t -> t.numActivities > 0 && t.baseActivity?.className?.endsWith("RexPs1") == true } } catch (e: Exception) { false }
            }
            "salida" -> salida(ctx, o.getInt("pid"))
            "liberar" -> liberar(ctx)
            "instalado" -> paquete(ctx, o.getJSONArray("apps")) != null
            "lanzar" -> paquete(ctx, o.getJSONArray("apps"))?.let {
                ctx.startActivity(ctx.packageManager.getLaunchIntentForPackage(it)!!.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
                true
            } ?: false
            "cerrar" -> cerrar(ctx)
            "apartar" -> apartar(ctx)
            else -> throw IllegalArgumentException("Orden desconocida")
        }
        JSONObject().put("r", r ?: JSONObject.NULL).toString()
    } catch (e: Throwable) {
        // Lo que REX escribió ya va en español; lo de Android se traduce en capa.rs (`en_claro`).
        if (e is IllegalStateException || e is IllegalArgumentException) JSONObject().put("error", e.message ?: e.javaClass.simpleName).toString()
        else JSONObject().put("error", e.toString()).put("crudo", true).toString()
    }

    private fun carpeta(ctx: Context, para: String): Uri? =
        ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(para, null)?.let { Uri.parse(it) }

    private fun elegir(ctx: Context, para: String): Boolean {
        eligiendo = true
        archivo = ""
        ctx.startActivity(Intent(ctx, RexElegir::class.java).putExtra("para", para).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        return true
    }

    private fun estado(ctx: Context): JSONObject {
        val r = JSONObject().put("eligiendo", eligiendo).put("archivo", archivo)
        for (p in listOf("juegos", "psp", "ps2")) {
            val u = carpeta(ctx, p)
            // Si se borró el permiso (o la tarjeta SD), se vuelve a pedir.
            val vale = u != null && ctx.contentResolver.persistedUriPermissions.any { it.uri == u }
            r.put(p, if (vale) DocumentsContract.getTreeDocumentId(u).substringAfterLast(':').substringAfterLast('/').ifEmpty { "Memoria" } else "")
        }
        return r
    }

    private class Doc(val id: String, val nombre: String, val carpeta: Boolean, val bytes: Long, val fecha: Long)

    private fun hijos(ctx: Context, arbol: Uri, id: String): List<Doc> {
        val r = ArrayList<Doc>()
        val u = DocumentsContract.buildChildDocumentsUriUsingTree(arbol, id)
        ctx.contentResolver.query(u, arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED), null, null, null)?.use { c ->
            while (c.moveToNext()) r.add(Doc(c.getString(0), c.getString(1) ?: "", c.getString(2) == Document.MIME_TYPE_DIR, c.getLong(3), c.getLong(4)))
        }
        return r
    }

    /** Juegos de la carpeta elegida, hasta 4 niveles y 3000 archivos. */
    private fun archivos(ctx: Context): JSONArray {
        val arbol = carpeta(ctx, "juegos") ?: throw IllegalStateException("Elige primero tu carpeta de juegos")
        val r = JSONArray()
        val pila = ArrayList<Pair<String, Int>>()
        pila.add(DocumentsContract.getTreeDocumentId(arbol) to 1)
        var carpetas = 0
        while (pila.isNotEmpty() && r.length() < 3000 && carpetas++ < 500) {
            val (id, nivel) = pila.removeAt(pila.size - 1)
            for (d in hijos(ctx, arbol, id)) {
                if (d.carpeta) {
                    // Los .bin de dentro de un juego de PS3 en carpeta no son juegos sueltos.
                    if (nivel < 4 && !d.nombre.equals("PS3_GAME", true)) pila.add(d.id to nivel + 1)
                } else if (JUEGOS.matches(d.nombre)) {
                    r.put(JSONObject().put("nombre", d.nombre).put("bytes", d.bytes).put("carpeta", id)
                        .put("uri", DocumentsContract.buildDocumentUriUsingTree(arbol, d.id).toString()))
                }
            }
        }
        return r
    }

    private fun abrir(ctx: Context, dada: Uri, apps: JSONArray): Boolean {
        // Un juego de la carpeta de REX: otra app solo lo puede leer por el FileProvider.
        val uri = if (dada.scheme != "file") dada else
            androidx.core.content.FileProvider.getUriForFile(ctx, ctx.packageName + ".fileprovider", java.io.File(dada.path!!))
        for (i in 0 until apps.length()) {
            val paquete = apps.getJSONArray(i).getString(0)
            if (ctx.packageManager.getLaunchIntentForPackage(paquete) == null) continue
            val intento = Intent(Intent.ACTION_VIEW)
                .setDataAndType(uri, "application/octet-stream")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            intento.clipData = ClipData.newRawUri("juego", uri)
            try {
                ctx.startActivity(Intent(intento).setClassName(paquete, apps.getJSONArray(i).getString(1)))
            } catch (e: Exception) {
                ctx.startActivity(Intent(intento).setPackage(paquete))
            }
            return true
        }
        return false
    }

    /** Documento `ruta` («PSP/SYSTEM/x.ini») dentro de la carpeta elegida. */
    private fun buscar(ctx: Context, para: String, ruta: String): Uri? {
        val arbol = carpeta(ctx, para) ?: throw IllegalStateException("Falta elegir la carpeta del emulador")
        var id = DocumentsContract.getTreeDocumentId(arbol)
        for (p in ruta.split('/')) id = hijos(ctx, arbol, id).firstOrNull { it.nombre.equals(p, true) }?.id ?: return null
        return DocumentsContract.buildDocumentUriUsingTree(arbol, id)
    }

    /** Lo que hay en `ruta` («» = la carpeta elegida); null si no existe. */
    private fun listar(ctx: Context, para: String, ruta: String): JSONArray? {
        val arbol = carpeta(ctx, para) ?: throw IllegalStateException("Falta elegir la carpeta del emulador")
        val doc = if (ruta.isEmpty()) DocumentsContract.getTreeDocumentId(arbol) else DocumentsContract.getDocumentId(buscar(ctx, para, ruta) ?: return null)
        val r = JSONArray()
        for (d in hijos(ctx, arbol, doc)) r.put(JSONObject().put("nombre", d.nombre).put("carpeta", d.carpeta).put("bytes", d.bytes).put("fecha", d.fecha / 1000))
        return r
    }

    private fun info(ctx: Context, uri: Uri): JSONObject {
        val r = JSONObject()
        ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
            if (c.moveToFirst()) { r.put("nombre", c.getString(0)); if (!c.isNull(1)) r.put("bytes", c.getLong(1)) }
        }
        return r
    }

    /** Archivo nuevo `parcial` al lado del juego `uri`, que luego se llamará `nombre`. null si no está en la carpeta elegida. */
    private fun junto(ctx: Context, uri: Uri, nombre: String, parcial: String, faltan: Long): String? {
        val arbol = carpeta(ctx, "juegos") ?: return null
        val pila = ArrayList<Pair<String, Int>>()
        pila.add(DocumentsContract.getTreeDocumentId(arbol) to 1)
        var carpetas = 0
        while (pila.isNotEmpty() && carpetas++ < 500) {
            val (id, nivel) = pila.removeAt(pila.size - 1)
            val todos = hijos(ctx, arbol, id)
            for (d in todos) if (d.carpeta && nivel < 4) pila.add(d.id to nivel + 1)
            if (todos.none { !it.carpeta && DocumentsContract.buildDocumentUriUsingTree(arbol, it.id) == uri }) continue
            if (todos.any { it.nombre.equals(nombre, true) }) throw IllegalStateException("Ya hay un archivo llamado $nombre junto al juego")
            todos.firstOrNull { it.nombre.equals(parcial, true) }?.let { DocumentsContract.deleteDocument(ctx.contentResolver, DocumentsContract.buildDocumentUriUsingTree(arbol, it.id)) }
            val nuevo = DocumentsContract.createDocument(ctx.contentResolver, DocumentsContract.buildDocumentUriUsingTree(arbol, id), "application/octet-stream", parcial)!!
            val libre = ctx.contentResolver.openFileDescriptor(nuevo, "r")!!.use { p ->
                try { Os.fstatvfs(p.fileDescriptor).let { it.f_bavail * it.f_frsize } } catch (e: Exception) { Long.MAX_VALUE }
            }
            if (libre < faltan) {
                DocumentsContract.deleteDocument(ctx.contentResolver, nuevo)
                throw IllegalStateException("Faltan ${(faltan - libre) / 1048576 + 1} MB libres para hacer la copia. Libera espacio y prueba otra vez.")
            }
            return nuevo.toString()
        }
        return null
    }

    /** Crea carpetas y archivo, mira que quepa lo que falta y devuelve el descriptor para escribir. */
    private fun crear(ctx: Context, para: String, ruta: String, faltan: Long): Int {
        val arbol = carpeta(ctx, para) ?: throw IllegalStateException("Falta elegir la carpeta")
        var id = DocumentsContract.getTreeDocumentId(arbol)
        val partes = ruta.split('/')
        for ((i, p) in partes.withIndex()) {
            val ultimo = i == partes.size - 1
            val hay = hijos(ctx, arbol, id).firstOrNull { it.nombre.equals(p, true) }
            id = if (hay != null) hay.id else DocumentsContract.getDocumentId(
                DocumentsContract.createDocument(
                    ctx.contentResolver, DocumentsContract.buildDocumentUriUsingTree(arbol, id),
                    if (ultimo) "application/octet-stream" else Document.MIME_TYPE_DIR, p,
                )!!,
            )
        }
        val pfd = ctx.contentResolver.openFileDescriptor(DocumentsContract.buildDocumentUriUsingTree(arbol, id), "wt")!!
        val libre = try { Os.fstatvfs(pfd.fileDescriptor).let { it.f_bavail * it.f_frsize } } catch (e: Exception) { Long.MAX_VALUE }
        if (libre < faltan + 100L * 1024 * 1024) {
            pfd.close()
            throw IllegalStateException("Faltan ${(faltan + 100L * 1024 * 1024 - libre) / 1048576 + 1} MB libres para este juego. Libera espacio y prueba otra vez.")
        }
        return pfd.detachFd()
    }

    private fun leer(ctx: Context, para: String, ruta: String): String? {
        val u = buscar(ctx, para, ruta) ?: return null
        return ctx.contentResolver.openInputStream(u)!!.use { it.readBytes().toString(Charsets.UTF_8) }
    }

    private fun escribir(ctx: Context, para: String, ruta: String, texto: String): Boolean {
        val arbol = carpeta(ctx, para) ?: throw IllegalStateException("Falta elegir la carpeta del emulador")
        var id = DocumentsContract.getTreeDocumentId(arbol)
        val partes = ruta.split('/')
        for ((i, p) in partes.withIndex()) {
            val hay = hijos(ctx, arbol, id).firstOrNull { it.nombre.equals(p, true) }
            id = hay?.id ?: DocumentsContract.getDocumentId(
                DocumentsContract.createDocument(
                    ctx.contentResolver, DocumentsContract.buildDocumentUriUsingTree(arbol, id),
                    if (i < partes.size - 1) Document.MIME_TYPE_DIR else "application/octet-stream", p,
                )!!,
            )
        }
        // "wt" vacía el archivo antes de escribir.
        ctx.contentResolver.openOutputStream(DocumentsContract.buildDocumentUriUsingTree(arbol, id), "wt")!!
            .use { it.write(texto.toByteArray(Charsets.UTF_8)) }
        return true
    }

    /** Por qué terminó un proceso de REX, según Android (11 o más nuevo). */
    private fun salida(ctx: Context, pid: Int): JSONObject? {
        if (Build.VERSION.SDK_INT < 30) return null
        val s = (ctx.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager).getHistoricalProcessExitReasons(ctx.packageName, pid, 1).firstOrNull() ?: return null
        val motivo = when (s.reason) {
            android.app.ApplicationExitInfo.REASON_LOW_MEMORY -> "memoria"
            android.app.ApplicationExitInfo.REASON_ANR -> "trabado"
            android.app.ApplicationExitInfo.REASON_CRASH, android.app.ApplicationExitInfo.REASON_CRASH_NATIVE, android.app.ApplicationExitInfo.REASON_INITIALIZATION_FAILURE -> "falla"
            // Muchos celulares no dicen que fue por memoria: solo que se cerró a la fuerza.
            android.app.ApplicationExitInfo.REASON_SIGNALED -> if (s.status == 9) "memoria" else "falla"
            android.app.ApplicationExitInfo.REASON_USER_REQUESTED, android.app.ApplicationExitInfo.REASON_USER_STOPPED -> "persona"
            else -> "otro"
        }
        // El informe de Android trae los nombres de las funciones donde falló: con eso se puede arreglar.
        val donde = try {
            s.traceInputStream?.use { it.readBytes().take(400_000).toByteArray().toString(Charsets.ISO_8859_1) }?.let { t ->
                Regex("SIG[A-Z]{3,5}|_Z[\\w]{6,120}|[\\w.-]+\\.so").findAll(t).map { it.value }.distinct().take(12).joinToString(" · ")
            }.orEmpty()
        } catch (_: Exception) { "" }
        return JSONObject().put("motivo", motivo).put("detalle", listOf("Android: ${s.reason}/${s.status} ${s.description.orEmpty()}".trim(), donde).filter { it.isNotEmpty() }.joinToString("\n"))
    }

    private fun telefono(ctx: Context): JSONObject {
        val energia = ctx.getSystemService(Context.POWER_SERVICE) as PowerManager
        val memoria = ActivityManager.MemoryInfo()
        (ctx.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager).getMemoryInfo(memoria)
        return JSONObject()
            .put("bateria_ahorro", energia.isPowerSaveMode)
            .put("manual", Build.VERSION.SDK_INT >= 34)
            .put("libre_mb", memoria.availMem / 1048576)
            .put("caliente", Build.VERSION.SDK_INT >= 29 && energia.currentThermalStatus >= PowerManager.THERMAL_STATUS_MODERATE)
    }

    private fun paquete(ctx: Context, apps: JSONArray): String? =
        (0 until apps.length()).map { apps.getJSONArray(it).getString(0) }.firstOrNull { ctx.packageManager.getLaunchIntentForPackage(it) != null }

    /** Cierra lo que otras apps dejaron en segundo plano. Desde Android 14 el sistema ya no lo permite. */
    private fun liberar(ctx: Context): JSONObject {
        val am = ctx.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        fun libre(): Long {
            val m = ActivityManager.MemoryInfo()
            am.getMemoryInfo(m)
            return m.availMem / 1048576
        }
        val antes = libre()
        val manual = Build.VERSION.SDK_INT >= 34
        if (!manual) {
            val fuera = setOf(ctx.packageName, "org.ppsspp.ppsspp", "org.ppsspp.ppssppgold", "come.nanodata.armsx2", "com.armsx3.play", "com.cazu.rex.ps3")
            val lanzador = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
            ctx.packageManager.queryIntentActivities(lanzador, 0).map { it.activityInfo.packageName }.toSet()
                .filter { it !in fuera }.forEach { am.killBackgroundProcesses(it) }
            Thread.sleep(700)
        }
        return JSONObject().put("manual", manual).put("antes_mb", antes).put("despues_mb", libre())
    }

    /** Cierra el proceso de la página mientras el juego (:ps1) está a la vista. Si REX se ve o tiene un servicio andando, no. */
    private fun apartar(ctx: Context): Boolean {
        val yo = ActivityManager.RunningAppProcessInfo()
        ActivityManager.getMyMemoryState(yo)
        val juega = (ctx.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager).runningAppProcesses.orEmpty()
            .any { it.processName == ctx.packageName + ":ps1" && it.importance == ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND }
        if (!juega || yo.importance < ActivityManager.RunningAppProcessInfo.IMPORTANCE_SERVICE) return false
        android.util.Log.i("rex", "REX se aparta: la memoria queda para el juego")
        android.os.Process.killProcess(android.os.Process.myPid())
        return true
    }

    private fun cerrar(ctx: Context): Boolean {
        (ctx.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager).appTasks.forEach { it.finishAndRemoveTask() }
        return true
    }
}
