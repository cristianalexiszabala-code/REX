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
internal fun Context.interruptor(t: String, puesto: Boolean, f: (Boolean) -> Unit) = Switch(this).apply { text = t; setTextColor(LETRA); textSize = 14f; isChecked = puesto; trackTintList = android.content.res.ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(ACENTO, 0xFF5B4E78.toInt())); minHeight = dp(44); setOnCheckedChangeListener { _, si -> f(si) } }

/** «Screen (21:9) UltraWide» → 2,33. null si no es un código de pantalla larga como la de un celular. */
internal fun proporcion(nombre: String) = Regex("""\bScreen \(?(\d+(?:\.\d+)?):9\b""").find(nombre)?.let { it.groupValues[1].toFloat() / 9 }?.takeIf { it in 1.95f..2.6f }

/** Quien muestra el menú: la pantalla de PS1 o la burbuja. */
interface CasaTrucos {
    val cuerpo: LinearLayout
    val consola: String
    fun orden(que: String, datos: Any = JSONObject(), luego: ((String) -> Unit)? = null)
    fun avisar(t: String)
    fun cerrarMenu()
    fun verTrucos()
    fun enTrucos(): Boolean
    /** Lo que hace falta para buscar la lista de este juego: consola, carpeta y, en PS1, serie. */
    fun ficha(): JSONObject
}

/** Lo que Android deja saber del celular sin permisos especiales. null = no se puede leer en este celular; nunca se inventa. */
class Celular(private val ctx: Context) {
    private fun num(ruta: String): Long? = try { java.io.File(ruta).readText().trim().split(Regex("\\D+")).first { it.isNotEmpty() }.toLong() } catch (_: Exception) { null }
    private fun bateria() = ctx.registerReceiver(null, android.content.IntentFilter(Intent.ACTION_BATTERY_CHANGED))
    fun temperatura(): Double? = bateria()?.getIntExtra(android.os.BatteryManager.EXTRA_TEMPERATURE, 0)?.takeIf { it > 0 }?.let { it / 10.0 }
    fun carga(): String? = bateria()?.let {
        val n = it.getIntExtra(android.os.BatteryManager.EXTRA_LEVEL, -1) * 100 / it.getIntExtra(android.os.BatteryManager.EXTRA_SCALE, 100).coerceAtLeast(1)
        if (n < 0) null else "$n %" + if (it.getIntExtra(android.os.BatteryManager.EXTRA_PLUGGED, 0) != 0) ", cargando" else "" }
    /** 0 normal … 6 se va a apagar. */
    fun calor(): Int? = if (Build.VERSION.SDK_INT >= 29) (ctx.getSystemService(Context.POWER_SERVICE) as android.os.PowerManager).currentThermalStatus else null
    /** Velocidad del núcleo que más corre y la más alta del celular, en GHz. */
    fun cpu(): Pair<Double, Double>? {
        val n = (0 until Runtime.getRuntime().availableProcessors()).map { "/sys/devices/system/cpu/cpu$it/cpufreq" }
        val hoy = n.mapNotNull { num("$it/scaling_cur_freq") }.maxOrNull()?.takeIf { it > 0 } ?: return null
        val tope = n.mapNotNull { num("$it/cpuinfo_max_freq") }.maxOrNull() ?: return null
        // Algunos celulares contestan 0 o un número sin sentido: mejor «no disponible».
        return if (hoy < 50_000) null else hoy / 1e6 to tope / 1e6
    }
    /** Porcentaje de uso. Casi todos los Android nuevos lo esconden. */
    fun gpu(): Long? = (num("/sys/class/kgsl/kgsl-3d0/gpu_busy_percentage") ?: num("/sys/class/misc/mali0/device/utilization") ?: num("/sys/kernel/gpu/gpu_busy"))?.takeIf { it in 0..100 }
    /** RAM libre y total, en GB. */
    fun ram(): Pair<Double, Double> { val m = android.app.ActivityManager.MemoryInfo(); (ctx.getSystemService(Context.ACTIVITY_SERVICE) as android.app.ActivityManager).getMemoryInfo(m); return m.availMem / 1073741824.0 to m.totalMem / 1073741824.0 }
}
internal fun Double.uno() = String.format(java.util.Locale("es"), "%.1f", this)

/** El contador pequeño encima del juego. `fps` se llama fuera del hilo de la pantalla. */
@SuppressLint("ViewConstructor")
class Contador(ctx: Context, private val fps: () -> String?) : TextView(ctx) {
    companion object {
        private fun pref(c: Context) = c.getSharedPreferences("contador", Context.MODE_PRIVATE)
        /** De fábrica va corto, para no tapar el juego. */
        fun completo(c: Context) = pref(c).getBoolean("completo", false)
        fun completo(c: Context, si: Boolean) = pref(c).edit().putBoolean("completo", si).apply()
    }
    private val cel = Celular(ctx)
    private val hilo = Executors.newSingleThreadScheduledExecutor()
    init {
        textSize = 10f; setTextColor(LETRA); setPadding(ctx.dp(5), ctx.dp(1), ctx.dp(5), ctx.dp(1)); background = ctx.caja(0x99120A1C.toInt(), 8); isClickable = false
        hilo.scheduleWithFixedDelay({ try { val t = linea(); post { text = t } } catch (_: Exception) {} }, 0, 1, java.util.concurrent.TimeUnit.SECONDS)
    }
    private fun linea() = if (!completo(context)) listOfNotNull(fps()?.let { "$it FPS" }, cel.temperatura()?.let { "${it.roundToInt()}°" }).joinToString(" · ") else listOfNotNull(fps()?.let { "$it FPS" }, cel.temperatura()?.let { "🌡 ${it.uno()} °C" }, cel.cpu()?.let { "CPU ${it.first.uno()} GHz" }, cel.gpu()?.let { "GPU $it %" }, "RAM libre ${cel.ram().first.uno()} GB").joinToString("  ·  ")
    fun parar() { hilo.shutdownNow() }

