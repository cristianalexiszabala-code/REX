// Menú de trucos en vivo, el mismo para PS1 (dentro de RexPs1) y para PSP, PS2 y PS3 (RexCapaTrucos: una
// burbuja ⚡ encima del emulador). La búsqueda y los códigos están en Rust (ps1/src/vivo.rs). Firmado: CAZU
package com.cazu.rex.movil

import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.ContextWrapper
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.provider.Settings
import android.text.InputType
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.Executors
import kotlin.math.hypot
import kotlin.math.min
import kotlin.math.roundToInt

/* ---------------- piezas de los menús ---------------- */
internal const val FONDO = 0xF0150D24.toInt()
internal const val PANEL = 0xFF2B1D47.toInt()
internal const val ACENTO = 0xFF9B6DFF.toInt()
internal const val LETRA = 0xFFF3EEFE.toInt()
internal const val GRIS = 0xFFB9AED2.toInt()

internal fun Context.dp(n: Int) = (n * resources.displayMetrics.density).roundToInt()
internal fun Context.caja(c: Int, r: Int = 12, borde: Int = 0) = GradientDrawable().apply { setColor(c); cornerRadius = dp(r).toFloat(); if (borde != 0) setStroke(dp(2), borde) }
internal fun Context.letra(t: String, tam: Float = 14f, c: Int = LETRA, fuerte: Boolean = false) = TextView(this).apply {
    text = t; textSize = tam; setTextColor(c); if (fuerte) setTypeface(typeface, android.graphics.Typeface.BOLD); setPadding(0, dp(4), 0, dp(4)) }
internal fun Context.boton(t: String, primario: Boolean = false, f: () -> Unit) = Button(this).apply {
    text = t; isAllCaps = false; textSize = 14f; setTextColor(LETRA); background = caja(if (primario) ACENTO else PANEL); stateListAnimator = null
    minHeight = dp(46); setPadding(dp(14), dp(8), dp(14), dp(8)); setOnClickListener { f() }
    setOnFocusChangeListener { v, foco -> v.background = caja(if (primario) ACENTO else PANEL, 12, if (foco) LETRA else 0) } }
internal fun LinearLayout.mas(v: View, peso: Float = 0f): View {
    addView(v, LinearLayout.LayoutParams(if (orientation == LinearLayout.HORIZONTAL && peso > 0) 0 else if (orientation == LinearLayout.HORIZONTAL) -2 else -1, -2, peso).apply {
        if (orientation == LinearLayout.HORIZONTAL) marginEnd = context.dp(8) else bottomMargin = context.dp(8) })
    return v
}
internal fun Context.fila(vararg v: View) = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; v.forEach { mas(it, 1f) } }
internal fun Context.tarjeta(f: LinearLayout.() -> Unit) = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; background = caja(0xFF1F1433.toInt(), 14); setPadding(dp(14), dp(10), dp(14), dp(6)); f() }
internal fun Context.campo(pista: String, numero: Boolean = true) = EditText(this).apply {
    hint = pista; setTextColor(LETRA); setHintTextColor(GRIS); textSize = 16f; background = caja(0xFF120A1C.toInt(), 10); setPadding(dp(12), dp(10), dp(12), dp(10))
    inputType = if (numero) InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL else InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
    imeOptions = android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI }
internal fun Context.interruptor(t: String, puesto: Boolean, f: (Boolean) -> Unit) = Switch(this).apply { text = t; setTextColor(LETRA); textSize = 14f; isChecked = puesto; minHeight = dp(44); setOnCheckedChangeListener { _, si -> f(si) } }

/** Quien muestra el menú: la pantalla de PS1 o la burbuja. */
interface CasaTrucos {
    val cuerpo: LinearLayout
    val consola: String
    fun orden(que: String, datos: Any = JSONObject(), luego: ((String) -> Unit)? = null)
    fun avisar(t: String)
    fun cerrarMenu()
    fun verTrucos()
    fun enTrucos(): Boolean
}

