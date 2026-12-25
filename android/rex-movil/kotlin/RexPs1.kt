// Pantalla de PlayStation 1 dentro de REX: imagen, sonido, botones táctiles, mandos y el menú ☰ con partidas,
// trucos en vivo y ajustes. Corre en su propio proceso (:ps1). El motor es Rust (src/ps1.rs y ps1/).
// Todo lo que toca el juego pasa por el hilo del juego (`enJuego`). Firmado: CAZU
package com.cazu.rex.movil

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.drawable.GradientDrawable
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PerformanceHintManager
import android.os.PowerManager
import android.os.Process
import android.text.InputType
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.math.PI
import kotlin.math.atan2
import kotlin.math.hypot
import kotlin.math.min
import kotlin.math.roundToInt

object Ps1Nativo {
    init { System.loadLibrary("rex_movil_lib") }
    @JvmStatic external fun abrir(pedido: String, nombres: Array<String>, fds: IntArray): String
    @JvmStatic external fun superficie(s: Surface?)
    @JvmStatic external fun av(): DoubleArray
    @JvmStatic external fun cuadro(botones: Int, lx: Int, ly: Int, rx: Int, ry: Int, lleno: Int): ShortArray?
    @JvmStatic external fun orden(que: String, datos: String): String
    @JvmStatic external fun cerrar()
}

class RexPs1 : Activity(), SurfaceHolder.Callback {
    companion object {
        // Bits de libretro.
        const val X = 1; const val CUADRO = 1 shl 1; const val SELECT = 1 shl 2; const val START = 1 shl 3
        const val ARRIBA = 1 shl 4; const val ABAJO = 1 shl 5; const val IZQ = 1 shl 6; const val DER = 1 shl 7
        const val CIRCULO = 1 shl 8; const val TRIANGULO = 1 shl 9; const val L1 = 1 shl 10; const val R1 = 1 shl 11
        const val L2 = 1 shl 12; const val R2 = 1 shl 13; const val L3 = 1 shl 14; const val R3 = 1 shl 15
        private const val AUTO = 0       // partida rápida que se guarda sola al salir
        private const val ANTES = 4      // la de antes de tocar trucos
        private const val SACAR = 1; private const val METER = 2
        private const val FONDO = 0xF0150D24.toInt(); private const val PANEL = 0xFF2B1D47.toInt()
        private const val ACENTO = 0xFF9B6DFF.toInt(); private const val LETRA = 0xFFF3EEFE.toInt(); private const val GRIS = 0xFFB9AED2.toInt()
    }

    private lateinit var pedido: JSONObject
    private lateinit var raiz: FrameLayout
    private lateinit var imagen: SurfaceView
    private lateinit var mando: MandoPs1
    private var menu: View? = null
    private val pref by lazy { getSharedPreferences("ps1", Context.MODE_PRIVATE) }
    private val ui = Handler(Looper.getMainLooper())

    private val cola = ConcurrentLinkedQueue<() -> Unit>()
    @Volatile private var vivo = false
    @Volatile private var pausa = false
    @Volatile private var enPantalla = false
    @Volatile private var rapido = false
    @Volatile private var tacto = 0          // botones de la pantalla
    @Volatile private var fisico = 0         // botones de un mando
    @Volatile private var cruzMando = 0      // cruceta/palanca de un mando
    private val palos = IntArray(4)
    @Volatile private var abierto = false
    private var hilo: Thread? = null
    private var aspecto = 4f / 3f

    private fun dp(n: Int) = (n * resources.displayMetrics.density).roundToInt()
    private fun avisar(t: String) = runOnUiThread { Toast.makeText(this, t, Toast.LENGTH_LONG).show() }