    /** Se arrastra con el dedo y se queda ahí para la próxima vez. El sitio se guarda como parte de la pantalla. */
    private var dedo: FloatArray? = null
    private fun acomodar(x: Float, y: Float) {
        val p = parent as? android.view.View ?: return
        val m = context.dp(4).toFloat()
        this.x = x.coerceIn(m, maxOf(m, p.width - width - m)); this.y = y.coerceIn(m, maxOf(m, p.height - height - m))
    }
    @android.annotation.SuppressLint("ClickableViewAccessibility")
    fun movible() {
        // De fábrica, arriba entre ⚡ y R1: en la esquina tapaba L1. Quien lo dejó en la esquina vieja también pasa aquí.
        pref(context).let { if (it.getFloat("x", 1f) < .05f && it.getFloat("y", 1f) < .08f) it.edit().remove("x").remove("y").apply() }
        addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ ->
            val p = parent as? android.view.View
            if (dedo == null && p != null) acomodar(pref(context).getFloat("x", .58f) * p.width, pref(context).getFloat("y", .02f) * p.height)
        }
        setOnTouchListener { _, e ->
            when (e.actionMasked) {
                android.view.MotionEvent.ACTION_DOWN -> dedo = floatArrayOf(e.rawX - x, e.rawY - y)
                android.view.MotionEvent.ACTION_MOVE -> dedo?.let { acomodar(e.rawX - it[0], e.rawY - it[1]) }
                android.view.MotionEvent.ACTION_UP, android.view.MotionEvent.ACTION_CANCEL -> {
                    dedo = null
                    (parent as? android.view.View)?.let { p -> if (p.width > 0 && p.height > 0) pref(context).edit().putFloat("x", x / p.width).putFloat("y", y / p.height).apply() }
                }
            }
            true
        }
    }
}

/** La hoja «📊 Mi celular», igual en PS1 y en la burbuja. */
internal fun Context.verCelular(cuerpo: LinearLayout, fps: String?, contador: Boolean, poner: (Boolean) -> Unit) {
    val c = Celular(this); val nada = "no disponible en este celular"
    cuerpo.mas(letra("Mi celular ahora", 20f, fuerte = true))
    cuerpo.mas(interruptor("Contador pequeño encima del juego", contador) { poner(it) })
    cuerpo.mas(interruptor("Contador completo: también velocidad, CPU, GPU y RAM", Contador.completo(this)) { Contador.completo(this, it) })
    fun dato(n: String, v: String?, explica: String) = cuerpo.mas(tarjeta {
        mas(LinearLayout(this@verCelular).apply { gravity = Gravity.CENTER_VERTICAL; mas(letra(n, 15f, fuerte = true), 1f); mas(letra(v ?: nada, 15f, if (v == null) GRIS else LETRA)) })
        mas(letra(explica, 13f, GRIS)) })
    dato("🎞 FPS", fps, "Imágenes por segundo del juego. Muchos juegos están hechos para 30 y así van bien.")
    dato("🌡 Temperatura", c.temperatura()?.let { "${it.uno()} °C" }, "La de la batería. Desde unos 42 °C el celular suele bajar la velocidad solo.")
    dato("🔥 Freno por calor", c.calor()?.let { listOf("ninguno", "leve", "medio", "fuerte", "crítico", "emergencia", "se va a apagar").getOrNull(it) }, "Si no dice «ninguno», Android ya está frenando el celular: baja la calidad o déjalo enfriar.")
    dato("🧠 CPU", c.cpu()?.let { "${it.first.uno()} de ${it.second.uno()} GHz" }, "A qué velocidad va el procesador ahora.")
    dato("🖼 GPU", c.gpu()?.let { "$it %" }, "Cuánto trabaja la gráfica. Muchos celulares no dejan verlo.")
    c.ram().let { (libre, total) -> dato("💾 RAM", "${libre.uno()} libres de ${total.uno()} GB", "Si queda poca, cierra las otras apps antes de jugar.") }
    dato("🔋 Batería", c.carga(), "Jugar cargando calienta más el celular.")
}

class RexTrucos(base: Context, casa: CasaTrucos) : ContextWrapper(base), CasaTrucos by casa {
    private val MAESTRO = 255L
    /* ---------------- trucos en vivo ---------------- */
    private data class Receta(val icono: String, val nombre: String, val ayuda: String)
    private val vida = Receta("❤️", "Vida infinita", "Escribe la vida que ves. Si solo hay una barra, toca «No veo el número».")
    private val dinero = Receta("💰", "Dinero infinito", "Escribe el dinero que tienes ahora, sin puntos ni comas.")
    private val otro = Receta("🔢", "Otro número", "Goles, tiempo, puntos, energía… cualquier número del juego.")
    /** Las cuatro búsquedas cambian con el juego. */
    private fun recetas(): List<Receta> {
        val t = ficha().optString("titulo").lowercase()
        return when {
            Regex("fifa|\\bpes\\b|pro evolution|winning eleven").containsMatchIn(t) -> listOf(
                Receta("⚽", "Goles", "Escribe tus goles. Vuelve, mete uno y escribe el nuevo."), dinero,
                Receta("⏱", "Tiempo", "Escribe los minutos del reloj, deja que pase uno y escribe el nuevo."), otro)
            Regex("dragon ?ball|\\bdbz\\b").containsMatchIn(t) -> listOf(vida,
                Receta("✨", "Ki", "Es una barra: toca «No veo el número», gasta o carga ki y di si subió o bajó."),
                Receta("💰", "Zeni", "Escribe el zeni que tienes ahora, sin puntos ni comas."), otro)
            else -> listOf(vida, dinero, Receta("🔫", "Balas infinitas", "Escribe las balas que te quedan."), otro)
        }
    }
    private var receta: Receta? = null
    private val guiaCodigo = when (consola) {
        "psp" -> "CWCheat de PSP" to "_L 0x20123456 0x000003E7"
        "ps2" -> "RAW o PNACH de PS2" to "20123456 000003E7"
        "ps3" -> "de parche de RPCS3" to "be32 0x30012345 0x3E7"
        else -> "GameShark de PS1" to "800A1234 03E7"
    }
    /** Lo que se está buscando, para recordarlo encima del juego. */
    fun buscando(): String? = receta?.let { "${it.icono} ${it.nombre}" }
    private fun corto(v: Double) = if (v == Math.floor(v)) v.toLong().toString() else v.toString()
    private fun String.numero() = replace(',', '.').toDoubleOrNull()?.takeIf { it.isFinite() }
    private var ancho = 0   // 0 = automático

    private fun trucosDe(r: String): MutableList<JSONObject> { val a = JSONArray(r); return MutableList(a.length()) { a.getJSONObject(it) } }