class RexTrucos(base: Context, casa: CasaTrucos) : ContextWrapper(base), CasaTrucos by casa {
    /* ---------------- trucos en vivo ---------------- */
    private data class Receta(val icono: String, val nombre: String, val ayuda: String)
    private val recetas = listOf(
        Receta("❤️", "Vida infinita", "Escribe la vida que ves. Si solo hay una barra, toca «No veo el número»."),
        Receta("💰", "Dinero infinito", "Escribe el dinero que tienes ahora, sin puntos ni comas."),
        Receta("🔫", "Balas infinitas", "Escribe las balas que te quedan."),
        Receta("🔢", "Otro número", "Goles, tiempo, puntos, energía… cualquier número del juego."))
    private var receta: Receta? = null
    private val guiaCodigo = when (consola) {
        "psp" -> "CWCheat de PSP" to "_L 0x20123456 0x000003E7"
        "ps2" -> "RAW o PNACH de PS2" to "20123456 000003E7"
        "ps3" -> "de parche de RPCS3" to "be32 0x30012345 0x3E7"
        else -> "GameShark de PS1" to "800A1234 03E7"
    }
    private fun corto(v: Double) = if (v == Math.floor(v)) v.toLong().toString() else v.toString()
    private fun String.numero() = replace(',', '.').toDoubleOrNull()?.takeIf { it.isFinite() }
    private var ancho = 0   // 0 = automático

    private fun trucosDe(r: String): MutableList<JSONObject> { val a = JSONArray(r); return MutableList(a.length()) { a.getJSONObject(it) } }

    fun ver() {
        cuerpo.mas(letra("Trucos en vivo", 20f, fuerte = true))
        orden("resultados") { r -> if (enTrucos()) { if (JSONObject(r).getBoolean("empezada") && receta != null) verBusqueda(JSONObject(r)) else verInicioTrucos() } }
    }
    private fun verInicioTrucos() {
        cuerpo.mas(letra("¿Qué quieres cambiar?", 15f, GRIS))
        for (par in recetas.chunked(2)) cuerpo.mas(fila(*par.map { x -> boton("${x.icono} ${x.nombre}") { receta = x; antesDeTocar(); verBusqueda(null) } }.toTypedArray()))
        cuerpo.mas(fila(boton("👤 Cambiar un jugador o personaje") { antesDeTocar(); verFicha() }, boton("⌨ Escribir un código") { editarCodigo(null) }))
        cuerpo.mas(letra("Mis trucos de este juego", 15f, fuerte = true))
        orden("trucos") { r ->
            val l = trucosDe(r)
            if (l.isEmpty()) cuerpo.mas(letra("Aún no hay. Los que dejes fijos aparecen aquí con un interruptor.", 13f, GRIS))
            l.forEachIndexed { i, t -> cuerpo.mas(LinearLayout(this).apply {
                gravity = Gravity.CENTER_VERTICAL; background = caja(PANEL); setPadding(dp(14), dp(2), dp(6), dp(2))
                mas(interruptor(t.getString("nombre"), t.getBoolean("activo")) { si -> t.put("activo", si); orden("trucos_poner", JSONArray(l)) }, 1f)
                mas(boton("✎") { editarCodigo(i) })
                mas(boton("🗑") { l.removeAt(i); orden("trucos_poner", JSONArray(l)) { verTrucos() } })
            }) }
            orden("hay_antes") { q -> if (JSONObject(q).getBoolean("si")) cuerpo.mas(boton("↶ Volver a como estaba antes de los trucos") { orden("volver_antes") { cerrarMenu() } }) }
        }
    }
    /** Antes de buscar se guarda el momento, por si un truco daña algo. */
    private fun antesDeTocar() = orden("antes")