    /** Corre algo en el hilo del juego y, si se pide, devuelve el resultado a la pantalla. */
    private fun orden(que: String, datos: Any = JSONObject(), luego: ((String) -> Unit)? = null) {
        cola.add {
            val r = Ps1Nativo.orden(que, datos.toString())
            val error = if (r.startsWith("{")) JSONObject(r).optString("error") else ""
            runOnUiThread {
                if (isFinishing) return@runOnUiThread
                if (error.isNotEmpty()) avisar(error) else luego?.invoke(r)
            }
        }
    }

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        pedido = try { JSONObject(intent.getStringExtra("pedido") ?: "") } catch (e: Exception) { finish(); return }
        requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        if (Build.VERSION.SDK_INT >= 28) window.attributes = window.attributes.apply { layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES }
        if (pref.getBoolean("fresco", false)) sostener(true)
        raiz = FrameLayout(this).apply { setBackgroundColor(Color.BLACK) }
        imagen = SurfaceView(this).apply { holder.addCallback(this@RexPs1) }
        raiz.addView(imagen, FrameLayout.LayoutParams(-1, -1, Gravity.CENTER))
        mando = MandoPs1(this)
        raiz.addView(mando, FrameLayout.LayoutParams(-1, -1))
        raiz.addOnLayoutChangeListener { _, l, t, r, a, ol, ot, or, oa -> if (r - l != or - ol || a - t != oa - ot) ui.post { encajar() } }
        setContentView(raiz)
        esconderBarras()
        arrancar()
    }

    @Suppress("DEPRECATION")
    private fun esconderBarras() {
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or View.SYSTEM_UI_FLAG_FULLSCREEN or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
    }
    override fun onWindowFocusChanged(foco: Boolean) { super.onWindowFocusChanged(foco); if (foco) esconderBarras() }

    /** Menos velocidad máxima pero sin bajones por calor. */
    private fun sostener(si: Boolean) {
        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        if (pm.isSustainedPerformanceModeSupported) window.setSustainedPerformanceMode(si)
    }

    /** Tamaño de la imagen: como la tele, o toda la pantalla. */
    private fun encajar() {
        val w = raiz.width; val h = raiz.height
        if (w == 0 || h == 0) return
        val lleno = pref.getBoolean("estirar", false)
        val (a, b) = if (lleno) w to h else if (w > h * aspecto) (h * aspecto).roundToInt() to h else w to (w / aspecto).roundToInt()
        val lp = imagen.layoutParams as FrameLayout.LayoutParams
        if (lp.width != a || lp.height != b) { lp.width = a; lp.height = b; imagen.layoutParams = lp }
    }

    override fun surfaceCreated(h: SurfaceHolder) {}
    override fun surfaceChanged(h: SurfaceHolder, f: Int, w: Int, a: Int) { if (!enPantalla) { Ps1Nativo.superficie(h.surface); enPantalla = true } }
    // superficie(null) espera a que termine el cuadro que se esté pintando.
    override fun surfaceDestroyed(h: SurfaceHolder) { enPantalla = false; Ps1Nativo.superficie(null) }

    /* ---------------- el juego ---------------- */
    private fun arrancar() {
        vivo = true
        hilo = Thread({ jugar() }, "rex-ps1").apply { start() }
    }

    private fun abrirJuego(): String {
        val l = pedido.getJSONArray("archivos")
        val nombres = ArrayList<String>(); val fds = ArrayList<Int>()
        try {
            for (i in 0 until l.length()) {
                val a = l.getJSONObject(i)
                val fd = contentResolver.openFileDescriptor(Uri.parse(a.getString("uri")), "r") ?: throw Exception("vacío")
                nombres.add(a.getString("nombre")); fds.add(fd.detachFd())
            }
        } catch (e: Exception) {
            fds.forEach { android.os.ParcelFileDescriptor.adoptFd(it).close() }
            return "REX no pudo leer el juego. Vuelve a elegir tu carpeta de juegos."
        }
        return Ps1Nativo.abrir(pedido.toString(), nombres.toTypedArray(), fds.toIntArray())
    }

    private fun jugar() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_DISPLAY)
        val mal = abrirJuego()
        if (mal.isNotEmpty()) { runOnUiThread { fallo(mal) }; return }
        abierto = true
        val av = Ps1Nativo.av()
        val fps = av[0]; val hz = av[1].roundToInt()
        runOnUiThread { aspecto = av[2].toFloat(); encajar(); ofrecerSeguir() }
        val minimo = AudioTrack.getMinBufferSize(hz, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_16BIT)
        val pista = AudioTrack.Builder()
            .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
            .setAudioFormat(AudioFormat.Builder().setSampleRate(hz).setEncoding(AudioFormat.ENCODING_PCM_16BIT).setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build())
            .setBufferSizeInBytes(maxOf(minimo, (hz / fps * 6).toInt() * 4)).setTransferMode(AudioTrack.MODE_STREAM).build()
        val caben = pista.bufferSizeInFrames
        val cuadroNs = (1e9 / fps).toLong()
        // Android 12+: se le dice cuánto tarda cada cuadro para que suba la velocidad del procesador a tiempo.
        val pista2 = if (Build.VERSION.SDK_INT >= 31) try {
            getSystemService(PerformanceHintManager::class.java)?.createHintSession(intArrayOf(Process.myTid()), cuadroNs)
        } catch (e: Exception) { null } else null
        pista.play()
        var escritos = 0L; var n = 0; var siguiente = System.nanoTime(); var guardadoEn = 0
        while (vivo) {
            while (true) { val t = cola.poll() ?: break; t() }
            if (pausa) { if (pista.playState == AudioTrack.PLAYSTATE_PLAYING) pista.pause(); Thread.sleep(15); siguiente = System.nanoTime(); continue }
            if (pista.playState != AudioTrack.PLAYSTATE_PLAYING) pista.play()
            val en = escritos - (pista.playbackHeadPosition.toLong() and 0xFFFFFFFFL)
            val lleno = if (rapido) 100 else (en.coerceIn(0, caben.toLong()) * 100 / caben).toInt()
            val t0 = System.nanoTime()
            val s = Ps1Nativo.cuadro(tacto or fisico or cruzMando, palos[0], palos[1], palos[2], palos[3], lleno) ?: ShortArray(0)
            if (Build.VERSION.SDK_INT >= 31) pista2?.reportActualWorkDuration(maxOf(1, System.nanoTime() - t0))
            // El sonido marca el paso: escribir espera a que haya lugar. Sin sonido, marca el reloj.
            if (rapido) siguiente = System.nanoTime()
            else if (s.isNotEmpty()) { pista.write(s, 0, s.size); escritos += s.size / 2; siguiente = System.nanoTime() }
            else { siguiente += cuadroNs; val falta = siguiente - System.nanoTime(); if (falta > 0) Thread.sleep(falta / 1_000_000, (falta % 1_000_000).toInt()) }
            // La tarjeta de memoria se revisa cada 3 segundos: si el juego guardó, queda en el teléfono.
            if (++n - guardadoEn >= fps * 3) {
                guardadoEn = n
                val r = JSONObject(Ps1Nativo.orden("tarjeta", "{}"))
                if (r.optBoolean("guardo")) avisar("✓ Partida guardada")
                else if (r.has("error")) avisar(r.getString("error"))
            }
        }
        if (Build.VERSION.SDK_INT >= 31) pista2?.close()
        pista.release()
        guardarTodo()
        Ps1Nativo.cerrar()
    }
    private fun guardarTodo() { Ps1Nativo.orden("tarjeta", "{}"); Ps1Nativo.orden("guardar", """{"n":$AUTO}""") }

    private fun fallo(t: String) {
        if (isFinishing) return
        AlertDialog.Builder(this).setTitle("No se pudo abrir").setMessage(t).setCancelable(false).setPositiveButton("Volver a REX") { _, _ -> finish() }.show()
    }
    private fun ofrecerSeguir() = orden("rapidas") { r ->
        if (JSONArray(r).optBoolean(AUTO)) {
            pausa = true
            AlertDialog.Builder(this).setTitle(pedido.optString("titulo")).setMessage("¿Seguir justo donde quedaste?")
                .setPositiveButton("▶ Seguir") { _, _ -> orden("cargar", JSONObject().put("n", AUTO)) }
                .setNegativeButton("Empezar desde el inicio", null).setOnDismissListener { pausa = menu != null; esconderBarras() }.show()
        }
    }

    override fun onPause() {
        super.onPause()
        // Android puede cerrar REX sin avisar cuando no está a la vista: se guarda todo ya.
        if (abierto) cola.add { guardarTodo() }
        pausa = true
        soltar()
    }
    override fun onResume() { super.onResume(); pausa = menu != null }
    override fun onDestroy() {
        vivo = false
        try { hilo?.join(4000) } catch (_: InterruptedException) {}
        super.onDestroy()
    }
    @Deprecated("Android lo cambió por otro, pero este sirve en todas las versiones")
    override fun onBackPressed() { if (menu != null) cerrarMenu() else abrirMenu() }

    /* ---------------- botones ---------------- */
    private fun soltar() { tacto = 0; fisico = 0; cruzMando = 0; palos.fill(0); mando.invalidate() }
    fun tocar(b: Int, lx: Int, ly: Int, rx: Int, ry: Int) { tacto = b; palos[0] = lx; palos[1] = ly; palos[2] = rx; palos[3] = ry }

    private val teclas = mapOf(
        KeyEvent.KEYCODE_BUTTON_A to X, KeyEvent.KEYCODE_BUTTON_B to CIRCULO, KeyEvent.KEYCODE_BUTTON_X to CUADRO, KeyEvent.KEYCODE_BUTTON_Y to TRIANGULO,
        KeyEvent.KEYCODE_BUTTON_L1 to L1, KeyEvent.KEYCODE_BUTTON_R1 to R1, KeyEvent.KEYCODE_BUTTON_L2 to L2, KeyEvent.KEYCODE_BUTTON_R2 to R2,
        KeyEvent.KEYCODE_BUTTON_THUMBL to L3, KeyEvent.KEYCODE_BUTTON_THUMBR to R3, KeyEvent.KEYCODE_BUTTON_START to START, KeyEvent.KEYCODE_BUTTON_SELECT to SELECT,
        KeyEvent.KEYCODE_DPAD_UP to ARRIBA, KeyEvent.KEYCODE_DPAD_DOWN to ABAJO, KeyEvent.KEYCODE_DPAD_LEFT to IZQ, KeyEvent.KEYCODE_DPAD_RIGHT to DER)

    override fun dispatchKeyEvent(e: KeyEvent): Boolean {
        val b = teclas[e.keyCode]
        if (menu != null || b == null) {
            if (menu == null && e.keyCode == KeyEvent.KEYCODE_BUTTON_MODE) { if (e.action == KeyEvent.ACTION_UP) abrirMenu(); return true }
            return super.dispatchKeyEvent(e)
        }
        if (e.action == KeyEvent.ACTION_DOWN) { fisico = fisico or b; if (e.isFromSource(InputDevice.SOURCE_GAMEPAD)) mando.visibility = View.GONE }
        else if (e.action == KeyEvent.ACTION_UP) fisico = fisico and b.inv()
        // Atajo en mandos sin botón central: Select + Start.
        if (fisico and (SELECT or START) == SELECT or START) { soltar(); abrirMenu() }
        return true
    }
    override fun onGenericMotionEvent(e: MotionEvent): Boolean {
        if (menu != null || !e.isFromSource(InputDevice.SOURCE_JOYSTICK)) return super.onGenericMotionEvent(e)
        fun v(a: Int) = e.getAxisValue(a)
        val con = pref.getBoolean("palancas", false)
        val hx = v(MotionEvent.AXIS_HAT_X) + if (con) 0f else v(MotionEvent.AXIS_X)
        val hy = v(MotionEvent.AXIS_HAT_Y) + if (con) 0f else v(MotionEvent.AXIS_Y)
        cruzMando = (if (hx < -0.4f) IZQ else 0) or (if (hx > 0.4f) DER else 0) or (if (hy < -0.4f) ARRIBA else 0) or (if (hy > 0.4f) ABAJO else 0) or
            (if (maxOf(v(MotionEvent.AXIS_LTRIGGER), v(MotionEvent.AXIS_BRAKE)) > 0.4f) L2 else 0) or (if (maxOf(v(MotionEvent.AXIS_RTRIGGER), v(MotionEvent.AXIS_GAS)) > 0.4f) R2 else 0)
        if (con) listOf(MotionEvent.AXIS_X, MotionEvent.AXIS_Y, MotionEvent.AXIS_Z, MotionEvent.AXIS_RZ).forEachIndexed { i, a -> palos[i] = (v(a) * 32767).toInt().coerceIn(-32768, 32767) }
        mando.visibility = View.GONE
        return true
    }
    override fun dispatchTouchEvent(e: MotionEvent): Boolean {
        if (e.actionMasked == MotionEvent.ACTION_DOWN && mando.visibility != View.VISIBLE) { mando.visibility = View.VISIBLE; return true }
        return super.dispatchTouchEvent(e)
    }

    /* ---------------- piezas del menú ---------------- */
    private fun caja(c: Int, r: Int = 12, borde: Int = 0) = GradientDrawable().apply { setColor(c); cornerRadius = dp(r).toFloat(); if (borde != 0) setStroke(dp(2), borde) }
    private fun letra(t: String, tam: Float = 14f, c: Int = LETRA, fuerte: Boolean = false) = TextView(this).apply {
        text = t; textSize = tam; setTextColor(c); if (fuerte) setTypeface(typeface, android.graphics.Typeface.BOLD); setPadding(0, dp(4), 0, dp(4)) }
    private fun boton(t: String, primario: Boolean = false, f: () -> Unit) = Button(this).apply {
        text = t; isAllCaps = false; textSize = 14f; setTextColor(LETRA); background = caja(if (primario) ACENTO else PANEL); stateListAnimator = null
        minHeight = dp(46); setPadding(dp(14), dp(8), dp(14), dp(8)); setOnClickListener { f() }
        setOnFocusChangeListener { v, foco -> v.background = caja(if (primario) ACENTO else PANEL, 12, if (foco) LETRA else 0) } }
    private fun LinearLayout.mas(v: View, peso: Float = 0f): View {
        addView(v, LinearLayout.LayoutParams(if (orientation == LinearLayout.HORIZONTAL && peso > 0) 0 else if (orientation == LinearLayout.HORIZONTAL) -2 else -1, -2, peso).apply {
            if (orientation == LinearLayout.HORIZONTAL) marginEnd = dp(8) else bottomMargin = dp(8) })
        return v
    }
    private fun fila(vararg v: View) = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; v.forEach { mas(it, 1f) } }
    private fun tarjeta(f: LinearLayout.() -> Unit) = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; background = caja(0xFF1F1433.toInt(), 14); setPadding(dp(14), dp(10), dp(14), dp(6)); f() }
    private fun campo(pista: String, numero: Boolean = true) = EditText(this).apply {
        hint = pista; setTextColor(LETRA); setHintTextColor(GRIS); textSize = 16f; background = caja(0xFF120A1C.toInt(), 10); setPadding(dp(12), dp(10), dp(12), dp(10))
        inputType = if (numero) InputType.TYPE_CLASS_NUMBER else InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        imeOptions = android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI }
    private fun interruptor(t: String, puesto: Boolean, f: (Boolean) -> Unit) = Switch(this).apply { text = t; setTextColor(LETRA); textSize = 14f; isChecked = puesto; minHeight = dp(44); setOnCheckedChangeListener { _, si -> f(si) } }

    private lateinit var cuerpo: LinearLayout
    private var hoja = "partida"

    fun abrirMenu() {
        if (menu != null || !abierto) return
        pausa = true; soltar()
        val fondo = FrameLayout(this).apply { setBackgroundColor(0x99000000.toInt()); setOnClickListener { cerrarMenu() } }
        val panel = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; background = caja(FONDO, 18); isClickable = true }
        val lado = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(12), dp(12), dp(4), dp(12)) }
        lado.mas(boton("▶ Seguir", true) { cerrarMenu() })
        for ((id, n) in listOf("partida" to "💾 Partida", "trucos" to "⚡ Trucos", "ajustes" to "🚀 Rendimiento", "mando" to "🎮 Controles")) lado.mas(boton(n) { ver(id) })
        lado.mas(boton("✕ Salir") { salir() })
        panel.addView(ScrollView(this).apply { addView(lado); isVerticalScrollBarEnabled = false }, LinearLayout.LayoutParams(dp(172), -1))
        cuerpo = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(8), dp(12), dp(16), dp(16)) }
        panel.addView(ScrollView(this).apply { addView(cuerpo) }, LinearLayout.LayoutParams(0, -1, 1f))
        fondo.addView(panel, FrameLayout.LayoutParams(min(dp(760), raiz.width - dp(24)), -1, Gravity.CENTER).apply { topMargin = dp(10); bottomMargin = dp(10) })
        raiz.addView(fondo, FrameLayout.LayoutParams(-1, -1))
        menu = fondo
        ver(hoja)
    }
    private fun cerrarMenu() { menu?.let { raiz.removeView(it) }; menu = null; pausa = false; esconderBarras() }
    private fun salir() { cerrarMenu(); pausa = true; finish() }

    private fun ver(id: String) {
        hoja = id
        cuerpo.removeAllViews()
        when (id) { "partida" -> verPartida(); "trucos" -> verTrucos(); "ajustes" -> verAjustes(); else -> verMando() }
        (cuerpo.parent as? ScrollView)?.scrollTo(0, 0)
    }

    /* ---------------- partida ---------------- */
    private fun verPartida() {
        cuerpo.mas(letra("Partida", 20f, fuerte = true))
        cuerpo.mas(letra("Lo que guardas dentro del juego queda en el teléfono solo, con copias de las veces anteriores. Al salir, REX también guarda el momento exacto.", 13f, GRIS))
        val lugar = cuerpo.mas(tarjeta { mas(letra("Partidas rápidas", 15f, fuerte = true)) }) as LinearLayout
        orden("rapidas") { r ->
            val hay = JSONArray(r)
            for (n in 1..3) lugar.mas(fila(letra("Lugar $n"), boton("Guardar") {
                orden("guardar", JSONObject().put("n", n)) { avisar("Guardado en el lugar $n"); ver("partida") }
            }, boton(if (hay.optBoolean(n)) "Volver aquí" else "Vacío") {
                if (hay.optBoolean(n)) orden("cargar", JSONObject().put("n", n)) { cerrarMenu() }
            }.apply { isEnabled = hay.optBoolean(n); alpha = if (isEnabled) 1f else .5f }))
        }
        cuerpo.mas(tarjeta {
            mas(letra("Tarjeta de memoria", 15f, fuerte = true))
            mas(letra("Sirve para llevar tu partida a otro emulador o traerla.", 13f, GRIS))
            mas(fila(boton("⬆ Sacar copia") {
                startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/octet-stream").putExtra(Intent.EXTRA_TITLE, pedido.optString("id") + ".mcr"), SACAR)
            }, boton("⬇ Traer una") { startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), METER) }))
        })
        orden("discos") { r ->
            val d = JSONObject(r)
            if (d.getInt("cuantos") > 1) cuerpo.mas(tarjeta {
                mas(letra("Cambiar de disco", 15f, fuerte = true))
                for (i in 0 until d.getInt("cuantos")) mas(boton("Disco ${i + 1}" + if (i == d.getInt("puesto")) " · puesto" else "") { orden("disco", JSONObject().put("n", i)) { cerrarMenu() } })
            })
        }
        cuerpo.mas(boton("↻ Reiniciar el juego") {
            AlertDialog.Builder(this).setMessage("¿Reiniciar? Lo que no hayas guardado se pierde.").setPositiveButton("Reiniciar") { _, _ -> orden("reiniciar") { cerrarMenu() } }.setNegativeButton("No", null).show()
        })
    }
    @Deprecated("Sirve en todas las versiones")
    override fun onActivityResult(cual: Int, bien: Int, datos: Intent?) {
        super.onActivityResult(cual, bien, datos)
        val uri = datos?.data ?: return
        val tmp = File(cacheDir, "tarjeta.mcr")
        if (cual == SACAR) orden("tarjeta_sacar", JSONObject().put("ruta", tmp.path)) {
            try { contentResolver.openOutputStream(uri)!!.use { o -> tmp.inputStream().use { it.copyTo(o) } }; avisar("✓ Copia lista") } catch (e: Exception) { avisar("No pude escribir la copia") }
        }
        if (cual == METER) try {
            // Una tarjeta pesa 128 KB: nada más grande de 1 MB lo es.
            contentResolver.openInputStream(uri)!!.use { i -> val b = ByteArray(1 shl 20); var n = 0; while (n < b.size) { val k = i.read(b, n, b.size - n); if (k < 0) break; n += k }; tmp.writeBytes(b.copyOf(n)) }
            orden("tarjeta_meter", JSONObject().put("ruta", tmp.path)) { avisar("✓ Partida puesta. La anterior quedó en las copias."); cerrarMenu() }
        } catch (e: Exception) { avisar("No pude leer ese archivo") }
    }

    /* ---------------- trucos en vivo ---------------- */
    private data class Receta(val icono: String, val nombre: String, val ayuda: String)
    private val recetas = listOf(
        Receta("❤️", "Vida infinita", "Escribe la vida que ves. Si solo hay una barra, toca «No veo el número»."),
        Receta("💰", "Dinero infinito", "Escribe el dinero que tienes ahora, sin puntos ni comas."),
        Receta("🔫", "Balas infinitas", "Escribe las balas que te quedan."),
        Receta("🔢", "Otro número", "Goles, tiempo, puntos, energía… cualquier número del juego."))
    private var receta: Receta? = null
    private var ancho = 2

    private fun trucosDe(r: String): MutableList<JSONObject> { val a = JSONArray(r); return MutableList(a.length()) { a.getJSONObject(it) } }

    private fun verTrucos() {
        cuerpo.mas(letra("Trucos en vivo", 20f, fuerte = true))
        orden("resultados") { r -> if (hoja == "trucos") { if (JSONObject(r).getBoolean("empezada") && receta != null) verBusqueda(JSONObject(r)) else verInicioTrucos() } }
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
                mas(boton("🗑") { l.removeAt(i); orden("trucos_poner", JSONArray(l)) { ver("trucos") } })
            }) }
            orden("rapidas") { q -> if (JSONArray(q).optBoolean(ANTES)) cuerpo.mas(boton("↶ Volver a como estaba antes del último truco") {
                orden("cargar", JSONObject().put("n", ANTES)) { orden("trucos_poner", JSONArray(l.map { it.put("activo", false) })) { cerrarMenu() } }
            }) }
        }
    }
    /** Antes de buscar se guarda el momento, por si un truco daña algo. */
    private fun antesDeTocar() = orden("guardar", JSONObject().put("n", ANTES))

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
            cuerpo.mas(boton("🔍 Buscar", true) { v.text.toString().toLongOrNull()?.let { buscar("igual", it) } ?: avisar("Escribe un número") })
            cuerpo.mas(boton("No veo el número (es una barra)") { buscar("cambio", 0) })
            cuerpo.mas(letra("Tamaño del número. Si no aparece, prueba con otro.", 13f, GRIS))
            cuerpo.mas(fila(*listOf(1 to "Hasta 255", 2 to "Hasta 65.535", 4 to "Más grande").map { (a, t) -> boton((if (ancho == a) "● " else "") + t) { ancho = a; verBusqueda(null) } }.toTypedArray()))
        } else if (n == 0) {
            cuerpo.mas(letra("No quedó ninguno. A veces el juego guarda el número con otro tamaño o de otra forma.", 14f))
            cuerpo.mas(boton("Empezar otra vez", true) { otra() })
        } else {
            if (n > 8) {
                cuerpo.mas(letra("Paso 2. Hay $n sitios posibles. Vuelve al juego, haz que cambie (que te peguen, gasta, dispara) y regresa aquí.", 14f))
                cuerpo.mas(boton("▶ Volver al juego", true) { cerrarMenu() })
                val v = campo("Número nuevo")
                cuerpo.mas(v)
                cuerpo.mas(boton("🔍 Buscar el nuevo") { v.text.toString().toLongOrNull()?.let { buscar("igual", it) } ?: avisar("Escribe el número nuevo") })
                cuerpo.mas(letra("¿No ves el número? Di qué pasó desde la última vez:", 13f, GRIS))
                cuerpo.mas(fila(boton("⬆ Subió") { buscar("subio", 0) }, boton("⬇ Bajó") { buscar("bajo", 0) }, boton("＝ Sigue igual") { buscar("igualito", 0) }))
            } else cuerpo.mas(letra("¡Lo encontré! ${if (n == 1) "Es este:" else "Es uno de estos $n. Prueba cambiando uno por uno:"}", 14f))
            if (n <= 30) {
                val a = r!!.getInt("ancho"); val l = r.getJSONArray("lista")
                for (i in 0 until l.length()) {
                    val d = l.getJSONArray(i).getLong(0); val ahora = l.getJSONArray(i).getLong(1)
                    val v = campo("Nuevo").apply { setText(ahora.toString()) }
                    val valor = { v.text.toString().toLongOrNull() ?: ahora }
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
        cuerpo.mas(boton("← Trucos") { receta = null; orden("buscar_nuevo") { ver("trucos") } })
    }
    private fun otra() = orden("buscar_nuevo") { verBusqueda(null) }
    private fun buscar(pide: String, v: Long) {
        if (v > 4294967295L || (ancho < 4 && v >= 1L shl (8 * ancho))) return avisar("Ese número es muy grande: elige un tamaño mayor")
        orden("buscar", JSONObject().put("pide", pide).put("valor", v).put("ancho", ancho)) { orden("resultados") { verBusqueda(JSONObject(it)) } }
    }
    private fun poner(d: Long, a: Int, v: Long, luego: () -> Unit) = orden("poner", JSONObject().put("d", d).put("ancho", a).put("valor", v)) { luego() }
    /** Escribe el valor en cada cuadro y lo deja en «Mis trucos». */
    private fun fijar(nombre: String, d: Long, a: Int, v: Long) = orden("codigo", JSONObject().put("d", d).put("ancho", a).put("valor", v)) { c ->
        poner(d, a, v) { sumar(nombre, JSONObject(c).getString("codigo")) { receta = null; orden("buscar_nuevo") { ver("trucos") }; avisar("✓ «$nombre» encendido") } }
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
                        mas(fila(boton("Cambiar") { todos { dd, x -> poner(dd, a, x) {} }; avisar("Listo. Sal y entra a la pantalla del jugador para verlo.") }, boton("♾ Dejar fijo", true) {
                            val c = ArrayList<String>(); var faltan = 0
                            todos { _, _ -> faltan++ }
                            if (faltan == 0) avisar("Cambia primero algún número")
                            todos { dd, x -> orden("codigo", JSONObject().put("d", dd).put("ancho", a).put("valor", x)) { q ->
                                c.add(JSONObject(q).getString("codigo")); if (c.size == faltan) sumar("Jugador cambiado", c.joinToString("\n")) { ver("trucos") }
                            } }
                        }))
                    })
                }
            }
        })
        cuerpo.mas(sitio)
        cuerpo.mas(boton("← Trucos") { ver("trucos") })
    }
    private fun editarCodigo(cual: Int?) = orden("trucos") { r ->
        val l = trucosDe(r); val t = cual?.let { l.getOrNull(it) }
        cuerpo.removeAllViews()
        cuerpo.mas(letra(if (t == null) "⌨ Código nuevo" else "✎ Editar truco", 20f, fuerte = true))
        cuerpo.mas(letra("Sirven los códigos GameShark de PS1, uno por renglón. Deben ser de la misma versión de tu juego (América, Europa o Japón).", 13f, GRIS))
        val nombre = campo("Nombre del truco", false).apply { setText(t?.getString("nombre") ?: "") }
        val codigo = campo("800A1234 03E7", false).apply { setText(t?.getString("codigo") ?: ""); inputType = inputType or InputType.TYPE_TEXT_FLAG_MULTI_LINE; minLines = 3; gravity = Gravity.TOP }
        cuerpo.mas(nombre); cuerpo.mas(codigo)
        cuerpo.mas(boton("Guardar", true) {
            val x = (t ?: JSONObject().put("activo", true).also { l.add(it) }).put("nombre", nombre.text.toString().trim().ifEmpty { "Truco" }).put("codigo", codigo.text.toString())
            // Si el código está mal, REX lo dice y no se guarda.
            orden("trucos_poner", JSONArray(l)) { ver("trucos") }
            if (t == null) l.remove(x)
        })
        cuerpo.mas(boton("← Trucos") { ver("trucos") })
    }

    /* ---------------- rendimiento: todos los ajustes a la vista ---------------- */
    private fun ajustes() = pedido.optJSONObject("ajustes") ?: JSONObject().also { pedido.put("ajustes", it) }
    private fun verAjustes() {
        cuerpo.mas(letra("Rendimiento y gráficos", 20f, fuerte = true))
        cuerpo.mas(letra("Todo lo que REX puso en este juego. Puedes mover lo que quieras; se guarda para la próxima vez.", 13f, GRIS))
        cuerpo.mas(fila(*listOf("ahorro" to "🪶 Celular flojo", "equilibrado" to "⚖️ Equilibrado", "bonito" to "✨ Bonito").map { (c, t) ->
            boton(t, pedido.optString("calidad") == c && ajustes().length() == 0) { pedido.put("calidad", c); pedido.put("ajustes", JSONObject()); aplicar() } }.toTypedArray()))
        cuerpo.mas(interruptor("Estirar a toda la pantalla (deforma un poco)", pref.getBoolean("estirar", false)) { pref.edit().putBoolean("estirar", it).apply(); encajar() })
        if ((getSystemService(Context.POWER_SERVICE) as PowerManager).isSustainedPerformanceModeSupported)
            cuerpo.mas(interruptor("Velocidad pareja: sin bajones cuando se calienta", pref.getBoolean("fresco", false)) { pref.edit().putBoolean("fresco", it).apply(); sostener(it) })
        orden("opciones") { r ->
            val l = JSONArray(r)
            for (i in 0 until l.length()) {
                val o = l.getJSONObject(i); val id = o.getString("id"); val vs = o.getJSONArray("valores")
                val base = o.getString(pedido.optString("calidad").let { if (it == "ahorro" || it == "bonito") it else "equilibrado" })
                val hoy = ajustes().optString(id).ifEmpty { base }
                val cual = (0 until vs.length()).firstOrNull { vs.getJSONObject(it).getString("v") == hoy } ?: 0
                cuerpo.mas(tarjeta {
                    val sello = mapOf("mucho" to "🚀 ayuda mucho", "algo" to "ayuda algo", "poco" to "ayuda poco")[o.getString("ayuda")] ?: "solo se ve"
                    mas(LinearLayout(this@RexPs1).apply { gravity = Gravity.CENTER_VERTICAL; mas(letra(o.getString("nombre"), 15f, fuerte = true), 1f); mas(letra(sello, 12f, GRIS)) })
                    mas(letra(o.getString("explica"), 13f, GRIS))
                    mas(boton(vs.getJSONObject(cual).getString("t") + "  ▾") {
                        AlertDialog.Builder(this@RexPs1).setTitle(o.getString("nombre")).setSingleChoiceItems(Array(vs.length()) { vs.getJSONObject(it).getString("t") }, cual) { d, k ->
                            d.dismiss()
                            val nuevo = vs.getJSONObject(k).getString("v")
                            if (nuevo == base) ajustes().remove(id) else ajustes().put(id, nuevo)
                            aplicar()
                        }.show()
                    })
                })
            }
        }
    }
    private fun aplicar() {
        orden("ajustes", JSONObject().put("calidad", pedido.optString("calidad")).put("ajustes", ajustes())) { ver("ajustes") }
        // La página de REX lo lee al volver, para mostrar lo mismo.
        try { File(pedido.getString("datos"), "ajustes").run { mkdirs(); File(this, pedido.getString("id").replace(Regex("[\\\\/:*?\"<>|]"), "_") + ".json").writeText(JSONObject().put("calidad", pedido.optString("calidad")).put("ajustes", ajustes()).toString()) } } catch (_: Exception) {}
    }

    /* ---------------- controles ---------------- */
    private fun verMando() {
        cuerpo.mas(letra("Controles", 20f, fuerte = true))
        fun barra(t: String, clave: String, desde: Int, hasta: Int, normal: Int) = cuerpo.mas(tarjeta {
            mas(letra(t, 15f))
            mas(SeekBar(this@RexPs1).apply { max = hasta - desde; progress = pref.getInt(clave, normal) - desde; setPadding(dp(16), dp(8), dp(16), dp(12))
                setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                    override fun onProgressChanged(s: SeekBar, n: Int, yo: Boolean) { if (yo) { pref.edit().putInt(clave, n + desde).apply(); mando.rehacer() } }
                    override fun onStartTrackingTouch(s: SeekBar) {}
                    override fun onStopTrackingTouch(s: SeekBar) {}
                }) })
        })
        barra("Tamaño de los botones", "tam", 70, 140, 100)
        barra("Qué tanto se ven", "opacidad", 10, 100, 55)
        cuerpo.mas(interruptor("Vibrar al tocar", pref.getBoolean("vibrar", true)) { pref.edit().putBoolean("vibrar", it).apply() })
        cuerpo.mas(interruptor("Palancas (DualShock). Solo para juegos que las usan", pref.getBoolean("palancas", false)) { si -> pref.edit().putBoolean("palancas", si).apply(); mando.rehacer(); orden("palancas", JSONObject().put("si", si)) })
        cuerpo.mas(interruptor("⏩ Cámara rápida, sin sonido", rapido) { rapido = it })
        cuerpo.mas(letra("Con un mando Bluetooth o USB los botones de la pantalla se esconden solos. Este menú se abre con «Atrás» o con Select + Start.", 13f, GRIS))
    }

    /** Botones táctiles. Se calculan de nuevo en cada toque: así ninguno se queda pegado y se puede deslizar el dedo. */
    @SuppressLint("ViewConstructor")
    class MandoPs1(private val yo: RexPs1) : View(yo) {
        private class B(val bit: Int, val x: Float, val y: Float, val r: Float, val t: String, val c: Int = 0xFFF3EEFE.toInt())
        private var bs = listOf<B>()
        private var cx = 0f; private var cy = 0f; private var cr = 0f
        private var mx = 0f; private var my = 0f; private var mr = 0f
        private var palos = listOf<Pair<Float, Float>>(); private var pr = 0f
        private val dedoPalo = HashMap<Int, Int>()
        private val pos = FloatArray(4)
        private var bits = 0
        private val p = Paint(Paint.ANTI_ALIAS_FLAG); private val dibujo = Path(); private val rect = RectF()

        override fun onSizeChanged(w: Int, h: Int, a: Int, b: Int) = rehacer()
        fun rehacer() {
            val w = width.toFloat(); val h = height.toFloat()
            if (w == 0f) return
            val u = min(min(w, h) * 0.1f * yo.pref.getInt("tam", 100) / 100f, w / 16f)
            val conPalos = yo.pref.getBoolean("palancas", false)
            cr = 1.9f * u; cx = 2.5f * u; cy = h - (if (conPalos) 4.6f else 2.9f) * u
            val ax = w - 2.6f * u; val s = 1.25f * u; val r = 0.72f * u
            bs = listOf(B(RexPs1.X, ax, cy + s, r, "x", 0xFF7DA8FF.toInt()), B(CIRCULO, ax + s, cy, r, "o", 0xFFFF6B81.toInt()), B(CUADRO, ax - s, cy, r, "c", 0xFFFF9FE0.toInt()), B(TRIANGULO, ax, cy - s, r, "t", 0xFF59D99D.toInt()),
                B(L2, 1.4f * u, 0.9f * u, 0.7f * u, "L2"), B(L1, 3.7f * u, 0.9f * u, 0.7f * u, "L1"), B(R1, w - 3.7f * u, 0.9f * u, 0.7f * u, "R1"), B(R2, w - 1.4f * u, 0.9f * u, 0.7f * u, "R2"),
                B(SELECT, w / 2 - 1.5f * u, h - 0.7f * u, 0.5f * u, "SELECT"), B(START, w / 2 + 1.5f * u, h - 0.7f * u, 0.5f * u, "START"))
            mx = w / 2; my = 0.7f * u; mr = 0.55f * u
            pr = 1.2f * u
            palos = if (conPalos) listOf(5.2f * u to h - 1.6f * u, w - 5.2f * u to h - 1.6f * u) else emptyList()
            invalidate()
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            val i = e.actionIndex; val id = e.getPointerId(i); val x = e.getX(i); val y = e.getY(i)
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                    if (hypot(x - mx, y - my) < mr * 1.7f) { soltar(); yo.abrirMenu(); return true }
                    palos.forEachIndexed { k, q -> if (hypot(x - q.first, y - q.second) < pr * 1.3f) dedoPalo[id] = k }
                }
                MotionEvent.ACTION_CANCEL -> { soltar(); return true }
            }
            val fuera = when (e.actionMasked) { MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> id; else -> -1 }
            var b = 0
            pos.fill(0f)
            for (k in 0 until e.pointerCount) {
                val d = e.getPointerId(k)
                if (d == fuera) continue
                val px = e.getX(k); val py = e.getY(k)
                val palo = dedoPalo[d]
                if (palo != null) {
                    var dx = (px - palos[palo].first) / pr; var dy = (py - palos[palo].second) / pr
                    val m = hypot(dx, dy); if (m > 1f) { dx /= m; dy /= m }
                    pos[palo * 2] = dx; pos[palo * 2 + 1] = dy
                    continue
                }
                val dc = hypot(px - cx, py - cy)
                if (dc < cr * 1.4f) {
                    if (dc > cr * 0.2f) {
                        val s = Math.floorMod(Math.round(atan2(py - cy, px - cx) / (PI / 4)).toInt(), 8)
                        b = b or (if (s in 5..7) ARRIBA else 0) or (if (s in 1..3) ABAJO else 0) or (if (s in 3..5) IZQ else 0) or (if (s == 7 || s <= 1) DER else 0)
                    }
                    continue
                }
                // Un dedo entre dos botones vecinos pulsa los dos (combos de Dragon Ball).
                for (q in bs) if (hypot(px - q.x, py - q.y) < q.r * 1.35f) b = b or q.bit
            }
            if (fuera >= 0) dedoPalo.remove(fuera)
            if (b and bits.inv() != 0 && yo.pref.getBoolean("vibrar", true)) performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
            bits = b
            yo.tocar(b, corto(pos[0]), corto(pos[1]), corto(pos[2]), corto(pos[3]))
            invalidate()
            return true
        }
        private fun corto(f: Float) = (f * 32767).toInt()
        private fun soltar() { dedoPalo.clear(); pos.fill(0f); bits = 0; yo.tocar(0, 0, 0, 0, 0); invalidate() }

        override fun onDraw(c: Canvas) {
            val op = yo.pref.getInt("opacidad", 55) / 100f
            fun pinta(color: Int, a: Float, linea: Boolean) { p.style = if (linea) Paint.Style.STROKE else Paint.Style.FILL; p.color = color; p.alpha = (255 * a * op).toInt(); p.strokeWidth = cr * 0.045f }
            // Cruceta
            pinta(0xFF000000.toInt(), .45f, false); c.drawCircle(cx, cy, cr, p)
            for ((k, bit) in listOf(DER, ABAJO, IZQ, ARRIBA).withIndex()) {
                c.save(); c.rotate(90f * k, cx, cy)
                dibujo.rewind(); dibujo.moveTo(cx + cr * .88f, cy); dibujo.lineTo(cx + cr * .5f, cy - cr * .26f); dibujo.lineTo(cx + cr * .5f, cy + cr * .26f); dibujo.close()
                pinta(if (bits and bit != 0) ACENTO else LETRA, 1f, false); c.drawPath(dibujo, p)
                c.restore()
            }
            for (q in bs) {
                val si = bits and q.bit != 0
                if (q.t.length > 1) {
                    val an = q.r * if (q.t.length > 2) 1.9f else 1.35f
                    rect.set(q.x - an, q.y - q.r * .72f, q.x + an, q.y + q.r * .72f)
                    pinta(if (si) ACENTO else 0xFF000000.toInt(), if (si) .9f else .45f, false); c.drawRoundRect(rect, q.r * .7f, q.r * .7f, p)
                    pinta(q.c, 1f, false); p.textAlign = Paint.Align.CENTER; p.isFakeBoldText = true; p.textSize = q.r * if (q.t.length > 2) .72f else .85f
                    c.drawText(q.t, q.x, q.y + p.textSize * .36f, p)
                } else {
                    pinta(if (si) q.c else 0xFF000000.toInt(), if (si) .6f else .45f, false); c.drawCircle(q.x, q.y, q.r, p)
                    pinta(q.c, 1f, true); p.strokeWidth = q.r * .13f
                    val k = q.r * .42f
                    when (q.t) {
                        "x" -> { c.drawLine(q.x - k, q.y - k, q.x + k, q.y + k, p); c.drawLine(q.x - k, q.y + k, q.x + k, q.y - k, p) }
                        "o" -> c.drawCircle(q.x, q.y, k * 1.1f, p)
                        "c" -> c.drawRect(q.x - k, q.y - k, q.x + k, q.y + k, p)
                        else -> { dibujo.rewind(); dibujo.moveTo(q.x, q.y - k * 1.2f); dibujo.lineTo(q.x + k * 1.15f, q.y + k * .8f); dibujo.lineTo(q.x - k * 1.15f, q.y + k * .8f); dibujo.close(); c.drawPath(dibujo, p) }
                    }
                }
            }
            palos.forEachIndexed { k, q ->
                pinta(0xFF000000.toInt(), .45f, false); c.drawCircle(q.first, q.second, pr, p)
                pinta(LETRA, .9f, false); c.drawCircle(q.first + pos[k * 2] * pr * .5f, q.second + pos[k * 2 + 1] * pr * .5f, pr * .5f, p)
            }
            // Menú ☰
            pinta(0xFF000000.toInt(), .5f, false); c.drawCircle(mx, my, mr, p)
            pinta(LETRA, 1f, true); p.strokeWidth = mr * .14f
            for (k in -1..1) c.drawLine(mx - mr * .45f, my + k * mr * .33f, mx + mr * .45f, my + k * mr * .33f, p)
        }
    }
}