    fun ver() {
        cuerpo.mas(letra("Trucos en vivo", 20f, fuerte = true))
        orden("resultados") { r -> if (enTrucos()) { if (JSONObject(r).getBoolean("empezada") && receta != null) verBusqueda(JSONObject(r)) else verInicioTrucos() } }
    }
    private fun esPes() = consola in listOf("psp", "ps2") && Regex("\\bpes\\b|pes ?20|pro ?evolution|winning ?eleven|jikkyou", RegexOption.IGNORE_CASE).containsMatchIn(ficha().optString("titulo"))
    /* PES de PSP: el marcador se busca con los goles de los dos a la vez, que casi no se repiten juntos. */
    private var marcador: JSONArray? = null
    private fun verMarcador() {
        cuerpo.removeAllViews(); (cuerpo.parent as? ScrollView)?.scrollTo(0, 0)
        cuerpo.mas(letra("⚽ Cambiar el marcador", 20f, fuerte = true))
        val van = marcador?.length()
        cuerpo.mas(letra(if (van == null) "Con el partido en juego, escribe los goles que ves. Tiene que haber al menos un gol." else "Quedan $van sitios posibles. Vuelve al juego y, cuando haya otro gol, escribe aquí el marcador nuevo.", 14f))
        val a = campo("Local"); val b = campo("Visitante")
        cuerpo.mas(fila(a, b))
        cuerpo.mas(boton("🔍 Buscar", true) {
            val l = a.text.toString().toIntOrNull(); val v = b.text.toString().toIntOrNull()
            if (l == null || v == null) return@boton avisar("Escribe los goles de los dos equipos")
            avisar("Buscando…")
            orden("pes_marcador", JSONObject().put("local", l).put("visita", v).put("antes", marcador ?: JSONObject.NULL)) { r ->
                val x = JSONObject(r); val bueno = x.getLong("bueno"); marcador = x.getJSONArray("lista")
                if (marcador!!.length() == 0) { marcador = null; avisar("No lo encontré. Mira que sea el marcador de ahora y prueba otra vez."); verMarcador() }
                else if (bueno != 0L) ponerMarcador(bueno, l, v) else verMarcador()
            }
        })
        if (van != null) cuerpo.mas(fila(boton("▶ Volver al juego") { cerrarMenu() }, boton("Empezar otra vez") { marcador = null; verMarcador() }))
        cuerpo.mas(boton("← Trucos") { marcador = null; verTrucos() })
    }
    private fun ponerMarcador(d: Long, l: Int, v: Int) {
        cuerpo.removeAllViews()
        cuerpo.mas(letra("⚽ ¡Lo encontré! Van $l a $v", 20f, fuerte = true))
        val a = campo("Local").apply { setText(l.toString()) }; val b = campo("Visitante").apply { setText(v.toString()) }
        cuerpo.mas(fila(letra("Local", 14f), letra("Visitante", 14f))); cuerpo.mas(fila(a, b))
        fun goles() = listOf(d to a, d + 0x2F4 to b).map { (s, c) -> s to (c.text.toString().toIntOrNull()?.takeIf { it in 0..99 } ?: -1) }.also { if (it.any { x -> x.second < 0 }) avisar("Pon de 0 a 99 goles") }.takeIf { it.all { x -> x.second >= 0 } }
        cuerpo.mas(fila(boton("Cambiar", true) { goles()?.let { g -> poner(g[0].first, 4, g[0].second.toDouble()) { poner(g[1].first, 4, g[1].second.toDouble()) { avisar("✓ Listo. Vuelve al partido para verlo.") } } } },
            boton("♾ Dejar fijo") { goles()?.let { g ->
                val c = ArrayList<String>()
                g.forEach { (s, n) -> orden("codigo", JSONObject().put("d", s).put("ancho", 4).put("valor", n)) { q -> c.add(JSONObject(q).getString("codigo")); if (c.size == 2) sumar("Marcador ${g[0].second} a ${g[1].second}", c.joinToString("\n")) { marcador = null; verTrucos(); avisar("✓ Marcador fijo. Apágalo en «Mis trucos» cuando quieras.") } } }
            } }))
        cuerpo.mas(boton("← Trucos") { marcador = null; verTrucos() })
    }
    /** Una lista de apellidos, todos al máximo de una vez. */
    private fun mejorarVarios(nombres: List<String>, reforma: (IntArray) -> Unit, luego: (String) -> Unit) {
        val bien = ArrayList<String>(); val mal = ArrayList<String>()
        fun sigue(i: Int) {
            if (i == nombres.size) return luego(listOfNotNull(if (bien.isEmpty()) null else "✓ Cambiados: " + bien.joinToString(), if (mal.isEmpty()) null else "No los encontré, o hay varios con ese nombre: " + mal.joinToString()).joinToString("\n"))
            val n = nombres[i]
            orden("pes_buscar", JSONObject().put("nombre", n)) { r ->
                val l = JSONObject(r).getJSONArray("lista"); val todos = (0 until l.length()).map { l.getJSONObject(it) }
                fun plano(t: String) = java.text.Normalizer.normalize(t, java.text.Normalizer.Form.NFD).replace(Regex("\\p{M}"), "").lowercase()
                // «Silva» sale en muchos: solo se cambia si es uno.
                val suyo = todos.filter { j -> plano(n) in plano(j.getString("nombre")).split(' ', '.') || plano(n) == plano(j.getString("nombre")) || plano(n) == plano(j.getString("camiseta")) }.singleOrNull() ?: todos.singleOrNull()
                if (suyo == null) { mal.add(n); return@orden sigue(i + 1) }
                val v = IntArray(HABILIDADES.size) { suyo.getJSONArray("v").getInt(it) }; val era = v.copyOf(); reforma(v)
                val c = JSONArray(); v.indices.filter { v[it] != era[it] }.forEach { c.put(JSONObject().put("i", it).put("v", v[it])) }
                if (c.length() == 0) { bien.add(suyo.getString("nombre")); return@orden sigue(i + 1) }
                orden("pes_cambiar", JSONObject().put("nombre", suyo.getString("nombre")).put("forma", suyo.getInt("forma")).put("sitios", suyo.getJSONArray("sitios")).put("cambios", c)) { bien.add(suyo.getString("nombre")); sigue(i + 1) }
            }
        }
        sigue(0)
    }
    private fun verInicioTrucos() {
        // Lo más fácil primero: los que ya están hechos se prenden con un toque.
        val listos = cuerpo.mas(tarjeta { mas(letra("⚡ Toca y listo", 16f, fuerte = true)); mas(letra("Buscando los trucos de este juego…", 13f, GRIS)) }) as LinearLayout
        listos.postDelayed({ if (hechos == null) (listos.getChildAt(1) as? TextView)?.text = "Bajando la lista de trucos. Solo tarda la primera vez; mientras tanto puedes usar «Encontrarlo yo»." }, 3000)
        var buscarYo: View? = null
        cargarListas { mal ->
            verRapidos(listos, mal)
            // Sin lista, o solo de pantalla ancha: lo primero es buscarlo.
            val utiles = hechos.orEmpty().any { !it.getBoolean("fps") && !it.getString("nombre").contains(Regex("wide ?screen|16:9", RegexOption.IGNORE_CASE)) }
            val t = buscarYo
            if (mal == null && !utiles && t != null && t.parent === cuerpo) { cuerpo.removeView(t); cuerpo.addView(t, cuerpo.indexOfChild(listos)) }
        }
        buscarYo = cuerpo.mas(tarjeta {
            mas(letra("🔍 Encontrarlo yo", 16f, fuerte = true))
            mas(letra("1. Elige qué quieres y escribe el número que ves. 2. Vuelve al juego y haz que cambie. 3. Escribe el nuevo. REX lo deja fijo.", 13f, GRIS))
            for (par in recetas().chunked(2)) mas(fila(*par.map { x -> boton("${x.icono} ${x.nombre}") { receta = x; antesDeTocar(); verBusqueda(null) } }.toTypedArray()))
            if (esPes() && consola == "psp") mas(boton("⚽ Cambiar el marcador", true) { antesDeTocar(); verMarcador() })
            mas(fila(boton("👤 Cambiar un jugador o personaje") { antesDeTocar(); verFicha() }, boton("⌨ Escribir un código") { editarCodigo(null) }))
        })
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
    /* ---------------- trucos ya hechos ---------------- */
    private var hechos: List<JSONObject>? = null
    private var deQuien = ""
    /** Trae la lista de este juego una sola vez. `luego` recibe el error, o null si salió bien. */
    fun adelantar(luego: () -> Unit = {}) { if (hechos == null) { val pide = ficha().toString(); Thread {
        val j = try { JSONObject(VivoNativo.orden("listas", pide)) } catch (_: Exception) { return@Thread }
        android.os.Handler(Looper.getMainLooper()).post { if (hechos == null && !j.has("error")) { hechos = trucosDe(j.getJSONArray("lista").toString()); deQuien = j.optString("de"); if (visibles().isNotEmpty()) luego() } }
    }.start() } }
    private fun cargarListas(sigue: () -> Boolean = { enTrucos() }, luego: (String?) -> Unit) {
        if (hechos != null) return luego(null)
        val pide = ficha().toString()
        Thread {
            val j = JSONObject(VivoNativo.orden("listas", pide))
            cuerpo.post {
                val mal = j.optString("error")
                if (mal.isEmpty()) { hechos = trucosDe(j.getJSONArray("lista").toString()); deQuien = j.optString("de") }
                if (sigue()) luego(mal.ifEmpty { null })
            }
        }.start()
    }
    private val FPS = Regex("\\b(20|30|40|60) ?fps\\b", RegexOption.IGNORE_CASE)
    private fun deFps(x: JSONObject) = x.getBoolean("fps") || FPS.containsMatchIn(x.getString("nombre"))
    /** En Rendimiento, a la vista: los códigos de FPS de este juego (de uno en uno), o que no hay. */
    fun verFps(sitio: LinearLayout, redibujar: () -> Unit) {
        sitio.mas(letra("Mirando si este juego tiene código de 60 FPS…", 13f, GRIS))
        cargarListas({ sitio.parent != null }) { mal ->
            sitio.removeAllViews()
            if (mal != null) { sitio.mas(letra(mal, 13f, GRIS)); return@cargarListas }
            val hay = hechos.orEmpty().filter { deFps(it) && it.optLong("pide") == 0L }
            val con60 = hay.any { it.getBoolean("fps") }
            if (!con60) sitio.mas(letra("Este juego no tiene código de 60 FPS publicado.", 13f, GRIS))
            if (hay.isEmpty() || preguntarJuego(sitio, redibujar)) return@cargarListas
            val van = hay.filter { suyo(it) }
            orden("trucos") { r ->
                val mios = trucosDe(r)
                van.forEach { h ->
                    val puesto = mios.any { it.getString("nombre") == h.getString("nombre") && it.getBoolean("activo") }
                    sitio.mas(interruptor(h.getString("nombre"), puesto) { si ->
                        if (si) van.filter { it !== h }.forEach { o -> mios.filter { it.getString("nombre") == o.getString("nombre") }.forEach { it.put("activo", false) } }
                        encender(mios, h, h.getString("codigo"), si)
                        redibujar()
                    })
                }
                if (con60) sitio.mas(letra("60 FPS pide más celular: si va lento, apágalo.", 13f, GRIS))
            }
        }
    }
    /** PSP: hay juegos con un código que les enseña a dibujar más ancho. Se usa el de la pantalla más parecida a la de este
        celular (`largo` = ancho entre alto). Si el juego no tiene, no se pinta nada. */
    fun verAncha(sitio: LinearLayout, largo: Float, luego: () -> Unit) {
        if (largo < 1.85f) return
        cargarListas({ sitio.parent != null }) { mal ->
            if (mal != null) return@cargarListas
            val hay = hechos.orEmpty().filter { suyo(it) && proporcion(it.getString("nombre")) != null }
            val h = hay.minByOrNull { Math.abs(proporcion(it.getString("nombre"))!! - largo) } ?: return@cargarListas
            orden("trucos") { r ->
                val mios = trucosDe(r)
                sitio.mas(interruptor("🖥 Pantalla ancha de verdad: ver más juego a los lados", mios.any { it.getString("nombre") == h.getString("nombre") && it.getBoolean("activo") }) { si ->
                    if (si) hay.forEach { o -> mios.filter { it.getString("nombre") == o.getString("nombre") }.forEach { it.put("activo", false) } }
                    encender(mios, h, h.getString("codigo"), si); luego()
                })
                sitio.mas(letra("No deforma la imagen. Los letreros del juego pueden verse más anchos. Para quitarla del todo, apágala y abre el juego otra vez.", 13f, GRIS))
            }
        }
    }
    private fun verRapidos(sitio: LinearLayout, mal: String?) {
        if (sitio.parent == null) return
        sitio.removeViewAt(1)
        if (mal != null) { sitio.mas(letra(mal, 13f, GRIS)); sitio.mas(boton("🔄 Probar otra vez") { verTrucos() }); return }
        val l = hechos.orEmpty()
        if (l.isEmpty()) { sitio.mas(letra("Nadie ha publicado trucos para esta versión del juego. Abajo REX te ayuda a encontrarlos.", 13f, GRIS)); return }
        if (preguntarJuego(sitio) { verTrucos() }) return
        orden("trucos") { r ->
            val mios = trucosDe(r)
            // El orden y los grupos los pone la lista (ps1/src/listas.rs): aquí solo se pintan seis filas.
            val grupos = HashSet<Long>()
            visibles().filter { it.optLong("pide") == 0L && !it.getBoolean("fps") }.sortedBy { it.optLong("tema") }
                .filter { it.optLong("opcion") == 0L || grupos.add(it.optLong("opcion")) }.take(6).forEach { pintarHecho(sitio, mios, it) }
            val fps = l.any { it.getBoolean("fps") }
            sitio.mas(fila(*listOfNotNull(boton("📚 Ver los ${visibles().size}", true) { verListas("") }, if (fps) boton("🎞 Más FPS") { verListas("fps") } else null).toTypedArray()))
        }
    }
    /* «¿Cuál es tu juego?»: cuando la lista tiene varios parecidos, no se adivina. */
    private val guardado by lazy { getSharedPreferences("trucos", Context.MODE_PRIVATE) }
    private fun claveJuego() = "juego_" + ficha().optString("titulo")
    private fun elegido() = guardado.getString(claveJuego(), "") ?: ""
    /** Los del juego escogido, sin los «Master Code» (esos van solos con el primero que se encienda). */
    private fun visibles() = hechos.orEmpty().filter { it.optLong("tema") != MAESTRO && suyo(it) }
    private fun versiones(x: JSONObject) = x.optString("juego").split("\n").filter { it.isNotEmpty() }
    private fun suyo(x: JSONObject) = versiones(x).let { it.isEmpty() || elegido() in it }
    /** true = hubo que preguntar y ya quedó pintado. */
    private fun preguntarJuego(sitio: LinearLayout, luego: () -> Unit): Boolean {
        val juegos = hechos.orEmpty().flatMap { versiones(it) }.distinct()
        if (juegos.isEmpty()) return false
        if (elegido() in juegos) {
            // Quien escogió mal la cambia aquí: se apagan los trucos ya hechos y se vuelve a preguntar.
            sitio.mas(boton("${elegido()} · Cambiar") {
                orden("trucos") { r ->
                    val mios = trucosDe(r)
                    val nombres = hechos.orEmpty().map { it.getString("nombre") }.toSet()
                    mios.filter { it.getString("nombre") in nombres }.forEach { it.put("activo", false) }
                    guardado.edit().remove(claveJuego()).apply()
                    orden("trucos_poner", JSONArray(mios)) { luego() }
                }
            })
            return false
        }
        sitio.mas(letra("¿Cuál es tu juego? La lista tiene varios parecidos o varias versiones. Si no sabes, prueba una; si el truco no hace nada, cambia.", 14f))
        juegos.forEach { j -> sitio.mas(boton(j) { guardado.edit().putString(claveJuego(), j).apply(); luego() }) }
        return true
    }
    /** Un interruptor, o una fila «normal · 0 · 99» con los que se contradicen. */
    private fun pintarHecho(sitio: LinearLayout, mios: MutableList<JSONObject>, h: JSONObject) {
        fun puesto(x: JSONObject) = mios.any { it.getString("nombre") == x.getString("nombre") && it.getBoolean("activo") }
        val grupo = h.optLong("opcion")
        if (grupo == 0L) { sitio.mas(interruptor(enEspanol(h.getString("nombre")), puesto(h)) { si -> encender(mios, h, h.getString("codigo"), si) }); return }
        val opciones = visibles().filter { it.optLong("opcion") == grupo }
        val cifra = Regex("\\s*\\d+$")
        sitio.mas(letra(enEspanol(h.getString("nombre").replace(cifra, "")), 14f))
        val botones = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        fun pintar() {
            botones.removeAllViews()
            val todos = listOf<JSONObject?>(null) + opciones
            todos.chunked(4).forEach { tramo -> botones.mas(fila(*tramo.map { o ->
                val texto = if (o == null) "normal" else cifra.find(o.getString("nombre"))?.value?.trim() ?: o.getString("nombre")
                boton(texto, if (o == null) opciones.none { puesto(it) } else puesto(o)) {
                    opciones.filter { it !== o && puesto(it) }.forEach { encender(mios, it, it.getString("codigo"), false) }
                    if (o != null) encender(mios, o, o.getString("codigo"), true)
                    pintar()
                }
            }.toTypedArray())) }
        }
        pintar()
        sitio.mas(botones)
    }
    /** Las listas vienen en inglés: se traducen las palabras de siempre y el resto queda igual. */
    private fun enEspanol(t: String): String {
        var x = t
        for ((a, b) in PALABRAS) x = a.replace(x, b)
        return if (x == t) t else "$x\n($t)"
    }
    private val PALABRAS = listOf(
        "(infinite|unlimited|inf\\.?) (health|hp|life|energy)" to "Vida infinita", "(infinite|unlimited|inf\\.?) lives" to "Vidas infinitas", "(infinite|unlimited|inf\\.?) (money|gold|cash|zeni)" to "Dinero infinito",
        "(infinite|unlimited|inf\\.?) (ammo|bullets)" to "Balas infinitas", "(infinite|unlimited|inf\\.?) time" to "Tiempo infinito", "(infinite|unlimited|inf\\.?) (ki|mp|magic)" to "Energía infinita", "(infinite|unlimited|inf\\.?)" to "Infinito:",
        "max(imum)? (money|gold|cash|zeni)" to "Dinero al máximo", "max(imum)? (health|hp|life)" to "Vida al máximo", "max(imum)?" to "Máximo:", "(always|have) " to "", "one hit kills?" to "Matar de un golpe", "invincib(le|ility)" to "Invencible",
        "unlock(ed)? all characters|all characters( unlocked)?" to "Todos los personajes", "unlock(ed)? all teams|all teams( unlocked)?" to "Todos los equipos", "unlock(ed)? (all|everything)|all unlocked" to "Desbloquear todo:", "all (items|weapons)" to "Todos los objetos",
        "player ([12])" to "Jugador $1", "\\bp([12])\\b" to "Jugador $1", "([12])p" to "Jugador $1",
        "freeze timer?" to "Reloj parado", "skip to extra time" to "Ir a la prórroga", "home( team)?" to "local", "away( team)?|visit[eo]r|outside" to "visitante", "goals?|scores?" to "goles", "no damage" to "Sin daño", "low (health|life)|no health" to "Vida baja", "\\bhealth\\b" to "vida", "\\bmoney\\b" to "dinero", "\\bpoints\\b" to "puntos", "\\bammo\\b" to "balas", "\\btimer?\\b" to "tiempo")
        .map { (a, b) -> Regex("\\b(?:$a)(?!\\w)", RegexOption.IGNORE_CASE) to b }

    /** `filtro` = lo que se escribe para encontrar uno; «fps» deja solo los de FPS. */
    fun verListas(filtro: String) {
        cuerpo.removeAllViews()
        cuerpo.mas(letra(if (filtro == "fps") "🎞 Más FPS" else "📚 Trucos ya hechos", 20f, fuerte = true))
        val listos = hechos
        if (listos == null) {
            cuerpo.mas(letra("Buscando los de este juego… La primera vez se baja la lista.", 14f, GRIS))
            cargarListas { mal ->
                if (mal == null) verListas(filtro)
                else { cuerpo.mas(letra(mal, 14f)); cuerpo.mas(boton("🔄 Probar otra vez") { verListas(filtro) }); cuerpo.mas(boton("← Trucos") { verTrucos() }) }
            }
            return
        }
        if (listos.isEmpty()) {
            cuerpo.mas(letra("No hay lista para esta versión del juego. Usa «Vida», «Dinero» o «Balas» y REX los busca contigo.", 14f))
            cuerpo.mas(boton("← Trucos", true) { verTrucos() }); return
        }
        if (preguntarJuego(cuerpo) { verListas(filtro) }) { cuerpo.mas(boton("← Trucos") { verTrucos() }); return }
        val solo = filtro == "fps"
        val sitio = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        orden("trucos") { r ->
            val mios = trucosDe(r)
            fun pintar(q: String) {
                sitio.removeAllViews()
                val grupos = HashSet<Long>()
                val van = visibles().filter { h -> if (solo) h.getBoolean("fps") else q.isBlank() || q.trim().split(" ").all { p -> (enEspanol(h.getString("nombre")) + " " + h.getString("grupo")).contains(p, true) } }.filter { it.optLong("opcion") == 0L || grupos.add(it.optLong("opcion")) }
                if (van.isEmpty()) sitio.mas(letra(if (solo) "Nadie ha publicado un código de 60 FPS para esta versión del juego." else "Ninguno con ese nombre. Muchos están en inglés: prueba «money», «health» o «ammo».", 14f, GRIS))
                van.take(60).forEach { h -> sitio.mas(tarjeta {
                    val pide = h.optLong("pide"); val puesto = mios.firstOrNull { it.getString("nombre") == h.getString("nombre") }
                    if (pide == 0L) pintarHecho(this, mios, h)
                    else {
                        val v = campo("0 a $pide")
                        mas(letra(enEspanol(h.getString("nombre")), 14f))
                        mas(LinearLayout(this@RexTrucos).apply { gravity = Gravity.CENTER_VERTICAL; mas(v, 1f); mas(boton("Poner", true) {
                            val n = v.text.toString().toLongOrNull()
                            if (n == null || n !in 0..pide) avisar("Escribe un número de 0 a $pide")
                            else { encender(mios, h, Regex("\\?+").replace(h.getString("codigo")) { m -> n.toString(16).uppercase().padStart(m.value.length, '0').takeLast(m.value.length) }, true); avisar("✓ Puesto") }
                        }) })
                    }
                    if (h.getString("nota").isNotEmpty()) mas(letra(h.getString("nota"), 12f, GRIS))
                }) }
                if (van.size > 60) sitio.mas(letra("Y ${van.size - 60} más: escribe arriba para encontrarlos.", 13f, GRIS))
            }
            if (!solo) {
                val busca = campo("Busca entre ${listos.size}: vida, dinero, balas…", false)
                busca.addTextChangedListener(object : android.text.TextWatcher {
                    override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
                    override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
                    override fun afterTextChanged(s: android.text.Editable?) = pintar(s.toString())
                })
                cuerpo.mas(busca)
            } else cuerpo.mas(letra("Son códigos hechos por la comunidad para que el juego corra a 60 de verdad. Piden más celular: si va lento, apágalos.", 13f, GRIS))
            cuerpo.mas(sitio)
            cuerpo.mas(letra("Si uno se comporta raro, apágalo y vuelve a abrir el juego. Listas de $deQuien.", 12f, GRIS))
            cuerpo.mas(boton("← Trucos") { verTrucos() })
            pintar("")
        }
    }
    private fun encender(mios: MutableList<JSONObject>, h: JSONObject, codigo: String, si: Boolean) {
        val t = mios.firstOrNull { it.getString("nombre") == h.getString("nombre") } ?: JSONObject().put("nombre", h.getString("nombre")).also { mios.add(it) }
        t.put("codigo", codigo).put("activo", si)
        // Cada truco pide su «Master Code»: entra con el primero que lo necesita y sale con el último.
        val (maestros, demas) = hechos.orEmpty().filter { suyo(it) }.partition { it.optLong("tema") == MAESTRO }
        val pedidos = demas.filter { d -> mios.any { it.getBoolean("activo") && it.getString("nombre") == d.getString("nombre") } }
            .flatMap { it.optString("maestro").split("\n") }.toSet()
        maestros.forEach { x ->
            val va = x.getString("nombre") in pedidos
            val mio = mios.firstOrNull { it.getString("nombre") == x.getString("nombre") }
                ?: if (va) JSONObject().put("nombre", x.getString("nombre")).put("codigo", x.getString("codigo")).also { mios.add(it) } else null
            mio?.put("activo", va)
        }
        orden("trucos_poner", JSONArray(mios)) { if (si) avisar("✓ Puesto. Vuelve al juego para verlo.") }
    }

    /** Antes de buscar se guarda el momento, por si un truco daña algo. */
    private fun antesDeTocar() = orden("antes")

    private fun verBusqueda(r: JSONObject?) {
        val x = receta ?: return
        cuerpo.removeAllViews()
        (cuerpo.parent as? ScrollView)?.scrollTo(0, 0)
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
                if (n in 2..8) {
                    val v = campo("Número que quieres").apply { setText(if (x.icono == "🔢") corto(l.getJSONArray(0).getDouble(1)) else "999") }
                    cuerpo.mas(LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; mas(v, 1f); mas(boton("♾ Dejar fijos los $n", true) { fijarTodos(x.nombre, l, v.text.toString().numero()) }) })
                    cuerpo.mas(letra("O uno por uno:", 13f, GRIS))
                }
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
    private fun fijarTodos(nombre: String, l: JSONArray, v: Double?) {
        if (v == null) return avisar("Escribe un número")
        val c = ArrayList<String>()
        for (i in 0 until l.length()) {
            val d = l.getJSONArray(i).getLong(0); val a = l.getJSONArray(i).getInt(2)
            // En un sitio de un solo byte no cabe más de 255.
            val cabe = when (a) { 1 -> minOf(v, 255.0); 2 -> minOf(v, 65535.0); else -> v }
            orden("codigo", JSONObject().put("d", d).put("ancho", a).put("valor", cabe)) { q ->
                c.add(JSONObject(q).getString("codigo"))
                if (c.size == l.length()) sumar(nombre, c.joinToString("\n")) { receta = null; orden("buscar_nuevo") { verTrucos() }; avisar("✓ «$nombre» encendido. Vuelve al juego y mira.") }
            }
        }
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
        if (esPes()) {
            cuerpo.mas(letra("Escribe el apellido del jugador y REX busca sus habilidades. Si no sale, abre en el juego la pantalla de ese jugador y prueba otra vez.", 14f))
            val quien = campo("Apellido, por ejemplo Falcao", false).apply { inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS }
            val donde = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            cuerpo.mas(quien)
            cuerpo.mas(boton("🔍 Buscar jugador", true) {
                avisar("Buscando…")
                orden("pes_buscar", JSONObject().put("nombre", quien.text.toString())) { r ->
                    val x = JSONObject(r); val l = x.getJSONArray("lista"); donde.removeAllViews()
                    when (x.getString("estado")) {
                        "nombre" -> donde.mas(letra("Encontré el nombre, pero no sus números. Prueba abajo con 4 números seguidos de su ficha.", 14f, GRIS))
                        "nada" -> donde.mas(letra("No veo ese nombre. Abre en el juego la pantalla de ese jugador y prueba otra vez, o escribe el nombre de la camiseta. En la versión japonesa los nombres no salen: usa los números, aquí abajo.", 14f, GRIS))
                    }
                    for (i in 0 until l.length()) { val j = l.getJSONObject(i); val h = j.getJSONArray("v")
                        donde.mas(boton("${j.getString("nombre")} · ${j.getString("camiseta")} · Ataque ${h.getInt(0)}, Velocidad ${h.getInt(4)}") { verJugador(j) }) }
                }
            })
            cuerpo.mas(donde)
            cuerpo.mas(tarjeta {
                mas(letra("⭐ Varios jugadores de una vez", 15f, fuerte = true))
                mas(letra("Escribe los apellidos separados por comas y toca lo que quieres para todos.", 13f, GRIS))
                val varios = mas(campo("Falcao, Guarín, Yepes", false).apply { inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS }) as TextView
                val dice = letra("", 13f, GRIS)
                for (par in MOLDES.chunked(2)) mas(fila(*par.map { (n, f) -> boton(n) {
                    val l = varios.text.toString().split(',', '\n').map { it.trim() }.filter { it.length > 2 }.distinct().take(30)
                    if (l.isEmpty()) avisar("Escribe al menos un apellido") else { dice.text = "Buscando a ${l.size}…"; mejorarVarios(l, f) { dice.text = it } }
                } }.toTypedArray()))
                mas(dice)
            })
            cuerpo.mas(letra("O con sus números", 15f, fuerte = true))
        }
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
    /** Las 26 habilidades de un jugador de PES, en el orden de pes.rs. */
    private fun verJugador(j: JSONObject) {
        val antes = IntArray(HABILIDADES.size) { j.getJSONArray("v").getInt(it) }; val hoy = antes.copyOf()
        cuerpo.removeAllViews(); (cuerpo.parent as? ScrollView)?.scrollTo(0, 0)
        cuerpo.mas(letra("👤 ${j.getString("nombre")}", 20f, fuerte = true))
        val numeros = arrayOfNulls<TextView>(HABILIDADES.size)
        fun pintar(i: Int) { numeros[i]?.apply { text = hoy[i].toString(); setTextColor(if (hoy[i] != antes[i]) 0xFF7CE38B.toInt() else LETRA) } }
        fun guardar() {
            val c = JSONArray(); hoy.indices.filter { hoy[it] != antes[it] }.forEach { c.put(JSONObject().put("i", it).put("v", hoy[it])) }
            if (c.length() == 0) return avisar("Cambia primero algún número")
            orden("pes_cambiar", JSONObject().put("nombre", j.getString("nombre")).put("forma", j.getInt("forma")).put("sitios", j.getJSONArray("sitios")).put("cambios", c)) {
                hoy.copyInto(antes); hoy.indices.forEach { pintar(it) }; j.put("v", JSONArray(hoy.toList()))
                avisar("✓ Listo. Para que quede para siempre, guarda los datos dentro del juego.")
            }
        }
        cuerpo.mas(fila(boton("✓ Guardar cambios", true) { guardar() }, boton("⭐ Todo a 99") { hoy.indices.filter { it != PORTERO }.forEach { hoy[it] = 99; pintar(it) } }, boton("↺ Como estaba") { antes.copyInto(hoy); hoy.indices.forEach { pintar(it) } }))
        for (par in MOLDES.drop(1).chunked(2)) cuerpo.mas(fila(*par.map { (n, f) -> boton(n) { f(hoy); hoy.indices.forEach { pintar(it) } } }.toTypedArray()))
        for ((grupo, cuales) in GRUPOS) cuerpo.mas(tarjeta {
            mas(letra(grupo, 15f, fuerte = true))
            for (i in cuales) mas(LinearLayout(cuerpo.context).apply {
                gravity = Gravity.CENTER_VERTICAL
                mas(letra(HABILIDADES[i], 14f), 1f)
                mas(boton("−") { hoy[i] = maxOf(1, hoy[i] - 5); pintar(i) })
                numeros[i] = letra("", 16f, fuerte = true).apply { gravity = Gravity.CENTER; minWidth = (resources.displayMetrics.density * 44).toInt() }
                mas(numeros[i]!!); pintar(i)
                mas(boton("+") { hoy[i] = minOf(99, hoy[i] + 5); pintar(i) })
            })
        })
        cuerpo.mas(boton("✓ Guardar cambios", true) { guardar() })
        cuerpo.mas(boton("← Buscar otro") { verFicha() })
    }
    private val HABILIDADES = listOf("Ataque", "Defensa", "Equilibrio", "Resistencia", "Velocidad", "Aceleración", "Reacción", "Agilidad", "Regate: control", "Regate: rapidez",
        "Pase corto: precisión", "Pase corto: rapidez", "Pase largo: precisión", "Pase largo: rapidez", "Tiro: puntería", "Tiro: potencia", "Tiro: técnica", "Tiro libre", "Efecto", "Cabeceo", "Salto",
        "Técnica", "Agresividad", "Mentalidad", "Portero", "Trabajo en equipo")
    private val PORTERO = 24
    /** Mejoras de un toque: suben lo suyo y no tocan lo demás. */
    private val MOLDES: List<Pair<String, (IntArray) -> Unit>> = run {
        fun a(vararg i: Int): (IntArray) -> Unit = { v -> i.forEach { v[it] = 99 } }
        listOf("⭐ Todo a 99" to { v: IntArray -> v.indices.filter { it != 24 }.forEach { v[it] = 99 } }, "🎯 Goleador" to a(0, 14, 15, 16, 19, 21, 6), "🚀 Rapidísimo" to a(3, 4, 5, 7, 8, 9),
            "🪄 Creador de juego" to a(10, 11, 12, 13, 17, 18, 21, 25), "🧱 Defensa imbatible" to a(1, 2, 3, 4, 6, 20, 22, 23), "🧤 Porterazo" to a(1, 2, 6, 20, 24))
    }
    private val GRUPOS = listOf("⚽ Ataque y tiro" to listOf(0, 14, 15, 16, 17, 18, 19), "🏃 Velocidad y regate" to listOf(4, 5, 6, 7, 8, 9, 21), "🎯 Pase" to listOf(10, 11, 12, 13, 25),
        "🛡 Defensa y físico" to listOf(1, 2, 3, 20, 22, 23), "🧤 Portero" to listOf(24))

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
                if (error.isEmpty()) luego?.invoke(r) else if (error == "SIN_JUEGO") { titulo = ""; trucos = null; ver("trucos") } else avisar(error)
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
        entrarSolo(++intento, 0)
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
        if (consola != "psp") arriba.add(boton("🚀 Rendimiento") { ver("ajustes") }) else arriba.add(boton("🎞 FPS") { ver("trucos"); trucos?.verListas("fps") })
        arriba.add(boton("📊 Celular") { ver("celular") })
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
    override fun cerrarMenu() { menu?.let { try { wm.removeView(it) } catch (_: Exception) {} }; menu = null; (burbuja as? TextView)?.text = if (trucos?.buscando() != null) "🔍" else "⚡" }
    override fun verTrucos() = ver("trucos")
    override fun enTrucos() = menu != null && hoja == "trucos"
    override fun ficha() = JSONObject().put("consola", consola).put("datos", filesDir.parentFile!!.absolutePath + "/vivo")

    /* ---------------- contador ---------------- */
    private var contador: Contador? = null
    /** Los FPS de PSP los dice PPSSPP. ARMSX2 y ARMSX3 no los cuentan hacia afuera: se enciende su propio contador. */
    private fun fps(): String? = if (consola != "psp") null else try { JSONObject(VivoNativo.orden("fps", "{}")).let { if (it.has("fps")) it.getDouble("fps").roundToInt().toString() else null } } catch (_: Exception) { null }
    private fun ponerContador(si: Boolean) {
        contador?.let { it.parar(); try { wm.removeView(it) } catch (_: Exception) {} }; contador = null
        if (consola == "ps2") obrero.execute { VivoNativo.orden("ajuste", JSONObject().put("seccion", "EmuCore/GS").put("clave", "OsdShowFPS").put("valor", si.toString()).toString()) }
        if (consola == "ps3") obrero.execute { VivoNativo.orden("ajuste", JSONObject().put("seccion", "Video@@Performance Overlay").put("clave", "Enabled").put("valor", si.toString()).toString()) }
        if (!si) return
        contador = Contador(this) { fps() }.also {
            wm.addView(it, WindowManager.LayoutParams(-2, -2, tipo(), WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN, PixelFormat.TRANSLUCENT).apply { gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL })
        }
    }
    private fun verMiCelular() = obrero.execute { val f = fps(); ui.post { if (menu != null && hoja == "celular") verCelular(cuerpo, f, contador != null) { ponerContador(it) } } }

    private fun ver(id: String) {
        if (menu == null) return
        hoja = id
        cuerpo.removeAllViews()
        (cuerpo.parent as? ScrollView)?.scrollTo(0, 0)
        if (titulo.isEmpty()) return conectar()
        if (id == "ajustes") return verAjustes()
        if (id == "celular") { verMiCelular(); return }
        cuerpo.mas(letra("$titulo · El juego sigue corriendo: ponlo en pausa antes de abrir este menú.", 12f, GRIS))
        (trucos ?: RexTrucos(this, this).also { trucos = it }).ver()
    }

    /* Los trucos que quedaron encendidos vuelven solos: REX intenta entrar al juego sin que nadie toque la burbuja. */
    private var intento = 0
    private fun pedirEntrar() = JSONObject(VivoNativo.orden("conectar", datos.put("datos", filesDir.parentFile!!.absolutePath + "/vivo").toString()))
    private fun entrarSolo(cual: Int, n: Int) {
        if (n == 0) obrero.execute { VivoNativo.orden("soltar", "{}") }
        val espera = longArrayOf(12, 20, 40, 60, 120, 240).getOrNull(n) ?: return
        ui.postDelayed({
            if (cual != intento || burbuja == null || titulo.isNotEmpty() || menu != null) return@postDelayed
            obrero.execute {
                val r = pedirEntrar()
                ui.post { if (cual == intento && titulo.isEmpty()) { if (r.has("error")) entrarSolo(cual, n + 1) else titulo = r.getString("titulo") } }
            }
        }, espera * 1000)
    }

    private fun conectar() {
        cuerpo.mas(letra("Entrando al juego…", 16f, fuerte = true))
        if (consola == "psp") cuerpo.mas(letra("La primera vez puede tardar un minuto.", 13f, GRIS))
        obrero.execute {
            val r = pedirEntrar()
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
                    else -> "Los trucos en vivo de PS3 todavía no están."
                }, 13f, GRIS))
                cuerpo.mas(boton("🔄 Probar otra vez", true) { ver(hoja) })
                cuerpo.mas(boton("Quitar la burbuja") { cerrarTodo() })
            }
        }
    }

    /** PS2 y PS3: los ajustes del emulador, con el juego abierto. */
    private fun verAjustes() {
        cuerpo.mas(letra("Rendimiento y gráficos", 20f, fuerte = true))
        cuerpo.mas(letra("Se cambian al momento. Algunos se notan al volver a abrir el juego.", 13f, GRIS))
        if (consola == "ps2") cuerpo.mas(boton("🎞 Buscar un código de 60 FPS para este juego") { ver("trucos"); trucos?.verListas("fps") })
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
        contador?.let { it.parar(); try { wm.removeView(it) } catch (_: Exception) {} }; contador = null
        burbuja?.let { try { wm.removeView(it) } catch (_: Exception) {} }; burbuja = null
        stopForeground(STOP_FOREGROUND_REMOVE); stopSelf()
    }
    override fun onDestroy() {
        contador?.let { it.parar(); try { wm.removeView(it) } catch (_: Exception) {} }; contador = null
        cerrarMenu(); burbuja?.let { try { wm.removeView(it) } catch (_: Exception) {} }
        obrero.shutdown()
        super.onDestroy()
    }
}