    private fun verBusqueda(r: JSONObject?) {
        val x = receta ?: return
        cuerpo.removeAllViews()
        cuerpo.mas(letra("${x.icono} ${x.nombre}", 20f, fuerte = true))
        val empezada = r != null && r.getBoolean("empezada")
        val n = r?.optInt("cuantos") ?: 0
        if (!empezada) {
            cuerpo.mas(letra("Paso 1. " + x.ayuda, 14f))
            val v = campo("Número que ves ahora")
            cuerpo.mas(v)
            cuerpo.mas(boton("🔍 Buscar", true) { v.text.toString().numero()?.let { buscar("igual", it) } ?: avisar("Escribe un número") })
            cuerpo.mas(boton("No veo el número (es una barra)") { buscar("cambio", 0.0) })
            cuerpo.mas(letra("Cómo guarda el juego el número. Deja «Automático»; si no aparece, prueba con otro.", 13f, GRIS))
            for (g in listOf(0 to "Automático", 5 to "Con decimales", 1 to "Hasta 255", 2 to "Hasta 65.535", 4 to "Más grande").chunked(3))
                cuerpo.mas(fila(*g.map { (a, t) -> boton((if (ancho == a) "● " else "") + t) { ancho = a; verBusqueda(null) } }.toTypedArray()))
        } else if (n == 0) {
            cuerpo.mas(letra("No quedó ninguno. A veces el juego guarda el número con otro tamaño o de otra forma.", 14f))
            cuerpo.mas(boton("Empezar otra vez", true) { otra() })
        } else {
            if (n > 8) {
                cuerpo.mas(letra("Paso 2. Hay $n sitios posibles. Vuelve al juego, haz que cambie (que te peguen, gasta, dispara) y regresa aquí.", 14f))
                cuerpo.mas(boton("▶ Volver al juego", true) { cerrarMenu() })
                val v = campo("Número nuevo")
                cuerpo.mas(v)
                cuerpo.mas(boton("🔍 Buscar el nuevo") { v.text.toString().numero()?.let { buscar("igual", it) } ?: avisar("Escribe el número nuevo") })
                cuerpo.mas(letra("¿No ves el número? Di qué pasó desde la última vez:", 13f, GRIS))
                cuerpo.mas(fila(boton("⬆ Subió") { buscar("subio", 0.0) }, boton("⬇ Bajó") { buscar("bajo", 0.0) }, boton("＝ Sigue igual") { buscar("igualito", 0.0) }))
            } else cuerpo.mas(letra("¡Lo encontré! ${if (n == 1) "Es este:" else "Es uno de estos $n. Prueba cambiando uno por uno:"}", 14f))
            if (n <= 30) {
                val l = r!!.getJSONArray("lista")
                for (i in 0 until l.length()) {
                    val d = l.getJSONArray(i).getLong(0); val ahora = l.getJSONArray(i).getDouble(1); val a = l.getJSONArray(i).getInt(2)
                    val v = campo("Nuevo").apply { setText(corto(ahora)) }
                    val valor = { v.text.toString().numero() ?: ahora }
                    cuerpo.mas(LinearLayout(this).apply {
                        gravity = Gravity.CENTER_VERTICAL
                        mas(v, 1f)
                        mas(boton("Cambiar") { poner(d, a, valor()) { avisar("Listo. Vuelve al juego y mira.") } })
                        mas(boton("♾ Dejar fijo", true) { fijar(x.nombre, d, a, valor()) })
                    })
                }
            }
            cuerpo.mas(boton("Empezar otra vez") { otra() })
        }
        cuerpo.mas(boton("← Trucos") { receta = null; orden("buscar_nuevo") { verTrucos() } })
    }
    private fun otra() = orden("buscar_nuevo") { verBusqueda(null) }
    private fun buscar(pide: String, v: Double) {
        if (v > 4294967295.0 || (ancho in 1..2 && v >= 1 shl (8 * ancho))) return avisar("Ese número es muy grande: elige un tamaño mayor")
        avisar("Buscando…")
        orden("buscar", JSONObject().put("pide", pide).put("valor", v).put("ancho", ancho)) { orden("resultados") { verBusqueda(JSONObject(it)) } }
    }
    private fun poner(d: Long, a: Int, v: Double, luego: () -> Unit) = orden("poner", JSONObject().put("d", d).put("ancho", a).put("valor", v)) { luego() }
    /** Escribe el valor en cada cuadro y lo deja en «Mis trucos». */
    private fun fijar(nombre: String, d: Long, a: Int, v: Double) = orden("codigo", JSONObject().put("d", d).put("ancho", a).put("valor", v)) { c ->
        poner(d, a, v) { sumar(nombre, JSONObject(c).getString("codigo")) { receta = null; orden("buscar_nuevo") { verTrucos() }; avisar("✓ «$nombre» encendido") } }
    }
    private fun sumar(nombre: String, codigo: String, luego: () -> Unit) = orden("trucos") { r ->
        val l = trucosDe(r); val nombres = l.map { it.getString("nombre") }
        var n = nombre; var i = 2
        while (n in nombres) n = "$nombre ${i++}"
        l.add(JSONObject().put("nombre", n).put("codigo", codigo).put("activo", true))
        orden("trucos_poner", JSONArray(l)) { luego() }
    }

    /** Estadísticas seguidas de un jugador: se escriben como se ven y REX busca dónde están juntas. */
    private fun verFicha() {
        cuerpo.removeAllViews()
        cuerpo.mas(letra("👤 Cambiar un jugador o personaje", 20f, fuerte = true))
        cuerpo.mas(letra("Abre en el juego la pantalla con sus estadísticas. Escribe aquí 4 o más números seguidos, en el mismo orden y con espacios. Ejemplo: 78 82 65 90", 14f))
        val v = campo("78 82 65 90", false)
        cuerpo.mas(v)
        val sitio = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        cuerpo.mas(boton("🔍 Buscar la ficha", true) {
            val n = v.text.toString().split(Regex("[^0-9]+")).filter { it.isNotEmpty() }.mapNotNull { it.toLongOrNull() }
            orden("ficha", JSONObject().put("valores", JSONArray(n))) { r ->
                val l = JSONArray(r); sitio.removeAllViews()
                if (l.length() == 0) sitio.mas(letra("No aparecen juntos. Este juego puede guardarlos en otro orden o comprimidos; prueba con otros números o cámbialos con el editor de jugadores del propio juego.", 14f, GRIS))
                for (i in 0 until l.length()) {
                    val d = l.getJSONArray(i).getLong(0); val paso = l.getJSONArray(i).getLong(1); val a = l.getJSONArray(i).getInt(2)
                    sitio.mas(tarjeta {
                        mas(letra(if (l.length() == 1) "La encontré" else "Ficha ${i + 1} de ${l.length()}", 15f, fuerte = true))
                        val campos = n.map { x -> campo("").apply { setText(x.toString()) } }
                        campos.chunked(4).forEach { mas(fila(*it.toTypedArray())) }
                        fun todos(f: (Long, Long) -> Unit) = campos.forEachIndexed { k, c -> c.text.toString().toLongOrNull()?.let { x -> if (x != n[k]) f(d + k * paso, x) } }
                        mas(fila(boton("Cambiar") { todos { dd, x -> poner(dd, a, x.toDouble()) {} }; avisar("Listo. Sal y entra a la pantalla del jugador para verlo.") }, boton("♾ Dejar fijo", true) {
                            val c = ArrayList<String>(); var faltan = 0
                            todos { _, _ -> faltan++ }
                            if (faltan == 0) avisar("Cambia primero algún número")
                            todos { dd, x -> orden("codigo", JSONObject().put("d", dd).put("ancho", a).put("valor", x)) { q ->
                                c.add(JSONObject(q).getString("codigo")); if (c.size == faltan) sumar("Jugador cambiado", c.joinToString("\n")) { verTrucos() }
                            } }
                        }))
                    })
                }
            }
        })
        cuerpo.mas(sitio)
        cuerpo.mas(boton("← Trucos") { verTrucos() })
    }
    private fun editarCodigo(cual: Int?) = orden("trucos") { r ->
        val l = trucosDe(r); val t = cual?.let { l.getOrNull(it) }
        cuerpo.removeAllViews()
        cuerpo.mas(letra(if (t == null) "⌨ Código nuevo" else "✎ Editar truco", 20f, fuerte = true))
        cuerpo.mas(letra("Sirven los códigos ${guiaCodigo.first}, uno por renglón. Deben ser de la misma versión de tu juego (América, Europa o Japón).", 13f, GRIS))
        val nombre = campo("Nombre del truco", false).apply { setText(t?.getString("nombre") ?: "") }
        val codigo = campo(guiaCodigo.second, false).apply { setText(t?.getString("codigo") ?: ""); inputType = inputType or InputType.TYPE_TEXT_FLAG_MULTI_LINE; minLines = 3; gravity = Gravity.TOP }
        cuerpo.mas(nombre); cuerpo.mas(codigo)
        cuerpo.mas(boton("Guardar", true) {
            val x = (t ?: JSONObject().put("activo", true).also { l.add(it) }).put("nombre", nombre.text.toString().trim().ifEmpty { "Truco" }).put("codigo", codigo.text.toString())
            // Si el código está mal, REX lo dice y no se guarda.
            orden("trucos_poner", JSONArray(l)) { verTrucos() }
            if (t == null) l.remove(x)
        })
        cuerpo.mas(boton("← Trucos") { verTrucos() })
    }
}

object VivoNativo {
    init { System.loadLibrary("rex_movil_lib") }
    @JvmStatic external fun orden(que: String, datos: String): String
}

/** Burbuja ⚡ encima de PPSSPP, ARMSX2 o «REX PS3». Rust habla con el emulador; aquí solo se dibuja. */
class RexCapaTrucos : Service(), CasaTrucos {
    companion object { const val CERRAR = "com.cazu.rex.TRUCOS_CERRAR"; private const val CANAL = "rex-trucos" }

    override lateinit var cuerpo: LinearLayout
    override var consola = "ps2"
    private var datos = JSONObject()
    private var titulo = ""
    private var hoja = "trucos"
    private var menu: View? = null
    private var burbuja: View? = null
    private var trucos: RexTrucos? = null
    private lateinit var wm: WindowManager
    private val ui = Handler(Looper.getMainLooper())
    private val obrero = Executors.newSingleThreadExecutor()
    private val pref by lazy { getSharedPreferences("trucos", Context.MODE_PRIVATE) }

    override fun onBind(i: Intent?): IBinder? = null
    override fun avisar(t: String) { ui.post { Toast.makeText(this, t, Toast.LENGTH_LONG).show() } }

    override fun orden(que: String, datos: Any, luego: ((String) -> Unit)?) {
        obrero.execute {
            val r = VivoNativo.orden(que, datos.toString())
            val error = if (r.startsWith("{")) JSONObject(r).optString("error") else ""
            ui.post {
                if (menu == null && que != "conectar") return@post
                if (error.isEmpty()) luego?.invoke(r) else if (error == "SIN_JUEGO") { titulo = ""; ver("trucos") } else avisar(error)
            }
        }
    }

    override fun onStartCommand(i: Intent?, flags: Int, startId: Int): Int {
        if (i == null || i.action == CERRAR) { cerrarTodo(); return START_NOT_STICKY }
        primerPlano()
        if (!Settings.canDrawOverlays(this)) { avisar("Falta el permiso «Mostrar sobre otras apps» para REX"); cerrarTodo(); return START_NOT_STICKY }
        wm = getSystemService(WINDOW_SERVICE) as WindowManager
        cerrarMenu()
        datos = JSONObject(i.getStringExtra("pedido") ?: "{}")
        consola = datos.optString("consola", "ps2")
        titulo = ""; trucos = null
        if (burbuja == null) ponerBurbuja()
        return START_NOT_STICKY
    }

    private fun primerPlano() {
        val nm = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= 26) nm.createNotificationChannel(NotificationChannel(CANAL, "Trucos en vivo", NotificationManager.IMPORTANCE_LOW))
        val cerrar = PendingIntent.getService(this, 2, Intent(this, RexCapaTrucos::class.java).setAction(CERRAR), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        @Suppress("DEPRECATION")
        val b = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CANAL) else Notification.Builder(this)
        val n = b.setSmallIcon(applicationInfo.icon).setContentTitle("Trucos de REX").setContentText("Toca la burbuja ⚡ encima del juego.").setOngoing(true)
            .addAction(Notification.Action.Builder(null, "Quitar la burbuja", cerrar).build()).build()
        if (Build.VERSION.SDK_INT >= 34) startForeground(8, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE) else startForeground(8, n)
    }
    private fun tipo() = if (Build.VERSION.SDK_INT >= 26) WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY else @Suppress("DEPRECATION") WindowManager.LayoutParams.TYPE_PHONE

    @SuppressLint("ClickableViewAccessibility")
    private fun ponerBurbuja() {
        val b = TextView(this).apply {
            text = "⚡"; textSize = 19f; gravity = Gravity.CENTER; alpha = 0.7f; contentDescription = "Trucos de REX"
            background = GradientDrawable().apply { shape = GradientDrawable.OVAL; colors = intArrayOf(ACENTO, 0xFF22D3EE.toInt()); setStroke(dp(2), LETRA) }
        }
        val p = WindowManager.LayoutParams(dp(46), dp(46), tipo(), WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN, PixelFormat.TRANSLUCENT).apply {
            gravity = Gravity.TOP or Gravity.START; x = pref.getInt("x", dp(8)); y = pref.getInt("y", dp(70)) }
        var ox = 0f; var oy = 0f; var sx = 0; var sy = 0; var movio = false
        b.setOnTouchListener { _, e ->
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> { ox = e.rawX; oy = e.rawY; sx = p.x; sy = p.y; movio = false }
                MotionEvent.ACTION_MOVE -> {
                    if (hypot(e.rawX - ox, e.rawY - oy) > dp(10)) movio = true
                    if (movio) { p.x = sx + (e.rawX - ox).toInt(); p.y = sy + (e.rawY - oy).toInt(); wm.updateViewLayout(b, p) }
                }
                MotionEvent.ACTION_UP -> if (movio) pref.edit().putInt("x", p.x).putInt("y", p.y).apply() else if (menu == null) abrirMenu() else cerrarMenu()
            }
            true
        }
        wm.addView(b, p); burbuja = b
    }

    private fun abrirMenu() {
        val fondo = object : FrameLayout(this) {
            override fun dispatchKeyEvent(e: KeyEvent): Boolean {
                if (e.keyCode == KeyEvent.KEYCODE_BACK) { if (e.action == KeyEvent.ACTION_UP) cerrarMenu(); return true }
                return super.dispatchKeyEvent(e)
            }
        }.apply { setBackgroundColor(0x99000000.toInt()); setOnClickListener { cerrarMenu() } }
        val panel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; background = caja(FONDO, 18); isClickable = true; setPadding(dp(14), dp(10), dp(14), dp(4)) }
        val arriba = mutableListOf<View>(boton("▶ Seguir", true) { cerrarMenu() }, boton("⚡ Trucos") { ver("trucos") })
        if (consola == "ps2") arriba.add(boton("🚀 Rendimiento") { ver("ajustes") })
        panel.mas(fila(*arriba.toTypedArray()))
        cuerpo = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        panel.addView(ScrollView(this).apply { addView(cuerpo) }, LinearLayout.LayoutParams(-1, 0, 1f))
        val m = resources.displayMetrics
        fondo.addView(panel, FrameLayout.LayoutParams(min(dp(640), m.widthPixels - dp(24)), -1, Gravity.CENTER).apply { topMargin = dp(10); bottomMargin = dp(10) })
        // Con foco, para que salga el teclado en las casillas.
        val p = WindowManager.LayoutParams(-1, -1, tipo(), WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN, PixelFormat.TRANSLUCENT)
        p.softInputMode = WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE
        wm.addView(fondo, p)
        menu = fondo
        ver("trucos")
    }
    override fun cerrarMenu() { menu?.let { try { wm.removeView(it) } catch (_: Exception) {} }; menu = null }
    override fun verTrucos() = ver("trucos")
    override fun enTrucos() = menu != null && hoja == "trucos"

    private fun ver(id: String) {
        if (menu == null) return
        hoja = id
        cuerpo.removeAllViews()
        (cuerpo.parent as? ScrollView)?.scrollTo(0, 0)
        if (titulo.isEmpty()) return conectar()
        if (id == "ajustes") return verAjustes()
        cuerpo.mas(letra("$titulo · El juego sigue corriendo: ponlo en pausa antes de abrir este menú.", 12f, GRIS))
        (trucos ?: RexTrucos(this, this).also { trucos = it }).ver()
    }

    private fun conectar() {
        cuerpo.mas(letra("Entrando al juego…", 16f, fuerte = true))
        obrero.execute {
            val r = JSONObject(VivoNativo.orden("conectar", datos.put("datos", filesDir.parentFile!!.absolutePath + "/vivo").toString()))
            ui.post {
                if (menu == null) return@post
                val error = r.optString("error")
                if (error.isEmpty()) { titulo = r.getString("titulo"); if (r.optString("aviso").isNotEmpty()) avisar(r.getString("aviso")); return@post ver(hoja) }
                cuerpo.removeAllViews()
                cuerpo.mas(letra("Todavía no puedo entrar al juego", 18f, fuerte = true))
                cuerpo.mas(letra(error, 14f))
                cuerpo.mas(letra(when (consola) {
                    "psp" -> "Una sola vez, en PPSSPP: Ajustes › Herramientas › Herramientas de desarrollo › Permitir depurador remoto. Luego vuelve al juego y toca otra vez ⚡."
                    "ps2" -> "Una sola vez, en ARMSX2: Ajustes › PINE (control remoto) › Activar PINE. Cierra el juego, ábrelo otra vez y toca ⚡."
                    else -> "Los trucos en vivo de PS3 funcionan con «REX PS3». Ábrelo ahí, espera a que el juego empiece y toca ⚡."
                }, 13f, GRIS))
                cuerpo.mas(boton("🔄 Probar otra vez", true) { ver(hoja) })
                cuerpo.mas(boton("Quitar la burbuja") { cerrarTodo() })
            }
        }
    }

    /** PS2: los ajustes del emulador, con el juego abierto. */
    private fun verAjustes() {
        cuerpo.mas(letra("Rendimiento y gráficos", 20f, fuerte = true))
        cuerpo.mas(letra("Se cambian al momento. Los que dicen «al reabrir» se notan cuando vuelvas a abrir el juego.", 13f, GRIS))
        orden("opciones") { r ->
            val l = JSONArray(r)
            for (i in 0 until l.length()) {
                val o = l.getJSONObject(i); val vs = o.getJSONArray("valores")
                cuerpo.mas(tarjeta {
                    mas(letra(o.getString("nombre"), 15f, fuerte = true)); mas(letra(o.getString("explica"), 13f, GRIS))
                    (0 until vs.length()).map { vs.getJSONObject(it) }.chunked(4).forEach { g -> mas(this@RexCapaTrucos.fila(*g.map { x ->
                        this@RexCapaTrucos.boton(x.getString("t"), x.getString("v") == o.optString("hoy")) {
                            orden("opcion", JSONObject().put("id", o.getString("id")).put("valor", x.getString("v"))) { q ->
                                JSONObject(q).optString("aviso").let { if (it.isNotEmpty()) avisar(it) }
                                ver("ajustes")
                            }
                        } }.toTypedArray())) }
                })
            }
        }
    }

    private fun cerrarTodo() {
        obrero.execute { VivoNativo.orden("soltar", "{}") }
        cerrarMenu()
        burbuja?.let { try { wm.removeView(it) } catch (_: Exception) {} }; burbuja = null
        stopForeground(STOP_FOREGROUND_REMOVE); stopSelf()
    }
    override fun onDestroy() {
        cerrarMenu(); burbuja?.let { try { wm.removeView(it) } catch (_: Exception) {} }
        obrero.shutdown()
        super.onDestroy()
    }
}
