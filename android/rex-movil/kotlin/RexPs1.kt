// Pantalla de PlayStation 1, PSP y PS2 dentro de REX: imagen, sonido, botones táctiles, mandos y el menú ☰ con partidas,
// trucos en vivo y ajustes. Corre en su propio proceso (:ps1). El motor es Rust (src/ps1.rs y ps1/).
// Todo lo que toca el juego pasa por el hilo del juego (`enJuego`). Firmado: CAZU
package com.cazu.rex.movil

import android.annotation.SuppressLint
import android.app.Activity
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
import android.os.SystemClock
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
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

object Ps1Nativo {
    init { System.loadLibrary("rex_movil_lib") }
    @JvmStatic external fun abrir(pedido: String, nombres: Array<String>, fds: IntArray): String
    @JvmStatic external fun superficie(s: Surface?)
    @JvmStatic external fun av(): DoubleArray
    @JvmStatic external fun cuadro(botones: Int, lx: Int, ly: Int, rx: Int, ry: Int, lleno: Int): ShortArray?
    /** Cuándo mostrar el cuadro que se va a pedir, en el reloj de System.nanoTime (0 = ya). Devuelve cuánto esperó el anterior. */
    @JvmStatic external fun hora(ns: Long): Long
    @JvmStatic external fun forzados(): Int
    /** El mismo sonido, alargado lo justo si el juego va por debajo de su velocidad (ps1/src/sonido.rs). */
    @JvmStatic external fun parejo(s: ShortArray, en: Int, caben: Int, hz: Int): ShortArray?
    @JvmStatic external fun segundo(botones: Int, lx: Int, ly: Int, rx: Int, ry: Int)
    @JvmStatic external fun orden(que: String, datos: String): String
    @JvmStatic external fun cerrar()
}

class RexPs1 : Activity(), SurfaceHolder.Callback, CasaTrucos {
    companion object {
        // Bits de libretro.
        const val X = 1; const val CUADRO = 1 shl 1; const val SELECT = 1 shl 2; const val START = 1 shl 3
        const val ARRIBA = 1 shl 4; const val ABAJO = 1 shl 5; const val IZQ = 1 shl 6; const val DER = 1 shl 7
        const val CIRCULO = 1 shl 8; const val TRIANGULO = 1 shl 9; const val L1 = 1 shl 10; const val R1 = 1 shl 11
        const val RAPIDO = 1 shl 16
        /** Lugar de paso para «Buscar lo mejor»: nunca los de la persona. */
        const val PRUEBA = 6
        /** El momento donde se midió con OpenGL, para medir Vulkan en el mismo sitio. */
        private const val MISMO = 7
        const val L2 = 1 shl 12; const val R2 = 1 shl 13; const val L3 = 1 shl 14; const val R3 = 1 shl 15
        private const val META = .7        // qué tan lleno se mantiene el sonido
        private const val AUTO = 0       // partida rápida que se guarda sola al salir
        private const val APARTE = 5     // la de antes de «Empezar desde el inicio»
        private const val SACAR = 1; private const val METER = 2
    }

    internal lateinit var pedido: JSONObject
    internal lateinit var raiz: FrameLayout
    private lateinit var imagen: SurfaceView
    internal lateinit var mando: MandoPs1
    private var menu: View? = null
    internal val pref by lazy { getSharedPreferences("ps1", Context.MODE_PRIVATE) }
    private val ui = Handler(Looper.getMainLooper())

    private val cola = ConcurrentLinkedQueue<() -> Unit>()
    @Volatile private var vivo = false
    @Volatile internal var pausa = false
    @Volatile private var enPantalla = false
    @Volatile private var rapido = false
    @Volatile private var tacto = 0          // botones de la pantalla
    @Volatile private var fisico = 0         // botones de un mando
    @Volatile private var cruzMando = 0      // cruceta/palanca de un mando
    private val palos = IntArray(4)
    /* Jugador 2 (PS1): con un solo mando, el mando es el 2 y la pantalla el 1; con dos, cada mando es uno. */
    private var fisico2 = 0; private var cruz2 = 0; private val palos2 = IntArray(4)
    private val dos get() = consola == "ps1" && pref.getBoolean("dos", false)
    private fun mandos() = InputDevice.getDeviceIds().map { InputDevice.getDevice(it) }.filter { it != null && !it.isVirtual && it.supportsSource(InputDevice.SOURCE_GAMEPAD) }.map { it!!.id }
    private fun esDos(aparato: Int): Boolean { if (!dos) return false; val l = mandos(); return aparato in l && (l.size < 2 || l.indexOf(aparato) % 2 == 1) }
    private fun mandarDos() = Ps1Nativo.segundo(fisico2 or cruz2, palos2[0], palos2[1], palos2[2], palos2[3])
    @Volatile private var abierto = false
    private var hilo: Thread? = null
    private var aspecto = 4f / 3f
    /** Con el código de pantalla ancha encendido, el juego ya dibuja para esta proporción. 0 = no. */
    private var ancha = 0f

    override fun avisar(t: String) = runOnUiThread { Toast.makeText(this, t, Toast.LENGTH_LONG).show() }

    /** Corre algo en el hilo del juego y, si se pide, devuelve el resultado a la pantalla. */
    override fun orden(que: String, datos: Any, luego: ((String) -> Unit)?) {
        if (que == "poner" || que == "trucos_poner" && datos.toString().contains("\"activo\":true")) conTruco = true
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
        rehacerTeclas()
        // Un mando que se apaga con un botón apretado no avisa que lo soltó.
        (getSystemService(Context.INPUT_SERVICE) as android.hardware.input.InputManager).registerInputDeviceListener(cambioMando, ui)
        if (pref.getBoolean("contador", false)) ponerContador(true)
        esconderBarras()
        abriendo = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER
            mas(letra(pedido.optString("titulo"), 20f, fuerte = true).apply { gravity = Gravity.CENTER }); mas(letra("Abriendo…", 15f, GRIS).apply { gravity = Gravity.CENTER })
        }.also { v ->
            raiz.addView(v, FrameLayout.LayoutParams(-1, -2, Gravity.CENTER))
            ui.postDelayed({ if (v.parent != null && !isFinishing) { v.mas(letra("Está tardando. Puedes esperar un poco más o volver.", 14f, GRIS).apply { gravity = Gravity.CENTER }); v.mas(boton("Volver a REX") { finish() }) } }, 20_000)
        }
        oirCalor()
        marcar(true) // antes de abrir el juego: si se cierra enseguida, onResume no alcanza a dejar la marca
        arrancar()
    }
    /** El nombre del juego hasta que sale su primera imagen. */
    @Volatile private var abriendo: View? = null
    private fun yaAbrio() { abriendo?.let { raiz.removeView(it) }; abriendo = null }

    private val cambioMando = object : android.hardware.input.InputManager.InputDeviceListener {
        override fun onInputDeviceAdded(id: Int) = soltar()
        override fun onInputDeviceRemoved(id: Int) = soltar()
        override fun onInputDeviceChanged(id: Int) {}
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

    private fun mirarAncha() {
        if (consola != "psp") return
        orden("trucos") { r ->
            val l = JSONArray(r)
            ancha = (0 until l.length()).map { l.getJSONObject(it) }.firstOrNull { it.optBoolean("activo") && proporcion(it.optString("nombre")) != null }?.let { proporcion(it.getString("nombre")) } ?: 0f
            encajar()
        }
    }
    /** Tamaño de la imagen: como la tele, o toda la pantalla. */
    private fun encajar() {
        val w = raiz.width; val h = raiz.height
        if (w == 0 || h == 0) return
        val lleno = pref.getBoolean("estirar", false)
        val f = if (ancha > 0) ancha else aspecto
        val (a, b) = if (lleno) w to h else if (w > h * f) (h * f).roundToInt() to h else w to (w / f).roundToInt()
        val lp = imagen.layoutParams as FrameLayout.LayoutParams
        if (lp.width != a || lp.height != b) { lp.width = a; lp.height = b; imagen.layoutParams = lp }
    }

    override fun surfaceCreated(h: SurfaceHolder) {}
    override fun surfaceChanged(h: SurfaceHolder, f: Int, w: Int, a: Int) { if (!enPantalla) { Ps1Nativo.superficie(h.surface); enPantalla = true; repintar = 3; pedirRefresco(h.surface) } }
    /** Pantallas de 90 o 120 Hz: se le pide a Android una velocidad donde los cuadros quepan parejos. */
    private fun pedirRefresco(s: Surface) { if (Build.VERSION.SDK_INT >= 30 && refresco > 0) try { if (medias) s.setFrameRate(hzMayor(), Surface.FRAME_RATE_COMPATIBILITY_DEFAULT) else s.setFrameRate(refresco, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE) } catch (_: Exception) {} }
    /** Imágenes intermedias encendidas: hace falta la pantalla a toda su velocidad. */
    @Volatile private var medias = false
    private var hzDicho = 0
    @Suppress("DEPRECATION") private val pantalla get() = windowManager.defaultDisplay
    private fun modoMayor() = pantalla.run { supportedModes.filter { it.physicalWidth == mode.physicalWidth }.maxByOrNull { it.refreshRate } ?: mode }
    private fun hzMayor() = modoMayor().refreshRate
    /** Qué pasa ahora con las imágenes intermedias: null = todavía no se sabe. */
    @Volatile private var comoVan: String? = null
    private var dichoMedias = ""
    private fun mirarComoVan(mal: Boolean) {
        val hz = hzDicho; val puede = hzMayor().roundToInt()
        comoVan = when {
            vistos < 10 || n60 < 3 -> { n60++; null }
            mal -> "La gráfica de tu celular no pudo con esto."
            inventados > 5 -> "Funcionando: se ven ${vistos + inventados} FPS ($vistos del juego y $inventados de REX)."
            hz < vistos * 1.42f && puede > hz + 5 -> "Tu pantalla está en $hz Hz aunque llega a $puede. Súbela en los ajustes del celular: Pantalla, Frecuencia de actualización."
            hz < vistos * 1.42f -> "Tu pantalla es de $hz Hz y el juego ya va a $vistos: no caben más."
            else -> "El juego no va parejo y REX no puede pintar en medio."
        }
        comoVan?.let { val clase = if (inventados > 5) "si" else it.filter { c -> !c.isDigit() }; if (clase != dichoMedias) { dichoMedias = clase; avisar(it) } }
    }
    private var n60 = 0
    private fun mirarMedias() {
        val si = consola != "ps1" && !templado && ajustes().optString("rex_medias") == "enabled"
        if (si == medias) return
        medias = si; n60 = 0; comoVan = null; dichoMedias = ""
        // Por modo y no por velocidad: es a lo que más caso le hacen los celulares.
        window.attributes = window.attributes.apply { preferredDisplayModeId = if (si) modoMayor().modeId else 0 }
        if (enPantalla) pedirRefresco(imagen.holder.surface)
    }
    @Volatile internal var refresco = 0f
    // superficie(null) espera a que termine el cuadro que se esté pintando.
    override fun surfaceDestroyed(h: SurfaceHolder) { enPantalla = false; Ps1Nativo.superficie(null) }

    /* ---------------- el juego ---------------- */
    private fun arrancar() {
        vivo = true
        hilo = Thread({ synchronized(Ps1Nativo) { jugar() } }, "rex-ps1").apply { start() }
    }

    /** Jugando con amigos: nada que salte en el tiempo, o se corta la conexión. */
    private val amigos by lazy { ajustes().has("rex_amigos") }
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
            return "REX ya no encuentra este juego. ¿Lo moviste o lo borraste? Ábrelo otra vez con «Abrir un juego» o vuelve a elegir tu carpeta."
        }
        return Ps1Nativo.abrir(pedido.toString(), nombres.toTypedArray(), fds.toIntArray())
    }

    private fun jugar() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_DISPLAY)
        val cambio = olvidarLento()
        prepararGrafica()
        val mal = abrirJuego()
        if (mal.isNotEmpty()) { if (conVulkan) sinVulkan(); runOnUiThread { fallo(mal) }; return }
        abierto = true
        if (amigos) runOnUiThread { decir("Con amigos: dentro del juego entren a multijugador / Ad Hoc. Aquí no hay cámara rápida ni partidas rápidas.", "Entendido") {} }
        if (!amigos && fase == 0 && pref.getBoolean("autoprueba", true) && !pref.contains("probado_$juego") && sinTocar()) fase = 1
        if (cambio || consola == "psp" || pref.getBoolean("modo_fresco", false) || calor) runOnUiThread { guardarAjustes(); mirarFresco() }
        val av = Ps1Nativo.av()
        val fps = av[0]; val hz = av[1].roundToInt()
        runOnUiThread { aspecto = av[2].toFloat(); refresco = fps.toFloat(); if (enPantalla) pedirRefresco(imagen.holder.surface); encajar(); mirarAncha(); mirarMedias(); ofrecerSeguir() }
        val minimo = AudioTrack.getMinBufferSize(hz, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_16BIT)
        val pista = AudioTrack.Builder()
            .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
            .setAudioFormat(AudioFormat.Builder().setSampleRate(hz).setEncoding(AudioFormat.ENCODING_PCM_16BIT).setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build())
            .setBufferSizeInBytes(maxOf(minimo, (hz / fps * 16).toInt() * 4)).setTransferMode(AudioTrack.MODE_STREAM).build()
        // Empieza con 8 cuadros de sonido guardado y sube hasta 16 solo si se oye algún corte: más guardado, más tarde suena.
        pista.setBufferSizeInFrames(maxOf(minimo / 4, (hz / fps * 8).toInt()))
        var caben = pista.bufferSizeInFrames; var huecos = 0; var alarga = 0
        val cuadroNs = (1e9 / fps).toLong()
        // Android 12+: se le dice cuánto tarda cada cuadro para que suba la velocidad del procesador a tiempo.
        var pista2 = if (Build.VERSION.SDK_INT >= 31) try {
            getSystemService(PerformanceHintManager::class.java)?.createHintSession(intArrayOf(Process.myTid()), cuadroNs)
        } catch (e: Exception) { null } else null
        pista.play(); runOnUiThread { pedirSonido() }
        val cadaCuanto = fps * if (consola == "ps1") 180 else 300; var autoEn = 0
        var desde = System.nanoTime(); var nDesde = 0; var muestras = 0; var lentos = 0; var peor = 0; var sumaV = 0L; var segV = 0
        var forzados = Ps1Nativo.forzados(); var tras = 0; var escritos = 0L; var n = 0; var siguiente = System.nanoTime(); var medio = cuadroNs.toDouble(); var callados = 0; var guardadoEn = 0; var revisiones = 0
        while (vivo) {
            while (true) { val t = cola.poll() ?: break; t() }
            // De vuelta de otra app la pantalla está en negro: unos cuadros para que se vea dónde iba.
            if (pausa && repintar > 0 && enPantalla && !preguntando) { repintar--; Ps1Nativo.cuadro(0, 0, 0, 0, 0, 50); continue }
            if (pausa) { if (pista.playState == AudioTrack.PLAYSTATE_PLAYING) pista.pause(); huecos = pista.underrunCount; Thread.sleep(15); siguiente = System.nanoTime(); desde = siguiente; nDesde = n; muestras = 0; lentos = 0; dejarNucleos(); continue }
            if (pista.playState != AudioTrack.PLAYSTATE_PLAYING) pista.play()
            val en = escritos - (pista.playbackHeadPosition.toLong() and 0xFFFFFFFFL)
            val toques = tacto; val rapido = !amigos && (rapido || toques and RAPIDO != 0)
            // Alargado, el sonido parece lleno: al núcleo se le dice que va corto, para que salte imágenes si lo tiene permitido.
            val lleno = if (rapido) 100 else if (alarga > 0) 20 else (en.coerceIn(0, caben.toLong()) * 100 / (caben * META)).toInt().coerceAtMost(100)
            // La imagen va con el reloj, corregido por cuánto sonido queda: Android lo saca a empujones de 20 ms.
            // Tras un tirón se recuperan hasta 4 cuadros sin esperar; si no, el sonido se corta.
            siguiente = maxOf(siguiente + (medio * (1 + if (callados > 8) 0.0 else ((en.toDouble() / caben - META) * .1).coerceIn(-.05, .05))).toLong(), System.nanoTime() - (medio * 4).toLong())
            Ps1Nativo.hora(if (rapido) 0 else siguiente)
            val t0 = System.nanoTime()
            val s = Ps1Nativo.cuadro((if (n / 3 % 2 == 0) toques else toques and repite.inv()) and 0xFFFF or fisico or cruzMando or (if (rapido) RAPIDO else 0) or combo.cuadro(toques or fisico or cruzMando, palos[0], rapido), palos[0], palos[1], palos[2], palos[3], lleno) ?: ShortArray(0)
            val dormido = Ps1Nativo.hora(0)
            // PS2 cargando: el juego no toca la imagen y Play! se quedaba sin volver. Esos cuadros van a toda, sin contar para el ritmo.
            val cargando = Ps1Nativo.forzados().let { f -> (f != forzados).also { forzados = f } }
            if (Build.VERSION.SDK_INT >= 31) pista2?.reportActualWorkDuration(maxOf(1, System.nanoTime() - t0 - dormido))
            // Al soltar ⏩ el sonido está vacío: se llena de una vez.
            if (rapido) siguiente = System.nanoTime() - (medio * 4).toLong()
            else if (cargando) { tras = 4; siguiente = System.nanoTime(); callados = 0; if (s.isNotEmpty()) escritos += maxOf(0, pista.write(s, 0, s.size, AudioTrack.WRITE_NON_BLOCKING)) / 2 }
            else {
                // Un cuadro repetido no se muestra, pero dura lo mismo.
                val falta = siguiente - System.nanoTime(); if (falta > 0) java.util.concurrent.locks.LockSupport.parkNanos(minOf(falta, 100_000_000))
                // Cuánto juego trae cada cuadro lo dice su sonido: hay juegos de 30, 50 y 60.
                if (s.isEmpty()) { if (++callados > 8) medio = cuadroNs.toDouble() }
                else {
                    // El primer cuadro tras una carga trae sonido de más: no cuenta para el ritmo.
                    if (tras > 0) tras-- else medio = (medio + (s.size / 2 * 1e9 / hz / (callados + 1) - medio) * .05).coerceIn(5e6, 1e8); callados = 0
                    val queda = escritos - (pista.playbackHeadPosition.toLong() and 0xFFFFFFFFL)
                    val d = Ps1Nativo.parejo(s, queda.coerceIn(0, caben.toLong()).toInt(), caben, hz) ?: s
                    alarga = if (d.size > s.size) 12 else maxOf(0, alarga - 1)
                    pista.write(d, 0, d.size); escritos += d.size / 2 }
            }
            // La tarjeta de memoria se revisa cada 3 segundos: si el juego guardó, queda en el teléfono.
            muestras += s.size / 2
            if (rapido || cargando) huecos = pista.underrunCount
            if (rapido) { muestras = 0; lentos = 0; velocidad = 0; desde = t0; nDesde = n }
            if (t0 - desde >= 1_000_000_000L) {
                segundos++   // solo juego de verdad: ni pausas, ni ⏩, ni segundo plano
                // La velocidad de verdad la dice el sonido: cuánto juego hubo en este segundo.
                val v = (muestras * 1e9 / (t0 - desde) / hz * 100).roundToInt(); muestras = 0; velocidad = min(v, 100)
                val u = pista.underrunCount
                if (u > huecos && tras == 0 && v >= 50 && n > fps * 3 && caben < pista.bufferCapacityInFrames) { pista.setBufferSizeInFrames(caben + (hz / fps * 2).toInt()); caben = pista.bufferSizeInFrames; android.util.Log.i("rex", "sonido: ${u - huecos} cortes, ahora caben $caben, velocidad $v") }
                huecos = u
                // Para el puntaje del celular: cómo va de verdad, sin el arranque ni las cargas.
                if (n > fps * 20 && v >= 5 && tras == 0) { sumaV += velocidad; if (++segV == 60) anotarVelocidad(sumaV, segV) }
                val midiendo = n > fps * 20 && tras == 0 && !rapido && probarNucleos(velocidad)
                if (midiendo) lentos = 0 else if (n > fps * 20 && v in 5..94) { peor = if (lentos == 0) v else min(peor, v); if (++lentos == 1) toma = RexLento.tomar() else if (lentos == 6) { porQue(); lentos = -10; val x = peor; runOnUiThread { aliviar(x) } } } else if (lentos > 0) lentos = 0 else if (lentos < 0) lentos++
                val p = JSONObject(Ps1Nativo.orden("pintados", "{}")).let { inventados = it.optInt("m"); malMedias = it.optBoolean("mal"); it.optLong("n") }
                if (medias) { val hz = pantalla.refreshRate.roundToInt(); if (hz != hzDicho) { hzDicho = hz; Ps1Nativo.orden("hz", """{"n":$hz}""") } } else inventados = 0
                vistos = ((p - pintados) * 1e9 / (t0 - desde)).roundToInt(); pintados = p; desde = t0; nDesde = n
                if (medias && !rapido) mirarComoVan(malMedias)
                // Solo cuenta el juego de verdad; si en 2 minutos no hubo un hueco, queda para otra vez.
                if (fase != 0 && tras == 0 && !rapido && ensayo == 0) { if (++segPrueba > 120) fase = 0 else if (segPrueba >= 45) runOnUiThread { probarSolo() } }
                if (retroceder() && fase == 0 && sonda == null && !rapido && !preguntando && tras == 0 && ++reloj - tomadoEn >= 15) {
                    tomadoEn = reloj
                    Ps1Nativo.orden("retro_tomar", JSONObject().put("s", reloj).put("mb", topeRetro).toString())
                }
                if (consola == "psp" && n > fps * 8 && !midiendo) { if (ensayo == 0) saltarSiHaceFalta(v); if (!saltando && (!templado || ensayo > 0)) subirReloj(v, vistos); if (ensayo > 0) lentos = 0 }
                if (p > 0 && abriendo != null) runOnUiThread { yaAbrio() } }
            // PSP y PS2 trabajan en varios hilos propios: ya en marcha, se les da prioridad de juego a los que más trabajan.
            if (n == 600) runOnUiThread { if (!isFinishing) trucos.adelantar { mostrarRayo() } }
            if (n == 180 || n == 1800) { pista2 = apurar(pista2, cuadroNs); if (pref.getString(notaNucleos, "") == "si") nucleos(true) }
            jugados = n
            // Por si el juego o el celular se apagan: cada pocos minutos, sin frenar. En PS2 se notaría: ahí, al abrir el menú.
            if (consola != "ps2" && !rapido && n - autoEn >= cadaCuanto) { autoEn = n; guardarTodo(true) }
            if (++n - guardadoEn >= fps * 3) {
                guardadoEn = n
                if (++revisiones % 5 == 0) runOnUiThread { mirarMemoria() }
                val r = JSONObject(Ps1Nativo.orden("tarjeta", "{}"))
                if (r.optBoolean("guardo")) conPartida = true
                if (r.optBoolean("guardo")) avisar("Partida guardada")
                else if (r.has("error")) avisar(r.getString("error"))
                val dice = JSONObject(Ps1Nativo.orden("aviso", "{}"))
                if (dice.optBoolean("cerro")) {
                    vivo = false; roto = true
                    if (conVulkan) sinVulkan()
                    val pronto = if (n < fps * 20) " Puede que el archivo esté incompleto: bájalo otra vez." else ""
                    val motivo = if (dice.isNull("aviso")) "" else dice.getString("aviso") + " "
                    runOnUiThread { fallo("${motivo}Lo que guardaste sigue ahí. Ábrelo otra vez. ${if (consola == "ps2") "Si vuelve a pasar, cierra las otras apps antes de jugar." else "Si vuelve a pasar, elige «Celular flojo» en Calidad."}$pronto", "El juego se cerró") }
                }
            }
        }
        if (Build.VERSION.SDK_INT >= 31) pista2?.close()
        pista.release()
        anotarVelocidad(sumaV, segV)
        // Si se cerró solo, ese momento está dañado: «Seguir» se queda con el anterior.
        if (roto) Ps1Nativo.orden("tarjeta", "{}") else guardarTodo()
        Ps1Nativo.cerrar()
    }
    /** Deja la velocidad media de este juego donde la lee celular.rs. Menos de un minuto no dice nada. */
    private fun anotarVelocidad(suma: Long, segundos: Int) {
        if (segundos < 60) return
        try {
            val f = java.io.File(filesDir.parentFile, "medidas.json")
            val j = try { JSONObject(f.readText()) } catch (e: Exception) { JSONObject() }
            j.put("$consola|${pedido.optString("titulo")}", JSONObject().put("v", suma / segundos).put("s", segundos))
            val nuevo = java.io.File(f.path + ".tmp"); nuevo.writeText(j.toString()); nuevo.renameTo(f)
        } catch (e: Exception) {}
    }
    /* «REX se ajusta solo»: si el juego va lento, baja un solo ajuste, lo dice y se puede deshacer. Nunca sube solo. */
    private val PASOS get() = when (consola) {
        "psp" -> listOf("rex_medias" to listOf("enabled", "disabled"), "rex_luz" to listOf("5", "4", "3", "2", "1", "0"), "rex_reflejos" to listOf("2", "1", "0"), "rex_detalle" to listOf("3", "2", "1", "0"), "rex_escalado" to listOf("enabled", "disabled"), "internal_resolution" to listOf("1920x1088", "1440x816", "960x544", "480x272"), "texture_scaling_level" to listOf("3x", "2x", "disabled"),
            "auto_frameskip" to listOf("disabled", "enabled"), "frameskip" to listOf("disabled", "1", "2"), "lower_resolution_for_effects" to listOf("disabled", "Safe", "Balanced"), "depth_raster" to listOf("auto", "low", "off"))
        "ps2" -> listOf("rex_medias" to listOf("enabled", "disabled"), "rex_luz" to listOf("5", "4", "3", "2", "1", "0"), "rex_reflejos" to listOf("2", "1", "0"), "rex_detalle" to listOf("3", "2", "1", "0"), "rex_escalado" to listOf("enabled", "disabled"), "res_multi" to listOf("4x", "2x", "1x"))
        else -> listOf("rex_luz" to listOf("5", "4", "3", "2", "1", "0"), "rex_reflejos" to listOf("2", "1", "0"), "rex_detalle" to listOf("3", "2", "1", "0"), "rex_escalado" to listOf("enabled", "disabled"), "neon_enhancement_enable" to listOf("enabled", "disabled"), "gpu_thread_rendering" to listOf("auto", "enabled"), "frameskip_type" to listOf("disabled", "auto", "auto_threshold"))
    }
    @Volatile private var roto = false
    @Volatile private var aLaVista = true
    private class Nivel(val nombre: String, val calidad: String, vararg val mas: Pair<String, String>)
    /** De lo más detallado a lo más sencillo. */
    private fun detalles() = when (consola) {
        "psp" -> listOf(Nivel("Ultra HD: resolución ×4 y texturas HD", "bonito", "internal_resolution" to "1920x1088", "texture_scaling_level" to "2x", "rex_nitidez" to "100"),
            Nivel("Full HD: resolución ×3 y texturas HD", "bonito", "texture_scaling_level" to "2x", "rex_nitidez" to "100"),
            Nivel("Resolución ×3", "bonito", "rex_nitidez" to "100"), Nivel("Resolución doble y texturas HD", "equilibrado", "texture_scaling_level" to "2x", "rex_nitidez" to "100"),
            Nivel("Resolución doble", "equilibrado", "rex_nitidez" to "100"))
        "ps2" -> listOf(Nivel("Ultra HD: resolución ×4", "bonito", "res_multi" to "4x", "rex_nitidez" to "100"), Nivel("Resolución doble", "bonito", "rex_nitidez" to "100"), Nivel("Imagen más nítida", "equilibrado", "rex_nitidez" to "100"))
        else -> listOf(Nivel("Resolución doble", "bonito"))
    }
    /** Corre el mismo momento con cada calidad, sin freno, y se queda con la más bonita que le sobre fuerza. */
    private fun niveles() = listOf(Nivel("Bonito", "bonito"), Nivel("Equilibrado", "equilibrado"), Nivel("Celular flojo", "ahorro"))
    /** `sola`: la prueba de la primera vez. `vulkan`: con Vulkan, medir solo ese nivel en el mismo momento que con OpenGL. */
    private fun buscarMejor(detalle: Boolean = false, sola: Boolean = false, vulkan: Int = -1) {
        cerrarMenu(); pausa = true; cancelado = false
        val letrero = if (sola) "REX está ajustando este juego a tu celular (solo la primera vez). Toca para dejarlo para después" else if (detalle) "Mirando cuánto detalle aguanta tu celular…" else "Buscando lo mejor para tu celular…"
        val t = letra(letrero, 16f, fuerte = true).apply { background = caja(FONDO); setPadding(dp(18), dp(12), dp(18), dp(12)); gravity = Gravity.CENTER; maxWidth = dp(520) }
        val v = FrameLayout(this).apply { if (sola) setOnClickListener { cancelado = true }; addView(t, FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = dp(24) }) }
        raiz.addView(v, FrameLayout.LayoutParams(-1, -1))
        if (sola) sonda = v
        val nombres = if (detalle) detalles() else if (vulkan >= 0) listOf(niveles()[vulkan]) else niveles()
        val probarGrafica = sola && vulkan < 0 && puedeElegirGrafica()
        // Lo que no cambia la velocidad (idioma, pantalla…) se queda como lo tenía la persona.
        val propios = JSONObject().also { q -> for (k in listOf("language", "widescreen", "cache_iso", "locked_cpu_speed", "ee_velocidad", "bios", "region", "rex_vivos", "rex_medias", "rex_grafica")) if (ajustes().has(k)) q.put(k, ajustes().get(k)) }
        cola.add {
            guardarTodo()
            val fps = Ps1Nativo.av()[0]
            fun orden(q: String, d: JSONObject) = JSONObject(Ps1Nativo.orden(q, d.toString())).optString("error")
            fun suyos(c: Nivel) = JSONObject(propios.toString()).also { q -> c.mas.forEach { (k, v) -> q.put(k, v) } }
            fun poner(c: Nivel) = orden("ajustes", JSONObject().put("calidad", c.calidad).put("ajustes", suyos(c)))
            var error = orden("guardar", JSONObject().put("n", PRUEBA)); var mejor: Nivel? = null; var va = 0
            // Sin saber qué dibuja de verdad el núcleo, no se prueba Vulkan.
            val medirGrafica = probarGrafica && JSONObject(Ps1Nativo.orden("pintados", "{}")).has("vk")
            if (error.isEmpty() && medirGrafica) orden("guardar", JSONObject().put("n", MISMO))
            fun sigue() = vivo && aLaVista && !cancelado
            if (error.isEmpty()) for ((i, c) in nombres.withIndex()) {
                if (!sigue()) break
                if (!sola) runOnUiThread { t.text = "Probando ${i + 1} de ${nombres.size}: ${c.nombre}" }
                poner(c); error = orden("cargar", JSONObject().put("n", if (vulkan >= 0) MISMO else PRUEBA)); if (error.isNotEmpty()) break
                // Un segundo para que se acomode, y se miden hasta 5.
                val t1 = System.nanoTime(); var k = 0
                while (k++ < fps && sigue() && System.nanoTime() - t1 < 2_000_000_000L) Ps1Nativo.cuadro(RAPIDO, 0, 0, 0, 0, 50)
                val t0 = System.nanoTime(); var m = 0L
                while (sigue() && System.nanoTime() - t0 < 5_000_000_000L) m += (Ps1Nativo.cuadro(RAPIDO, 0, 0, 0, 0, 50)?.size ?: 0) / 2
                va = (m * 1e11 / Ps1Nativo.av()[1] / (System.nanoTime() - t0)).roundToInt()
                if (!sigue()) break
                mejor = c
                if (va >= 115) break
                // Pidieron más detalle, no más lentitud: si nada cabe, queda como estaba.
                if (detalle) mejor = null
            }
            // Lo que dice el núcleo: puede haber pasado solo a OpenGL.
            val dibuja = if (vulkan >= 0) JSONObject(Ps1Nativo.orden("pintados", "{}")) else null
            val otro = orden("cargar", JSONObject().put("n", PRUEBA)); if (error.isEmpty()) error = otro
            Ps1Nativo.orden("borrar_rapida", JSONObject().put("n", PRUEBA).toString())
            // A medias se guarda: la próxima vez se compara con el mismo momento.
            if (vulkan >= 0 && (mejor != null || error.isNotEmpty())) Ps1Nativo.orden("borrar_rapida", JSONObject().put("n", MISMO).toString())
            runOnUiThread {
                raiz.removeView(v); sonda = null; pausa = parado()
                if (cancelado) { mejor = null; guardarAjustes(); return@runOnUiThread }
                // Sin el momento de antes no hay cómo comparar: se queda con OpenGL y no lo intenta en cada apertura.
                if (vulkan >= 0 && error.isNotEmpty()) pref.edit().putBoolean("vk_ya_$juego", true).apply()
                if (vulkan >= 0) { guardarAjustes(); if (mejor != null && error.isEmpty() && dibuja?.has("vk") == true) elegirGrafica(dibuja.optBoolean("vk"), va); return@runOnUiThread }
                // A medias (la persona salió) o sin poder probar: todo queda como estaba.
                val c = mejor
                if (c == null) {
                    guardarAjustes()
                    if (error.isNotEmpty()) avisar(error) else if (detalle && va > 0) decir("Con más detalle, este juego se pondría lento en tu celular. Lo dejé como estaba.", "Entendido") {}
                    return@runOnUiThread
                }
                if (error.isNotEmpty()) { avisar(error); guardarAjustes(); return@runOnUiThread }
                val graf = pasajeros["rex_grafica"]
                pedido.put("calidad", c.calidad).put("ajustes", suyos(c)); pasajeros.clear(); noBajar.clear(); if (graf != null) pasajeros["rex_grafica"] = graf; guardarAjustes()
                // A medias no: `mejor` de una prueba cortada no cuenta como probado.
                if (vivo && aLaVista) {
                    pref.edit().putBoolean("probado_$juego", true).apply()
                    if (medirGrafica) pref.edit().putString("va_${juego}_opengl", "$va ${niveles().indexOfFirst { it.calidad == c.calidad }}").apply()
                }
                val n = c.nombre
                decir(if (va >= 115) "Listo: «$n». A tu celular le sobra fuerza con este juego." else "Listo: «$n». Es lo más liviano; si algo va lento, REX lo irá ajustando.", "Entendido") {}
            }
        }
    }
    /* ---------------- la primera vez, REX prueba solo ---------------- */
    private val juego get() = "${consola}_${pedido.optString("motor")}_${limpio()}"
    /** 0 = nada pendiente, 1 = probar calidades, 2 = probar Vulkan. */
    @Volatile internal var fase = 0
    private var segPrueba = 0
    @Volatile private var cancelado = false
    private var sonda: View? = null
    private var ultimoToque = 0L
    @Volatile private var conVulkan = false
    private fun puedeElegirGrafica() = consola == "psp" && pedido.optString("motor") == "rex" && ajustes().optString("rex_grafica") != "vulkan" &&
        !pref.getBoolean("gmano_$juego", false) && !pref.getBoolean("vk_no_$juego", false) && !pref.getBoolean("vk_ya_$juego", false)
    /** La gráfica solo cambia al abrir: se deja puesta antes. */
    private fun prepararGrafica() {
        if (amigos || consola != "psp" || pedido.optString("motor") != "rex") return
        // Quedó la marca: con Vulkan, el juego se cerró.
        if (pref.getBoolean("vk_abierto_$juego", false)) sinVulkan()
        if (pref.getBoolean("vk_no_$juego", false)) { if (pref.getBoolean("vk_rex_$juego", false)) ajustes().put("rex_grafica", "opengl"); return }
        if (pref.getBoolean("autoprueba", true) && pref.contains("va_${juego}_opengl") && puedeElegirGrafica()) {
            fase = 2; pasajeros["rex_grafica"] = "opengl"; ajustes().put("rex_grafica", "vulkan")
        }
        conVulkan = ajustes().optString("rex_grafica") == "vulkan" && (fase == 2 || pref.getBoolean("vk_rex_$juego", false))
        marcarVulkan(true)
    }
    private fun marcarVulkan(si: Boolean) { if (conVulkan) pref.edit().putBoolean("vk_abierto_$juego", si).commit() }
    /** Vulkan no le sirve a este juego: OpenGL para siempre. */
    private fun sinVulkan() { conVulkan = false; pref.edit().putBoolean("vk_no_$juego", true).putBoolean("vk_abierto_$juego", false).commit() }
    /** ¿Está todo como viene con la calidad elegida? La página manda todos los ajustes, cambiados o no. */
    private fun sinTocar(): Boolean {
        val l = JSONArray(Ps1Nativo.orden("opciones", "{}"))
        val base = pedido.optString("calidad").let { if (it == "ahorro" || it == "bonito") it else "equilibrado" }
        val ops = (0 until l.length()).map { l.getJSONObject(it) }.associate { it.getString("id") to it.getString(base) }
        return ajustes().keys().asSequence().all { ops[it] == ajustes().optString(it) }
    }
    private fun probarSolo() {
        if (fase == 0 || parado() || templado || isFinishing) return
        if (tacto or fisico or cruzMando != 0 || palos.any { it != 0 } || SystemClock.uptimeMillis() - ultimoToque < 1500) return
        val f = fase; fase = 0
        if (f == 1) return buscarMejor(sola = true)
        val nivel = pref.getString("va_${juego}_opengl", "")!!.substringAfter(' ').toIntOrNull()
        if (nivel != null && nivel in niveles().indices) buscarMejor(sola = true, vulkan = nivel)
    }
    /** Se queda con Vulkan solo si da 5 % o más; en empate, OpenGL. */
    private fun elegirGrafica(dibujaVulkan: Boolean, va: Int) {
        val antes = pref.getString("va_${juego}_opengl", "")!!.substringBefore(' ').toIntOrNull() ?: return
        val gana = dibujaVulkan && va >= antes * 1.05
        pref.edit().putBoolean("vk_ya_$juego", true).putBoolean("vk_rex_$juego", gana).apply()
        pasajeros.remove("rex_grafica")
        ajustes().put("rex_grafica", if (gana) "vulkan" else "opengl"); guardarAjustes()
        if (!gana) return
        decir("En este juego tu celular va mejor de otra forma (Vulkan). REX la dejó puesta.", "Deshacer") {
            marcarVulkan(false); conVulkan = false; pref.edit().putBoolean("vk_rex_$juego", false).apply()
            ajustes().put("rex_grafica", "opengl"); guardarAjustes(); avisar("Vuelve a lo de antes la próxima vez que abras el juego.")
        }
    }

    /* ---------------- retroceder ---------------- */
    /** Segundos jugados, solo para esto: el de los logros se reinicia al salir. */
    @Volatile private var reloj = 0
    @Volatile private var tomadoEn = 0
    @Volatile private var sinMemoria = false
    private fun retroceder() = consola == "psp" && !amigos && !sinMemoria && pref.getBoolean("retroceder", false)
    /** 1/16 de la memoria del celular, entre 48 y 256 MB. */
    private val topeRetro by lazy {
        val m = android.app.ActivityManager.MemoryInfo().also { (getSystemService(Context.ACTIVITY_SERVICE) as android.app.ActivityManager).getMemoryInfo(it) }
        ((m.totalMem shr 20) / 16).toInt().coerceIn(48, 256)
    }
    private fun hace(s: Int) = if (s < 5) "Hace un momento" else if (s < 60) "Hace $s segundos" else if (s % 60 == 0) "Hace ${s / 60} ${if (s == 60) "minuto" else "minutos"}" else "Hace ${s / 60} min ${s % 60} s"
    private fun verRetroceder(momentos: List<Int>) {
        val lista = momentos.sortedDescending()
        cuadro().setTitle("Retroceder").setItems(lista.map { hace(reloj - it) }.toTypedArray()) { _, k ->
            val s = lista[k]
            orden("retro_volver", JSONObject().put("s", s)) { reloj = s; tomadoEn = s; cerrarMenu() }
        }.show()
    }

    /* ---------------- modo fresco ---------------- */
    @Volatile private var templado = false
    @Volatile private var calor = false
    private var noPorCalor = false
    private var avisoCalor = false
    private var oyenteCalor: Any? = null
    /** Android ya frena fuerte: ahí sí se baja todo. Antes de eso, solo lo que no quita imágenes ni deja borroso. */
    @Volatile private var grave = false
    private val yaEnfrio = Runnable { calor = false; grave = false; mirarFresco() }
    private fun oirCalor() {
        if (Build.VERSION.SDK_INT < 29) return
        val o = PowerManager.OnThermalStatusChangedListener { estado ->
            if (estado >= PowerManager.THERMAL_STATUS_MODERATE) { ui.removeCallbacks(yaEnfrio); if (!noPorCalor) {
                calor = true; val antes = grave; grave = grave || estado >= PowerManager.THERMAL_STATUS_SEVERE
                if (templado && grave != antes) guardarAjustes()
                mirarFresco() } }
            else if (calor) { ui.removeCallbacks(yaEnfrio); ui.postDelayed(yaEnfrio, 60_000) }
        }
        (getSystemService(Context.POWER_SERVICE) as PowerManager).addThermalStatusListener(mainExecutor, o)
        oyenteCalor = o
    }
    /** Pone o quita lo del modo fresco. Va encima de los ajustes, sin tocarlos (ver guardarAjustes). */
    private fun mirarFresco() {
        if (!abierto || isFinishing) return
        val si = pref.getBoolean("modo_fresco", false) || calor
        if (si != templado) {
            templado = si
            sostener(si || pref.getBoolean("fresco", false))
            saltando = false; bajon = 0; enEso = 0
            guardarAjustes()
            // Nunca saltar cuadros solo por calor: con el juego al 100 % deja 15 FPS donde había 30. Lo decide saltarSiHaceFalta.
            if (consola == "psp") orden("saltar", JSONObject().put("si", false))
        }
        if (calor && !avisoCalor && !pref.getBoolean("modo_fresco", false) && bajaAlgo()) {
            avisoCalor = true
            decir("Tu celular se está calentando: REX bajó un poco la imagen.", "Deshacer") { noPorCalor = true; calor = false; grave = false; mirarFresco() }
        }
    }
    private fun resolucion() = ajustes().optString("internal_resolution").ifEmpty { when (pedido.optString("calidad")) { "ahorro" -> "480x272"; "bonito" -> "1440x816"; else -> "960x544" } }
    private fun fondo() = if (grave || pref.getBoolean("modo_fresco", false) || resolucion() == "480x272") "480x272" else "960x544"
    private fun bajaAlgo() = consola != "psp" || fondo() != resolucion() || ajustes().optString("rex_medias") == "enabled"
    private fun encima() = when (consola) {
        "psp" -> mapOf("rex_medias" to "disabled", "internal_resolution" to fondo(), "auto_frameskip" to "enabled", "frameskip" to "1")
        "ps2" -> mapOf("rex_medias" to "disabled", "res_multi" to "1x")
        else -> mapOf("neon_enhancement_enable" to "disabled")
    }
    private val sesion = System.currentTimeMillis()
    /** Lo que REX bajó solo en esta sesión, con lo que había antes. */
    internal val pasajeros = HashMap<String, String>()
    private val noBajar = HashSet<String>()
    private var yaAvise = false
    /* PSP: hay juegos que piden más procesador del que traía la consola. El emulador va al 100 % y aun así dibujan pocas
       imágenes: ahí no sirve bajar la calidad, sino subirle la velocidad a la PSP. Solo se queda si de verdad se ve mejor. */
    private val RELOJES = listOf("444MHz", "555MHz", "666MHz", "777MHz", "999MHz")
    private val notaReloj get() = "reloj_${consola}_${limpio()}"
    @Volatile private var ensayo = 0
    @Volatile private var relojListo = false
    @Volatile private var saltando = false
    private var bajon = 0; private var descanso = 10; private var enEso = 0
    /** Saltar cuadros tapa que el celular no alcanza: solo se enciende si va lento, y cada tanto se prueba sin eso. */
    private fun saltarSiHaceFalta(va: Int) {
        fun poner(si: Boolean) { saltando = si; bajon = 0; enEso = 0; Ps1Nativo.orden("saltar", """{"si":$si}""") }
        enEso++
        if (saltando) { if (enEso >= descanso) { descanso = min(descanso * 2, 160); poner(false) }; return }
        if (enEso > 60) descanso = 10
        if (va !in 5..92) { bajon = 0; return }
        if (++bajon < 3) return
        // Ya se probó sin saltar y sigue sin alcanzar: además se baja un ajuste.
        if (descanso > 10) runOnUiThread { aliviar(va) }
        poner(true)
    }
    private fun ardiendo() = Build.VERSION.SDK_INT >= 29 && (getSystemService(Context.POWER_SERVICE) as PowerManager).currentThermalStatus >= PowerManager.THERMAL_STATUS_SEVERE
    private var flojos = 0; private var sumaFps = 0; private var sumaVa = 0; private var antesFps = 0.0
    private fun subirReloj(va: Int, fps: Int) {
        if (ensayo > 0) {
            // Los dos primeros segundos se acomoda; después se mide.
            if (ensayo-- <= 4) { sumaFps += fps; sumaVa += va }
            if (ensayo == 0) { val a = antesFps; val d = sumaFps / 4.0; val v = sumaVa / 4; sumaFps = 0; runOnUiThread { decidirReloj(a, d, v) } }
            return
        }
        if (relojListo) return
        // Los juegos normales van a 30 o 60. Si REX ya subió y sirvió, sigue mientras gane.
        if (va >= 95 && fps in 3..(if (pref.contains(notaReloj)) 50 else 25)) { flojos++; sumaFps += fps } else { flojos = 0; sumaFps = 0 }
        if (flojos < 4 || ardiendo()) return
        antesFps = sumaFps / 4.0; flojos = 0; sumaFps = 0; sumaVa = 0
        runOnUiThread { probarReloj() }
    }
    private fun probarReloj() {
        if (!pref.getBoolean("solo", true) || pausa || isFinishing) return
        val hoy = ajustes().optString("locked_cpu_speed")
        val otro = RELOJES.getOrNull(RELOJES.indexOf(hoy) + 1)
        // Si la persona eligió una velocidad, se respeta.
        if (otro == null || "locked_cpu_speed" in noBajar || (hoy.isNotEmpty() && hoy != "disabled" && !pref.contains(notaReloj))) { relojListo = true; return }
        ajustes().put("locked_cpu_speed", otro); pasajeros["locked_cpu_speed"] = hoy
        guardarAjustes { ensayo = 6 }
    }
    private fun decidirReloj(antes: Double, ahora: Double, va: Int) {
        val era = pasajeros.remove("locked_cpu_speed") ?: return
        if (ahora < antes * 1.08 || va < 95) { relojListo = true; ponerReloj(era); return }
        pref.edit().putBoolean(notaReloj, true).apply(); guardarAjustes()
        decir("Este juego pedía más que una PSP. REX le subió la velocidad: de ${antes.roundToInt()} a ${ahora.roundToInt()} FPS.", "Deshacer") {
            noBajar.add("locked_cpu_speed"); pref.edit().remove(notaReloj).apply(); ponerReloj("")
        }
    }
    private fun ponerReloj(v: String) { if (v.isEmpty()) ajustes().remove("locked_cpu_speed") else ajustes().put("locked_cpu_speed", v); guardarAjustes() }
    /** Hasta el 25 de diciembre la PSP corría en modo lento, y REX bajó ajustes por eso: se devuelven una vez por juego. */
    private fun olvidarLento(): Boolean {
        val ya = "psp_rapida2_${limpio()}"
        if (consola != "psp" || pref.contains(ya)) return false
        val e = pref.edit().putBoolean(ya, true); val antes = ajustes().length()
        for (id in PASOS.map { it.first } + "locked_cpu_speed") { val nota = "lento_psp_${limpio()}_$id"; if (pref.contains(nota)) { ajustes().remove(id); e.remove(nota) } }
        e.apply(); return ajustes().length() != antes
    }
    /* Por qué va lento (RexLento.kt): se mira mientras va mal y se dice al ajustar y en ☰ Rendimiento. */
    private var toma: RexLento.Toma? = null
    @Volatile private var causa = RexLento.Causa.NO_SE
    private fun porQue() {
        val t = toma ?: return; toma = null
        val calor = Build.VERSION.SDK_INT >= 29 && (getSystemService(Context.POWER_SERVICE) as PowerManager).currentThermalStatus >= PowerManager.THERMAL_STATUS_MODERATE
        causa = RexLento.causa(t, RexLento.tomar(), calor)
        android.util.Log.i("rex", "va lento: $causa")
    }
    /** «Arreglarlo»: lo que toca según la causa, aunque REX no se esté ajustando solo. */
    private fun arreglar() {
        cerrarMenu()
        if (causa == RexLento.Causa.CALOR) { pref.edit().putBoolean("modo_fresco", true).apply(); mirarFresco(); return avisar("Modo fresco encendido: el celular se calienta menos. Se apaga en Imagen y velocidad.") }
        aliviar(velocidad, true)
    }
    private fun aliviar(va: Int, aMano: Boolean = false) {
        // En modo fresco ya está todo abajo: bajar más cambiaría ajustes que ni se están usando.
        if (!aMano && !pref.getBoolean("solo", true) || pausa || templado || isFinishing) return
        // Lo primero es bajar la velocidad de la PSP que REX había subido.
        val reloj = RELOJES.indexOf(ajustes().optString("locked_cpu_speed"))
        if (reloj >= 0 && pref.contains(notaReloj)) {
            relojListo = true; if (reloj == 0) pref.edit().remove(notaReloj).apply()
            ponerReloj(RELOJES.getOrElse(reloj - 1) { "" }); return
        }
        orden("opciones") { r ->
            val l = JSONArray(r); val base = pedido.optString("calidad").let { if (it == "ahorro" || it == "bonito") it else "equilibrado" }
            val ops = (0 until l.length()).map { l.getJSONObject(it) }.associateBy { it.getString("id") }
            for ((id, pasos) in RexLento.ordenar(PASOS, causa)) {
                val o = ops[id] ?: continue
                if (id in noBajar) continue
                val hoy = ajustes().optString(id).ifEmpty { o.getString(base) }
                val otro = pasos.getOrNull(pasos.indexOf(hoy).takeIf { it >= 0 }?.plus(1) ?: -1) ?: continue
                val antes = ajustes().optString(id)
                // PPSSPP solo salta cuadros si además sabe cuántos puede saltar.
                if (id == "auto_frameskip" && ajustes().optString("frameskip").ifEmpty { ops["frameskip"]!!.getString(base) } == "disabled") { ajustes().put("frameskip", "1"); pasajeros.putIfAbsent("frameskip", "") }
                // Un día malo (celular caliente, otra app) no cambia el juego para siempre: solo se queda si vuelve a pasar.
                val nota = "lento_${consola}_${limpio()}_$id"
                val otraVez = pref.getLong(nota, 0L).let { it != 0L && it != sesion }
                pref.edit().putLong(nota, sesion).apply()
                ajustes().put(id, otro); if (!otraVez) pasajeros[id] = antes else pasajeros.remove(id)
                guardarAjustes()
                val t = o.getJSONArray("valores").let { v -> (0 until v.length()).map { v.getJSONObject(it) }.first { it.getString("v") == otro }.getString("t") }
                return@orden decir("Iba al $va %" + (if (causa.dice.isEmpty()) "" else ": parece que ${causa.dice}") + ". REX cambió «${o.getString("nombre")}» a «$t».", "Deshacer") {
                    if (pasajeros["frameskip"] == "" && id == "auto_frameskip") { pasajeros.remove("frameskip"); ajustes().remove("frameskip") }
                    noBajar.add(id); pasajeros.remove(id); pref.edit().remove(nota).apply(); if (antes.isEmpty()) ajustes().remove(id) else ajustes().put(id, antes); guardarAjustes()
                }
            }
            if (!yaAvise || aMano) { yaAvise = true; decir("Este juego va al $va %: ya está en lo más liviano." + if (consola == "ps2") " Prueba «Velocidad del procesador de la PS2: Un poco menos» en Imagen y velocidad, o ARMSX2 desde la ficha del juego." else " Cierra otras apps y deja enfriar el celular.", "Entendido") {} }
        }
    }
    /** Un letrero encima del juego, sin pausarlo, que se va solo. */
    private fun decir(t: String, b: String, f: () -> Unit) {
        val v = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; background = caja(FONDO); setPadding(dp(14), dp(4), dp(4), dp(4)); alpha = .95f }
        fun quitar() { raiz.removeView(v) }
        v.mas(letra(t, 13f).apply { maxWidth = dp(360) }); v.mas(boton(b) { quitar(); f() })
        raiz.addView(v, FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = dp(52) })
        ui.postDelayed({ quitar() }, 9000)
    }

    /* Núcleos rápidos: Android a veces deja los hilos del juego en los lentos. Solo si va lento se comparan dos ratos
       con y dos sin, intercalados (una escena pesada no engaña), y se queda si en los dos ratos fue mejor. */
    @Volatile private var trabajan = emptyList<Int>()
    private val notaNucleos get() = "nucleos_${consola}_${limpio()}"
    private var turno = 0; private var flojo = 0; private val ratos = IntArray(4)
    private fun nucleos(si: Boolean) = JSONObject(Ps1Nativo.orden("nucleos", JSONObject().put("si", si).put("hilos", JSONArray(trabajan)).toString())).optInt("n")
    /** Una vez por segundo, desde el hilo del juego. true = está midiendo: que nadie cambie otro ajuste. */
    private fun probarNucleos(va: Int): Boolean {
        if (turno == 0) {
            val dicho = pref.getString(notaNucleos, "")!!
            if (dicho == "si" || trabajan.isEmpty() || !pref.getBoolean("solo", true) || templado || ensayo > 0 || sonda != null || fase != 0) return false
            if (System.currentTimeMillis() - (dicho.toLongOrNull() ?: 0L) < 7 * 86_400_000L) return false
            if (va !in 5..94) { flojo = 0; return false }
            if (++flojo < 2) return false
            flojo = 0; ratos.fill(0)
        }
        // Ratos de 5 s: sin, con, sin, con. El primer segundo de cada uno no cuenta.
        val rato = turno / 5
        if (turno % 5 == 0) { if (nucleos(rato % 2 == 1) == 0) { turno = 0; anotarNucleos(false); return false } }
        else ratos[rato] += va
        if (++turno < 20) return true
        turno = 0
        val sin = max(ratos[0], ratos[2]) / 4; val con = min(ratos[1], ratos[3]) / 4
        android.util.Log.i("rex", "núcleos rápidos: sin ${ratos[0] / 4} y ${ratos[2] / 4} %, con ${ratos[1] / 4} y ${ratos[3] / 4} %")
        val si = con >= sin + 3
        anotarNucleos(si); if (!si) nucleos(false)
        if (si) runOnUiThread { if (!isFinishing) decir("REX pasó el juego a los núcleos rápidos: de $sin % a $con % de velocidad.", "Deshacer") { anotarNucleos(false); cola.add { nucleos(false) } } }
        return false
    }
    private fun anotarNucleos(si: Boolean) = pref.edit().putString(notaNucleos, if (si) "si" else System.currentTimeMillis().toString()).apply()
    /** Pausa a mitad de la prueba: se deja como estaba y se prueba otra vez. */
    private fun dejarNucleos() { flojo = 0; if (turno > 0) { turno = 0; nucleos(false) } }
    /** Los hilos que más procesador llevan gastado suben de prioridad y entran en el aviso de velocidad de Android. */
    private fun apurar(antes: PerformanceHintManager.Session?, cuadroNs: Long): PerformanceHintManager.Session? {
        val yo = Process.myTid()
        val otros = (File("/proc/self/task").listFiles() ?: emptyArray()).mapNotNull { d ->
            try { val c = File(d, "stat").readText().substringAfterLast(") ").split(' '); d.name.toInt() to c[11].toLong() + c[12].toLong() } catch (_: Exception) { null }
        }.filter { it.first != yo && it.second > 20 }.sortedByDescending { it.second }.take(4).map { it.first }
        trabajan = listOf(yo) + otros
        otros.forEach { try { if (Process.getThreadPriority(it) > Process.THREAD_PRIORITY_DISPLAY) Process.setThreadPriority(it, Process.THREAD_PRIORITY_DISPLAY) } catch (_: Exception) {} }
        if (Build.VERSION.SDK_INT < 31) return antes
        return try { getSystemService(PerformanceHintManager::class.java)?.createHintSession(intArrayOf(yo) + otros, cuadroNs)?.also { antes?.close() } ?: antes } catch (_: Exception) { antes }
    }
    /* El «Seguir donde quedaste» no se pisa mientras se pregunta, ni en el primer minuto de haber empezado de cero;
       después, el de antes pasa a su propio lugar. */
    @Volatile private var preguntando = true
    @Volatile private var deCero = false
    @Volatile private var ceroEn = 0
    @Volatile private var jugados = 0
    @Volatile private var repintar = 0
    private fun guardarTodo(aparte: Boolean = false): String {
        Ps1Nativo.orden("tarjeta", "{}")
        if (preguntando) return "El juego todavía está abriendo."
        if (deCero && jugados - ceroEn < 3600) return "Apenas empiezas: en un minuto REX ya puede guardar aquí. Mientras tanto, usa un lugar en el menú, «Guardar y cargar»."
        if (deCero) { Ps1Nativo.orden("apartar", """{"n":$AUTO,"a":$APARTE}"""); deCero = false }
        val error = JSONObject(Ps1Nativo.orden(if (aparte) "guardar_aparte" else "guardar", """{"n":$AUTO}""")).optString("error")
        if (error.startsWith("No hay espacio")) avisar(error)
        return error
    }
    /** El juego no debe correr: hay algo encima, o REX no se ve. */
    private fun parado() = menu != null || barra != null || espera != null || preguntando || !aLaVista

    /** «Toca para seguir»: al volver de una llamada o de otra app, el juego no arranca sin la persona. */
    private var espera: View? = null
    private fun esperar() {
        if (espera != null || menu != null || barra != null || preguntando || isFinishing) return
        soltar()
        espera = FrameLayout(this).apply {
            setBackgroundColor(0x66000000); setOnClickListener { seguir() }
            addView(letra("Toca para seguir", 20f, fuerte = true).apply { background = caja(FONDO); setPadding(dp(24), dp(14), dp(24), dp(14)) }, FrameLayout.LayoutParams(-2, -2, Gravity.CENTER))
        }.also { raiz.addView(it, FrameLayout.LayoutParams(-1, -1)) }
        pausa = true
    }
    private fun seguir() { espera?.let { raiz.removeView(it) }; espera = null; esconderBarras(); pausa = parado() }
    private val oido = android.media.AudioManager.OnAudioFocusChangeListener { que ->
        if ((que == android.media.AudioManager.AUDIOFOCUS_LOSS || que == android.media.AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) && abierto) esperar()
    }
    /** Una llamada o una alarma paran el juego. Si la persona ya tenía su música puesta, no se le quita. */
    @Suppress("DEPRECATION")
    private fun pedirSonido() {
        val am = getSystemService(Context.AUDIO_SERVICE) as android.media.AudioManager
        if (!am.isMusicActive) am.requestAudioFocus(oido, android.media.AudioManager.STREAM_MUSIC, android.media.AudioManager.AUDIOFOCUS_GAIN)
    }
    private fun mostrarRayo() {
        if (pref.getBoolean("vio_rayo", false) || menu != null || isFinishing) return
        pref.edit().putBoolean("vio_rayo", true).apply()
        decir("Este juego tiene trucos listos. Están en el rayo de arriba.", "Verlos") { abrirMenu("trucos") }
    }
    private var avisoMemoria = false
    /** Android 14 ya no avisa por su cuenta que falta memoria: se le pregunta cada rato. */
    private fun mirarMemoria() {
        if (parado() || isFinishing || (avisoMemoria && !retroceder())) return
        val m = android.app.ActivityManager.MemoryInfo().also { (getSystemService(Context.ACTIVITY_SERVICE) as android.app.ActivityManager).getMemoryInfo(it) }
        if (!m.lowMemory) return
        if (retroceder()) { sinMemoria = true; orden("retro_vaciar", JSONObject()) }
        if (avisoMemoria) return
        avisoMemoria = true
        decir("Al celular le queda muy poca memoria.", "Guardar ahora") { cola.add { avisar(guardarTodo().ifEmpty { "Guardado" }) } }
    }

    private fun fallo(t: String, titulo: String = "No se pudo abrir") {
        if (isFinishing) return
        yaAbrio(); marcar(false)
        cuadro().setTitle(titulo).setMessage(t).setCancelable(false).setPositiveButton("Volver a REX") { _, _ -> finish() }.show()
    }
    private fun ofrecerSeguir() = orden("rapidas") { r ->
        // Con amigos se empieza de cero; el «Seguir» de antes pasa a su propio lugar, no se pisa.
        if (amigos) { deCero = true; preguntando = false; pausa = parado() }
        else if (JSONArray(r).optBoolean(AUTO)) {
            preguntando = true; pausa = true
            cuadro().setCancelable(false).setTitle(pedido.optString("titulo")).setMessage("¿Seguir justo donde quedaste?")
                .setPositiveButton("Seguir") { _, _ -> deCero = true; orden("cargar", JSONObject().put("n", AUTO)) { deCero = false } }
                .setNegativeButton("Empezar desde el inicio") { _, _ -> deCero = true }.setOnDismissListener { preguntando = false; pausa = parado(); esconderBarras() }.show()
        } else { preguntando = false; pausa = parado() }
    }

    /** Mientras el juego está a la vista: si se cierra solo, la página de REX encuentra esta marca y dice la causa. */
    private fun marcar(si: Boolean) = try {
        val f = File(pedido.getString("datos"), "abriendo.json")
        if (si) f.writeText(JSONObject().put("id", pedido.optString("id")).put("titulo", pedido.optString("titulo")).put("pid", Process.myPid()).toString()) else { f.delete(); Unit }
    } catch (_: Exception) {}

    override fun onPause() {
        super.onPause()
        marcar(false)
        marcarVulkan(false)
        aLaVista = false
        // Android puede cerrar REX sin avisar cuando no está a la vista: se guarda todo ya.
        if (abierto && !roto) cola.add { guardarTodo() }
        pausa = true
        soltar()
        anotarJugado()
    }
    /* Para los logros: cuánto se jugó. RexPs1 va en otro proceso, así que se deja en un archivo que REX lee al volver (logros.rs). */
    @Volatile private var segundos = 0
    @Volatile private var conTruco = false
    @Volatile private var conPartida = false
    private fun anotarJugado() {
        val s = segundos; segundos = 0
        if (s == 0 && !conTruco && !conPartida) return
        val l = JSONObject().put("id", pedido.optString("id")).put("titulo", pedido.optString("titulo")).put("consola", consola)
            .put("s", s).put("fin", System.currentTimeMillis()).put("truco", conTruco).put("guardo", conPartida)
        conTruco = false; conPartida = false
        try { File(pedido.getString("datos"), "jugado.jsonl").appendText("$l\n") } catch (_: Exception) {}
    }
    override fun onResume() { super.onResume(); aLaVista = true; if (!roto) { marcar(true); marcarVulkan(true) }; if (jugados > 0 && abierto) esperar(); pausa = parado() }
    override fun onDestroy() {
        vivo = false
        ui.removeCallbacks(yaEnfrio)
        if (Build.VERSION.SDK_INT >= 29) (oyenteCalor as? PowerManager.OnThermalStatusChangedListener)?.let { (getSystemService(Context.POWER_SERVICE) as PowerManager).removeThermalStatusListener(it) }
        contador?.parar()
        if (this::raiz.isInitialized) (getSystemService(Context.INPUT_SERVICE) as android.hardware.input.InputManager).unregisterInputDeviceListener(cambioMando)
        @Suppress("DEPRECATION") (getSystemService(Context.AUDIO_SERVICE) as android.media.AudioManager).abandonAudioFocus(oido)
        try { hilo?.join(4000) } catch (_: InterruptedException) {}
        super.onDestroy()
    }
    @Deprecated("Android lo cambió por otro, pero este sirve en todas las versiones")
    override fun onBackPressed() { if (sonda != null) cancelado = true else if (espera != null) seguir() else if (barra != null) dejarDeMover() else if (menu != null) { if (cajon != null) cajon!!.volver() else cerrarMenu() } else abrirMenu() }

    /* ---------------- botones ---------------- */
    private fun soltar() { combo.cortar(); tacto = 0; fisico = 0; cruzMando = 0; repite = 0; palos.fill(0); fisico2 = 0; cruz2 = 0; palos2.fill(0); if (abierto) mandarDos(); mando.invalidate() }
    /** De los de la pantalla, los que se aprietan y sueltan solos. */
    @Volatile private var repite = 0
    fun repetir(b: Int) { repite = b }
    internal val combo = RexMandos.Combo()
    /** Mientras se graba una combinación: cuándo cambiaron los botones de la pantalla. */
    internal var grabando: ArrayList<Pair<Long, Int>>? = null
    fun tocar(b: Int, lx: Int, ly: Int, rx: Int, ry: Int) { grabando?.let { if ((it.lastOrNull()?.second ?: 0) != b and 0xFFFF) it.add(SystemClock.uptimeMillis() to (b and 0xFFFF)) }; tacto = b; palos[0] = lx; palos[1] = ly; palos[2] = rx; palos[3] = ry }

    private val deFabrica = mapOf(
        KeyEvent.KEYCODE_BUTTON_A to X, KeyEvent.KEYCODE_BUTTON_B to CIRCULO, KeyEvent.KEYCODE_BUTTON_X to CUADRO, KeyEvent.KEYCODE_BUTTON_Y to TRIANGULO,
        KeyEvent.KEYCODE_BUTTON_L1 to L1, KeyEvent.KEYCODE_BUTTON_R1 to R1, KeyEvent.KEYCODE_BUTTON_L2 to L2, KeyEvent.KEYCODE_BUTTON_R2 to R2,
        KeyEvent.KEYCODE_BUTTON_THUMBL to L3, KeyEvent.KEYCODE_BUTTON_THUMBR to R3, KeyEvent.KEYCODE_BUTTON_START to START, KeyEvent.KEYCODE_BUTTON_SELECT to SELECT,
        KeyEvent.KEYCODE_DPAD_UP to ARRIBA, KeyEvent.KEYCODE_DPAD_DOWN to ABAJO, KeyEvent.KEYCODE_DPAD_LEFT to IZQ, KeyEvent.KEYCODE_DPAD_RIGHT to DER)

    /** Lo que la persona cambió en su mando: botón de la consola → tecla del mando. Se guarda por consola. */
    private fun cambiadas() = try { JSONObject(pref.getString(clave("mapa"), "{}")!!) } catch (_: Exception) { JSONObject() }
    private var teclas: Map<Int, Int> = deFabrica
    internal fun rehacerTeclas() {
        val m = HashMap(deFabrica); val c = cambiadas()
        for (b in c.keys()) m.values.removeAll { it == b.toInt() }
        for (b in c.keys()) m[c.getInt(b)] = b.toInt()
        teclas = m
    }
    /** Botón de la consola que espera su tecla nueva. */
    private var esperando = 0

    private fun elegirTecla(cual: Int) {
        // Si ese botón ya hacía otra cosa, las dos se intercambian: ninguna queda sin tecla.
        val otra = teclas[cual]; val mia = teclas.entries.firstOrNull { it.value == esperando }?.key
        val c = cambiadas().put(esperando.toString(), cual)
        if (otra != null && otra != esperando && mia != null) c.put(otra.toString(), mia)
        pref.edit().putString(clave("mapa"), c.toString()).apply(); rehacerTeclas()
        esperando = 0; ver("mando")
    }
    override fun dispatchKeyEvent(e: KeyEvent): Boolean {
        ultimoToque = SystemClock.uptimeMillis()
        if (sonda != null && KeyEvent.isGamepadButton(e.keyCode)) { cancelado = true; return true }
        if (esperando != 0 && menu != null) {
            if (e.action == KeyEvent.ACTION_UP) return true
            if (e.keyCode != KeyEvent.KEYCODE_BACK) {
                if (!KeyEvent.isGamepadButton(e.keyCode) && !e.isFromSource(InputDevice.SOURCE_GAMEPAD)) return super.dispatchKeyEvent(e)
                elegirTecla(e.keyCode); return true
            }
            esperando = 0; ver("mando"); return true
        }
        if (espera != null && e.keyCode != KeyEvent.KEYCODE_BACK && (KeyEvent.isGamepadButton(e.keyCode) || teclas[e.keyCode] != null)) { if (e.action == KeyEvent.ACTION_UP) seguir(); return true }
        val b = teclas[e.keyCode]
        if (menu != null || b == null) {
            if (menu == null && e.keyCode == KeyEvent.KEYCODE_BUTTON_MODE) { if (e.action == KeyEvent.ACTION_UP) abrirMenu(); return true }
            return super.dispatchKeyEvent(e)
        }
        if (esDos(e.deviceId)) {
            fisico2 = if (e.action == KeyEvent.ACTION_DOWN) fisico2 or b else fisico2 and b.inv()
            mandarDos(); return true
        }
        if (e.action == KeyEvent.ACTION_DOWN) { fisico = fisico or b; if (e.isFromSource(InputDevice.SOURCE_GAMEPAD)) mando.visibility = View.GONE }
        else if (e.action == KeyEvent.ACTION_UP) fisico = fisico and b.inv()
        // Atajo en mandos sin botón central: Select + Start.
        if (fisico and (SELECT or START) == SELECT or START) { soltar(); abrirMenu() }
        return true
    }
    override fun onGenericMotionEvent(e: MotionEvent): Boolean {
        fun v(a: Int) = e.getAxisValue(a)
        val gL = maxOf(v(MotionEvent.AXIS_LTRIGGER), v(MotionEvent.AXIS_BRAKE)); val gR = maxOf(v(MotionEvent.AXIS_RTRIGGER), v(MotionEvent.AXIS_GAS))
        if (menu != null && esperando != 0 && e.isFromSource(InputDevice.SOURCE_JOYSTICK) && maxOf(gL, gR) > 0.6f) { elegirTecla(if (gL > gR) KeyEvent.KEYCODE_BUTTON_L2 else KeyEvent.KEYCODE_BUTTON_R2); return true }
        if (menu != null || !e.isFromSource(InputDevice.SOURCE_JOYSTICK)) return super.onGenericMotionEvent(e)
        val con = conPalancas
        val hx = v(MotionEvent.AXIS_HAT_X) + if (con) 0f else v(MotionEvent.AXIS_X)
        val hy = v(MotionEvent.AXIS_HAT_Y) + if (con) 0f else v(MotionEvent.AXIS_Y)
        val cruz = (if (hx < -0.4f) IZQ else 0) or (if (hx > 0.4f) DER else 0) or (if (hy < -0.4f) ARRIBA else 0) or (if (hy > 0.4f) ABAJO else 0) or
            (if (gL > 0.4f) teclas[KeyEvent.KEYCODE_BUTTON_L2] ?: L2 else 0) or (if (gR > 0.4f) teclas[KeyEvent.KEYCODE_BUTTON_R2] ?: R2 else 0)
        val suyo = esDos(e.deviceId); val p = if (suyo) palos2 else palos
        if (suyo) cruz2 = cruz else cruzMando = cruz
        if (con) listOf(MotionEvent.AXIS_X, MotionEvent.AXIS_Y, MotionEvent.AXIS_Z, MotionEvent.AXIS_RZ).forEachIndexed { i, a -> p[i] = (v(a) * 32767).toInt().coerceIn(-32768, 32767) }
        if (suyo) mandarDos() else mando.visibility = View.GONE
        return true
    }
    override fun dispatchTouchEvent(e: MotionEvent): Boolean {
        ultimoToque = SystemClock.uptimeMillis()
        if (e.actionMasked == MotionEvent.ACTION_DOWN && mando.visibility != View.VISIBLE) { mando.visibility = View.VISIBLE; if (menu == null && espera == null && letrero == null) return true }
        return super.dispatchTouchEvent(e)
    }

    /* ---------------- menú ☰ ---------------- */
    override lateinit var cuerpo: LinearLayout
    override val consola by lazy { pedido.optString("consola").ifEmpty { "ps1" } }
    /** La PSP tiene una sola palanca, siempre puesta, y no tiene L2 ni R2. */
    val psp get() = consola == "psp"
    /** En PS2 casi todos los juegos usan las palancas: vienen puestas. */
    val conPalancas get() = psp || pref.getBoolean(clave("palancas"), if (consola == "ps1") pref.getBoolean("palancas", false) else true)
    private var hoja = "inicio"
    private val trucos by lazy { RexTrucos(this, this) }
    override fun verTrucos() = ver("trucos")
    override fun enTrucos() = menu != null && hoja == "trucos"
    override fun ficha() = JSONObject().put("consola", consola).put("serie", pedido.optString("serie")).put("titulo", pedido.optString("titulo")).put("datos", pedido.optString("datos"))

    /** Cuadros del juego en el último segundo. */
    @Volatile private var vistos = 0
    /** Las que además pintó REX entre medias. */
    @Volatile private var inventados = 0
    private var malMedias = false
    private var pintados = 0L
    /** A qué parte de su velocidad normal va el juego, de 0 a 100. 0 = no se sabe todavía. */
    @Volatile private var velocidad = 0
    private var contador: Contador? = null
    private fun ponerContador(si: Boolean) {
        pref.edit().putBoolean("contador", si).apply()
        contador?.let { it.parar(); raiz.removeView(it) }; contador = null
        if (si) contador = Contador(this) { (if (templado) "fresco  ·  " else "") + (if (velocidad > 0 && (velocidad < 95 || Contador.completo(this))) "Velocidad $velocidad %  ·  " else "") + (if (relojHoy.isEmpty() || !Contador.completo(this)) "" else "PSP $relojHoy  ·  ") + (if (saltando) "saltando  ·  " else "") + (if (inventados > 5) "${vistos + inventados}" else "$vistos") }.also {
            // Encima de los botones, para poder arrastrarlo, y debajo del menú.
            raiz.addView(it, raiz.indexOfChild(mando) + 1, FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.START)); it.movible()
        }
    }

    private var guardadoMenu = 0
    fun abrirMenu(cual: String? = null) {
        if (barra != null || menu != null || espera != null || !abierto) return
        hoja = cual ?: "inicio"
        letrero?.let { raiz.removeView(it) }; letrero = null
        pausa = true; soltar(); tomarFoto(); alAbrir = ajustes().toString() + pedido.optString("calidad")
        if (consola == "ps2" && jugados - guardadoMenu > 7200) { guardadoMenu = jugados; cola.add { guardarTodo(true) } }
        val fondo = FrameLayout(this).apply { setBackgroundColor(0x40000000); setOnClickListener { cerrarMenu() } }
        val c = Cajon(this) { cerrarMenu() }
        cajon = c; cuerpo = c.cuerpo
        // La cámara del celular no debe tapar el texto.
        val borde = if (Build.VERSION.SDK_INT >= 28) raiz.rootWindowInsets?.displayCutout?.safeInsetLeft ?: 0 else 0
        c.vista.setPadding(borde, 0, 0, 0)
        fondo.addView(c.vista, FrameLayout.LayoutParams(min(dp(352) + borde, raiz.width), -1, Gravity.START))
        raiz.addView(fondo, FrameLayout.LayoutParams(-1, -1))
        menu = fondo
        ver(hoja)
    }
    private var cajon: Cajon? = null
    override fun cabeza(t: String, atras: (() -> Unit)?) { cajon?.cabeza(t, atras ?: { ver("inicio") }) }
    private fun nombreCalidad() = if (ajustes().length() > 0) "a tu gusto" else mapOf("ahorro" to "celular flojo", "bonito" to "bonito")[pedido.optString("calidad")] ?: "equilibrado"
    private fun verInicio() {
        cajon?.cabeza(pedido.optString("titulo"), null)
        cuerpo.mas(renglon("Seguir jugando", fuerte = true) { cerrarMenu() })
        cuerpo.mas(renglon("Guardar y cargar", "›") { ver("partida") })
        cuerpo.mas(renglon("Trucos", "›") { ver("trucos") })
        cuerpo.mas(renglon("Imagen y velocidad", nombreCalidad() + " ›") { ver("ajustes") })
        cuerpo.mas(renglon("Controles", "›") { ver("mando") })
        cuerpo.mas(renglon("Mi celular", "›") { ver("celular") })
        if (retroceder()) orden("retro_lista") { r ->
            val l = JSONObject(r).getJSONArray("s")
            if (l.length() > 0 && menu != null && hoja == "inicio") cuerpo.mas(renglon("Retroceder", "›") { verRetroceder((0 until l.length()).map { l.getInt(it) }) })
        }
        cajon?.abajo(renglon("Salir del juego", c = PELIGRO) { salir() })
    }
    private var alAbrir = ""
    override fun cerrarMenu() {
        // Lo que la persona eligió no se vuelve a probar solo.
        if (menu != null && fase == 1 && alAbrir != ajustes().toString() + pedido.optString("calidad")) fase = 0
        esperando = 0; menu?.let { raiz.removeView(it) }; menu = null; cajon = null; pausa = parado(); esconderBarras(); recordar()
    }
    /** A media búsqueda, un letrero encima del juego lleva directo al paso siguiente. */
    private var letrero: View? = null
    private fun recordar() {
        letrero?.let { raiz.removeView(it) }; letrero = null
        val q = trucos.buscando() ?: return
        letrero = boton("$q: cuando cambie el número, toca aquí") { abrirMenu("trucos") }.apply { textSize = 12f; alpha = .85f; isFocusable = false }
        raiz.addView(letrero, FrameLayout.LayoutParams(-2, -2, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = dp(52) })
    }
    private fun salir() { cerrarMenu(); pausa = true; finish() }

    /** Dónde iba la hoja: al cambiar algo se vuelve a armar y no debe saltar arriba. */
    private var iba = 0
    /** Dónde iba la lista de ajustes al entrar a uno. */
    private var estaba = -1
    private fun volverAhi() { val y = iba; (cuerpo.parent as? ScrollView)?.let { s -> s.post { s.scrollTo(0, y) } } }
    internal fun ver(id: String) {
        iba = if (estaba >= 0 && id == "ajustes") estaba else if (id == hoja && id != "trucos") (cuerpo.parent as? ScrollView)?.scrollY ?: 0 else 0
        estaba = -1; hoja = id; if (id != "mando") esperando = 0
        cuerpo.removeAllViews()
        when (id) { "inicio" -> verInicio(); "partida" -> verPartida(); "trucos" -> trucos.ver(); "ajustes" -> verAjustes(); "celular" -> { cabeza("Mi celular"); verCelular(cuerpo, vistos.takeIf { it > 0 }?.toString(), contador != null) { ponerContador(it) } }; else -> verMando() }
        if (iba == 0) (cuerpo.parent as? ScrollView)?.scrollTo(0, 0) else volverAhi()
    }

    /* ---------------- partida ---------------- */
    /** El id como nombre de archivo, igual que partidas::limpio en Rust. */
    private val idArchivo by lazy { pedido.optString("id").replace(Regex("[\\\\/:*?\"<>|]"), "_").take(80).trim('.', ' ').ifEmpty { "juego" } }
    internal fun limpio() = idArchivo
    /** Lo que se veía al abrir el menú: es la foto de la partida rápida. */
    private var foto: android.graphics.Bitmap? = null
    private fun fotoDe(n: Int) = File(pedido.optString("datos"), "fotos/" + (if (pedido.has("rapidas")) "rex_" else "") + limpio() + "_$n.jpg")
    private fun tomarFoto() {
        foto = null
        if (!enPantalla || imagen.width == 0) return
        val b = android.graphics.Bitmap.createBitmap(320, (320f * imagen.height / imagen.width).roundToInt().coerceAtLeast(1), android.graphics.Bitmap.Config.ARGB_8888)
        try { android.view.PixelCopy.request(imagen, b, { if (it == android.view.PixelCopy.SUCCESS) foto = b }, ui) } catch (_: Exception) {}
    }
    private fun guardarFoto(n: Int) {
        try { fotoDe(n).run { parentFile!!.mkdirs(); if (foto == null) delete() else outputStream().use { foto!!.compress(android.graphics.Bitmap.CompressFormat.JPEG, 80, it) } } } catch (_: Exception) {}
    }
    private fun verPartida() {
        cabeza("Guardar y cargar")
        val lugar = cuerpo.mas(seccion {}) as LinearLayout
        orden("rapidas") { r ->
            val hay = JSONArray(r)
            for (n in 1..3) lugar.mas(LinearLayout(this).apply {
                gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(7), 0, dp(7))
                val si = hay.optBoolean(n); val f = fotoDe(n)
                addView(android.widget.ImageView(this@RexPs1).apply {
                    scaleType = android.widget.ImageView.ScaleType.CENTER_CROP; setBackgroundColor(CAMPO)
                    if (si && f.isFile) setImageBitmap(android.graphics.BitmapFactory.decodeFile(f.path))
                }, LinearLayout.LayoutParams(dp(66), dp(40)).apply { marginEnd = dp(10) })
                val cuando = if (!si) "vacío" else if (f.isFile) android.text.format.DateUtils.getRelativeTimeSpanString(f.lastModified(), System.currentTimeMillis(), 60_000, android.text.format.DateUtils.FORMAT_ABBREV_RELATIVE).toString() else ""
                addView(renglon("Lugar $n", nota = cuando), LinearLayout.LayoutParams(0, -2, 1f))
                mas(boton("Guardar") { orden("guardar", JSONObject().put("n", n)) { guardarFoto(n); avisar("Guardado en el lugar $n"); ver("partida") } })
                if (si) mas(boton("Cargar") { orden("cargar", JSONObject().put("n", n)) { cerrarMenu() } })
                sinOrilla()
            })
            lugar.mas(letra("Lo que guardas dentro del juego también queda en el celular. Al salir, REX guarda el momento exacto.", 13f, GRIS))
        }
        val viejo = cuerpo.mas(seccion {}) as LinearLayout
        orden("rapidas") { r -> if (JSONArray(r).optBoolean(APARTE)) viejo.mas(renglon("Volver a donde ibas", "›", "Antes de empezar de nuevo.") { orden("cargar", JSONObject().put("n", APARTE)) { cerrarMenu() } }) }
        if (consola == "ps1") cuerpo.mas(seccion {
            mas(grupo("Tarjeta de memoria"))
            mas(renglon("Sacar una copia", "›", "Para llevar tu partida a otro emulador.") {
                startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/octet-stream").putExtra(Intent.EXTRA_TITLE, pedido.optString("id") + ".mcr"), SACAR)
            })
            mas(renglon("Traer una", "›") { startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), METER) })
        })
        orden("discos") { r ->
            val d = JSONObject(r)
            if (d.getInt("cuantos") > 1) cuerpo.mas(seccion {
                mas(grupo("Cambiar de disco"))
                for (i in 0 until d.getInt("cuantos")) mas(renglon("Disco ${i + 1}", if (i == d.getInt("puesto")) "puesto" else "") { orden("disco", JSONObject().put("n", i)) { cerrarMenu() } })
            })
        }
        cuerpo.mas(renglon("Reiniciar el juego", "›") {
            cuadro().setMessage("¿Reiniciar? Lo que no hayas guardado se pierde.").setPositiveButton("Reiniciar") { _, _ -> orden("reiniciar") { ceroEn = jugados; deCero = true; cerrarMenu() } }.setNegativeButton("No", null).show()
        })
    }
    @Deprecated("Sirve en todas las versiones")
    override fun onActivityResult(cual: Int, bien: Int, datos: Intent?) {
        super.onActivityResult(cual, bien, datos)
        val uri = datos?.data ?: return
        if (cual == PEDIR_AJUSTES) return leerAjeno(uri)
        val tmp = File(cacheDir, "tarjeta.mcr")
        if (cual == SACAR) orden("tarjeta_sacar", JSONObject().put("ruta", tmp.path)) {
            try { contentResolver.openOutputStream(uri)!!.use { o -> tmp.inputStream().use { it.copyTo(o) } }; avisar("Copia lista") } catch (e: Exception) { avisar("No pude escribir la copia") }
        }
        if (cual == METER) try {
            // Una tarjeta pesa 128 KB: nada más grande de 1 MB lo es.
            contentResolver.openInputStream(uri)!!.use { i -> val b = ByteArray(1 shl 20); var n = 0; while (n < b.size) { val k = i.read(b, n, b.size - n); if (k < 0) break; n += k }; tmp.writeBytes(b.copyOf(n)) }
            orden("tarjeta_meter", JSONObject().put("ruta", tmp.path)) { ceroEn = jugados; deCero = true; avisar("Partida puesta. La anterior quedó en las copias."); cerrarMenu() }
        } catch (e: Exception) { avisar("No pude leer ese archivo") }
    }

    /* ---------------- rendimiento: todos los ajustes a la vista ---------------- */
    internal fun ajustes() = pedido.optJSONObject("ajustes") ?: JSONObject().also { pedido.put("ajustes", it) }
    private fun verAjustes() {
        cabeza("Imagen y velocidad")
        if (velocidad > 0) cuerpo.mas(letra(when { velocidad >= 95 -> "Va perfecto"; velocidad >= 80 -> "Va un poco lento, al $velocidad %"; else -> "Le pesa a tu celular: va al $velocidad %" }, 15f, if (velocidad >= 80) LETRA else PELIGRO))
        if (velocidad in 5..94 && !templado) {
            if (causa.dice.isNotEmpty()) cuerpo.mas(letra("Parece que ${causa.dice}." + if (causa == RexLento.Causa.OTRAS) " Cierra las que no uses." else "", 13f, GRIS))
            cuerpo.mas(boton("Arreglarlo", true) { arreglar() })
        }
        cuerpo.mas(grupo("Calidad"))
        cuerpo.mas(fila(*listOf("ahorro" to "Celular flojo", "equilibrado" to "Equilibrado", "bonito" to "Bonito").map { (c, t) ->
            boton(t, pedido.optString("calidad") == c && ajustes().length() == 0) { pedido.put("calidad", c); pedido.put("ajustes", JSONObject().also { q -> for (k in listOf("rex_amigos", "rex_mac")) if (ajustes().has(k)) q.put(k, ajustes().get(k)) }); pasajeros.clear(); aplicar() }.apply { textSize = 13f; setPadding(dp(4), dp(6), dp(4), dp(6)); maxLines = 1 } }.toTypedArray()))
        cuerpo.mas(renglon("Buscar lo mejor para mi celular", "›", "Medio minuto. Hazlo en plena partida, no en un menú.") { buscarMejor() })
        cuerpo.mas(renglon("Que se vea con más detalle", "›", "Prueba más resolución y texturas HD, sin ponerse lento.") { buscarMejor(true) })

        cuerpo.mas(grupo("Más FPS"))
        trucos.verFps(cuerpo.mas(seccion {}) as LinearLayout) { ver("ajustes") }
        if (consola != "ps1") {
            val hz = hzMayor().roundToInt()
            cuerpo.mas(interruptor("Más de 60 FPS: imágenes intermedias", ajustes().optString("rex_medias") == "enabled",
                (if (hz >= 115) "Los juegos de 60 se ven a 120 y los de 30, a 60." else if (hz >= 86) "Los juegos de 60 y de 30 se pueden ver a $hz." else "Los juegos de 30 se ven a 60.") + " Es experimental: si ves manchas, apágalo.") { if (it) ajustes().put("rex_medias", "enabled") else ajustes().remove("rex_medias"); pasajeros.remove("rex_medias"); noBajar.remove("rex_medias"); guardarAjustes() })
            if (medias) comoVan?.let { c -> cuerpo.mas(letra("Ahora: $c", 13f, GRIS)) }
        }
        cuerpo.mas(interruptor("Ver FPS y temperatura al jugar", contador != null, "Arrástralo con el dedo para moverlo.") { ponerContador(it) })

        cuerpo.mas(grupo("REX lo hace solo"))
        cuerpo.mas(interruptor("Ajustar el juego si va lento", pref.getBoolean("solo", true)) { pref.edit().putBoolean("solo", it).apply() })
        cuerpo.mas(interruptor("Probar los ajustes la primera vez", pref.getBoolean("autoprueba", true)) { pref.edit().putBoolean("autoprueba", it).apply(); if (!it) fase = 0 })
        cuerpo.mas(interruptor("Modo fresco", pref.getBoolean("modo_fresco", false), "Calienta menos y gasta menos batería.") { pref.edit().putBoolean("modo_fresco", it).apply(); mirarFresco() })
        if ((getSystemService(Context.POWER_SERVICE) as PowerManager).isSustainedPerformanceModeSupported)
            cuerpo.mas(interruptor("Velocidad pareja", pref.getBoolean("fresco", false), "Sin bajones cuando el celular se calienta.") { pref.edit().putBoolean("fresco", it).apply(); sostener(it || templado) })
        if (consola == "psp") cuerpo.mas(interruptor("Poder retroceder", pref.getBoolean("retroceder", false), "Vuelve hasta 10 minutos atrás. Gasta memoria y puede dar un tirón cada 15 segundos.") { pref.edit().putBoolean("retroceder", it).apply(); if (!it) orden("retro_vaciar", JSONObject()) })

        cuerpo.mas(grupo("Pantalla"))
        if (consola == "psp") trucos.verAncha(cuerpo.mas(seccion {}) as LinearLayout, maxOf(raiz.width, raiz.height).toFloat() / maxOf(1, min(raiz.width, raiz.height))) { mirarAncha() }
        cuerpo.mas(interruptor("Estirar a toda la pantalla", pref.getBoolean("estirar", false), "Deforma un poco la imagen.") { pref.edit().putBoolean("estirar", it).apply(); encajar() })

        val todos = cuerpo.mas(seccion {}) as LinearLayout
        cuerpo.mas(tarjetaCompartir())
        if (consola == "psp") cuerpo.mas(renglon("Ver qué trae el juego por dentro", "›") { verPorDentro() })
        orden("opciones") { r ->
            if (todos.parent == null) return@orden
            val l = JSONArray(r)
            // Todos los ajustes del emulador, a la vista y por grupos.
            val hojas = (0 until l.length()).map { l.getJSONObject(it) }.groupBy { grupoDe(it.getString("id")) }
            for (g in listOf("Imagen", "Velocidad", "Consola y sonido")) hojas[g]?.let { suyas ->
                todos.mas(grupo(g))
                for (o in suyas) {
                    val id = o.getString("id"); val vs = o.getJSONArray("valores")
                    val base = o.getString(pedido.optString("calidad").let { if (it == "ahorro" || it == "bonito") it else "equilibrado" })
                    val hoy = ajustes().optString(id).ifEmpty { base }
                    val cual = (0 until vs.length()).firstOrNull { vs.getJSONObject(it).getString("v") == hoy } ?: 0
                    todos.mas(renglon(o.getString("nombre"), vs.getJSONObject(cual).getString("t") + " ›") {
                        val y = (cuerpo.parent as? ScrollView)?.scrollY ?: 0
                        verOpcion(cuerpo, o, vs.getJSONObject(cual).getString("v")) { nuevo ->
                            pasajeros.remove(id); if (id == "locked_cpu_speed") pref.edit().remove(notaReloj).apply()
                            if (id == "rex_grafica") { marcarVulkan(false); conVulkan = false; fase = 0; pref.edit().putBoolean("gmano_$juego", true).putBoolean("vk_rex_$juego", false).apply() }
                            if (nuevo == base) ajustes().remove(id) else ajustes().put(id, nuevo)
                            aplicar()
                        }
                        estaba = y; cabeza(o.getString("nombre")) { ver("ajustes") }
                    })
                }
            }
            if (iba > 0 && hoja == "ajustes") volverAhi()   // la lista llega después: sin ella la hoja era corta
        }
    }
    private fun grupoDe(id: String) = when {
        Regex("^spu_|^region$|^language$|^psxclock$|^cd_|^cache_iso$").containsMatchIn(id) -> "Consola y sonido"
        Regex("frame|^rex_(grafica|medias)$|^gpu_thread|^skip_|^lower_|cpu|^ee_|^hw_download").containsMatchIn(id) -> "Velocidad"
        else -> "Imagen"
    }
    private fun verPorDentro() = orden("por_dentro") { r ->
        val o = JSONObject(r)
        val t = o.optString("error").ifEmpty {
            fun mb(b: Long) = if (b >= 1 shl 20) "${b shr 20} MB" else "${b shr 10} KB"
            fun filas(k: String, f: (JSONArray) -> String) = o.getJSONArray(k).let { a -> (0 until a.length()).joinToString("\n") { f(a.getJSONArray(it)) } }
            val e = o.optJSONObject("exe"); val p = e?.optJSONArray("pistas")
            listOf("${o.getInt("archivos")} archivos, ${mb(o.getLong("mide"))}",
                "Programa: ${e?.optString("como") ?: "no lo encontré"}, ${mb(e?.optLong("mide") ?: 0)}" + if (p != null && p.length() > 0) "\nHecho con: " + (0 until p.length()).joinToString { p.getString(it) } else "",
                filas("tipos") { "${it.getString(0).ifEmpty { "sin tipo" }}: ${it.getLong(1)} archivos, ${mb(it.getLong(2))}" },
                filas("grandes") { "${it.getString(0)}  ${mb(it.getLong(1))}" }).filter { it.isNotBlank() }.joinToString("\n\n")
        }
        cuadro().setTitle("Por dentro").setMessage(t).setPositiveButton("Entendido", null).show()
    }
    private fun aplicar() = guardarAjustes { ver("ajustes") }
    @Volatile private var relojHoy = ""
    /** Los ajustes de la persona, sin lo que REX bajó solo (ni por calor). */
    internal fun suyosElegidos() = JSONObject(ajustes().toString()).also { a -> pasajeros.forEach { (k, v) -> if (v.isEmpty()) a.remove(k) else a.put(k, v) } }
    internal fun guardarAjustes(luego: () -> Unit = {}) {
        mirarMedias()
        if (consola == "psp") relojHoy = ajustes().optString("locked_cpu_speed").takeIf { it != "disabled" }.orEmpty().replace("MHz", " MHz")
        val puestos = JSONObject(ajustes().toString())
        if (templado) encima().forEach { (k, v) -> puestos.put(k, v) }
        orden("ajustes", JSONObject().put("calidad", pedido.optString("calidad")).put("ajustes", puestos)) { luego() }
        // La página de REX lo lee al volver, para mostrar lo mismo.
        if (!amigos) try { File(pedido.getString("datos"), "ajustes").run { mkdirs(); File(this, limpio() + ".json").writeText(JSONObject().put("calidad", pedido.optString("calidad")).put("ajustes", suyosElegidos()).toString()) } } catch (_: Exception) {}
    }

    /* ---------------- controles ---------------- */
    private fun verMando() {
        cabeza("Controles")
        cuerpo.mas(renglon("Mover los botones", "›", if (propio) "Se guarda solo para este juego." else "Se guarda para todos los juegos de esta consola.") { moverBotones() })
        fun barra(t: String, clave: String, desde: Int, hasta: Int, normal: Int) = cuerpo.mas(seccion {
            mas(grupo(t))
            mas(SeekBar(this@RexPs1).apply { max = hasta - desde; progress = pref.getInt(clave, normal) - desde; setPadding(dp(8), dp(10), dp(8), dp(10)); progressTintList = android.content.res.ColorStateList.valueOf(LETRA); thumbTintList = progressTintList
                setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                    override fun onProgressChanged(s: SeekBar, n: Int, yo: Boolean) { if (yo) { pref.edit().putInt(clave, n + desde).apply(); mando.rehacer() } }
                    override fun onStartTrackingTouch(s: SeekBar) {}
                    override fun onStopTrackingTouch(s: SeekBar) {}
                }) })
        })
        barra("Tamaño de los botones", clave("tam"), 70, 140, 100)
        barra("Qué tanto se ven", clave("opacidad"), 10, 100, 55)
        cuerpo.mas(interruptor("Controles solo para este juego", propio) { ponerPropio(it); ver("mando") })
        cuerpo.mas(interruptor("Vibrar al tocar", pref.getBoolean("vibrar", true)) { pref.edit().putBoolean("vibrar", it).apply() })
        if (!psp) cuerpo.mas(interruptor("Palancas en la pantalla", conPalancas, if (consola == "ps1") "Solo para los juegos que las usan." else "") { si -> pref.edit().putBoolean(clave("palancas"), si).apply(); mando.rehacer(); orden("palancas", JSONObject().put("si", si)) })
        cuerpo.mas(seccion {
            mas(grupo("Botones de tu mando"))
            mas(letra(if (esperando != 0) "Ahora toca en tu mando el botón que quieres para «${NOMBRES[esperando]}». Con «Atrás» se cancela." else "Toca uno para cambiarlo.", 13f, if (esperando != 0) ACENTO else GRIS))
            if (esperando != 0) mas(boton("Cancelar") { esperando = 0; ver("mando") })
            val hoy = teclas.entries.associate { it.value to it.key }
            for ((b, n) in NOMBRES.filter { !psp || it.key !in listOf(L2, R2, L3, R3) }) mas(
                renglon(n, if (esperando == b) "toca tu mando" else hoy[b]?.let { k -> KeyEvent.keyCodeToString(k).removePrefix("KEYCODE_").removePrefix("BUTTON_").replace('_', ' ') } ?: "sin botón", c = if (esperando == b) ACENTO else LETRA) { esperando = b; ver("mando") })
            if (cambiadas().length() > 0) mas(boton("Dejar los de fábrica") { pref.edit().remove(clave("mapa")).apply(); rehacerTeclas(); ver("mando") })
        })
        cuerpo.mas(tarjetaMisBotones())
        cuerpo.mas(grupo("Otros"))
        if (consola == "ps1") {
            cuerpo.mas(interruptor("Dos jugadores", dos) { pref.edit().putBoolean("dos", it).apply(); soltar(); ver("mando") })
            if (dos) cuerpo.mas(letra(when (mandos().size) { 0 -> "Conecta un mando: será el jugador 2 y la pantalla el jugador 1."; 1 -> "Tu mando es el jugador 2 y la pantalla el jugador 1. Con otro mando, cada uno lleva el suyo."; else -> "Cada mando es un jugador." }, 13f, GRIS))
        }
        cuerpo.mas(interruptor("Botón de cámara rápida", pref.getBoolean(clave("rapido"), false), "Acelera mientras lo aprietas.") { pref.edit().putBoolean(clave("rapido"), it).apply(); mando.rehacer() })
        cuerpo.mas(interruptor("Cámara rápida siempre", rapido, "Sin sonido.") { rapido = it })
        cuerpo.mas(letra("Con un mando, los botones de la pantalla se esconden solos y este menú se abre con Select + Start.", 13f, GRIS))
    }
    internal val NOMBRES = linkedMapOf(X to "✕ Cruz", CIRCULO to "○ Círculo", CUADRO to "□ Cuadrado", TRIANGULO to "△ Triángulo", L1 to "L1", R1 to "R1", L2 to "L2", R2 to "R2",
        L3 to "L3", R3 to "R3", START to "Start", SELECT to "Select", ARRIBA to "Arriba", ABAJO to "Abajo", IZQ to "Izquierda", DER to "Derecha")

    fun misBotones() = try { JSONArray(pref.getString(clave("mios"), "[]")) } catch (_: Exception) { JSONArray() }
    internal fun guardarMios(l: JSONArray) { pref.edit().putString(clave("mios"), l.toString()).apply(); mando.rehacer(); ver("mando") }
    fun nombreDe(b: Int) = NOMBRES.filter { b and it.key != 0 }.values.joinToString("+") { it.substringBefore(' ') }
    /* Mover los botones: el juego queda en pausa, se arrastran y arriba hay una barra pequeña. */
    internal var barra: View? = null
    private fun moverBotones() {
        cerrarMenu(); pausa = true
        letrero?.let { raiz.removeView(it) }; letrero = null
        mando.visibility = View.VISIBLE; mando.moviendo = true; mando.invalidate()
        val antes = pref.getString(clave("sitios"), null)   // para «Cancelar»
        barra = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL; background = caja(FONDO); setPadding(dp(10), dp(6), dp(2), dp(6))
            mas(boton("Listo", true) { dejarDeMover() })
            mas(boton("Cancelar") { pref.edit().apply { if (antes == null) remove(clave("sitios")) else putString(clave("sitios"), antes) }.apply(); mando.rehacer(); dejarDeMover() })
            mas(boton("Más chico") { mando.crecer(-.1f) }); mas(boton("Más grande") { mando.crecer(.1f) }); mas(boton("Como venían") { mando.deFabrica() })
        }
        raiz.addView(barra, FrameLayout.LayoutParams(-2, -2, Gravity.CENTER))
        avisar("Arrastra un botón. El tamaño cambia en el último que tocaste.")
    }
    internal fun dejarDeMover() { grabando = null; barra?.let { raiz.removeView(it) }; barra = null; mando.moviendo = false; mando.invalidate(); abrirMenu("mando") }

    /** Botones táctiles. Se calculan de nuevo en cada toque: así ninguno se queda pegado y se puede deslizar el dedo. */
    @SuppressLint("ViewConstructor")
    class MandoPs1(private val yo: RexPs1) : View(yo) {
        private class B(val bit: Int, val x: Float, val y: Float, val r: Float, val t: String, val c: Int = 0xFFF3EEFE.toInt(), val k: String = t, val repite: Boolean = false, val combo: String? = null)
        private var bs = listOf<B>()
        private var cx = 0f; private var cy = 0f; private var cr = 0f
        private var mx = 0f; private var my = 0f; private var mr = 0f; private var rx = 0f
        private var palos = listOf<Pair<Float, Float>>(); private var prs = floatArrayOf(0f, 0f)
        private val dedoPalo = HashMap<Int, Int>()
        private val pos = FloatArray(4)
        private var bits = 0
        private val p = Paint(Paint.ANTI_ALIAS_FLAG); private val dibujo = Path(); private val rect = RectF()

        override fun onSizeChanged(w: Int, h: Int, a: Int, b: Int) = rehacer()

        /* Sitios propios: se guardan como parte de la pantalla, para que sirvan aunque cambie el tamaño. */
        var moviendo = false
        private var elegido: String? = null
        private var dx = 0f; private var dy = 0f
        private var mios = JSONObject()
        private val clave get() = yo.clave("sitios")
        private fun sitio(k: String, x: Float, y: Float): Triple<Float, Float, Float> {
            val s = mios.optJSONArray(k) ?: return Triple(x, y, 1f)
            return Triple(s.getDouble(0).toFloat() * width, s.getDouble(1).toFloat() * height, s.getDouble(2).toFloat())
        }
        private fun guardarSitio(k: String, x: Float, y: Float, tam: Float) {
            mios.put(k, JSONArray(listOf((x / width).coerceIn(.02f, .98f).toDouble(), (y / height).coerceIn(.04f, .96f).toDouble(), tam.coerceIn(.5f, 2f).toDouble())))
            yo.pref.edit().putString(clave, mios.toString()).apply(); rehacer()
        }
        private fun piezas() = bs.map { Triple(it.k, it.x to it.y, it.r) } + Triple("cruz", cx to cy, cr) + palos.mapIndexed { k, q -> Triple("palo$k", q, prs[k]) }
        fun crecer(n: Float) {
            val q = piezas().firstOrNull { it.first == elegido } ?: return yo.avisar("Primero toca el botón que quieres cambiar")
            guardarSitio(q.first, q.second.first, q.second.second, (mios.optJSONArray(q.first)?.getDouble(2)?.toFloat() ?: 1f) + n)
        }
        fun deFabrica() { yo.pref.edit().remove(clave).apply(); elegido = null; rehacer() }
        private fun mover(e: MotionEvent) {
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    val q = piezas().minByOrNull { hypot(e.x - it.second.first, e.y - it.second.second) / it.third }?.takeIf { hypot(e.x - it.second.first, e.y - it.second.second) < it.third * 1.8f }
                    elegido = q?.first; q?.let { dx = it.second.first - e.x; dy = it.second.second - e.y }; invalidate()
                }
                MotionEvent.ACTION_MOVE -> elegido?.let { guardarSitio(it, e.x + dx, e.y + dy, mios.optJSONArray(it)?.getDouble(2)?.toFloat() ?: 1f) }
            }
        }
        fun rehacer() {
            val w = width.toFloat(); val h = height.toFloat()
            if (w == 0f) return
            val u = min(min(w, h) * 0.1f * yo.pref.getInt(yo.clave("tam"), 100) / 100f, w / 16f)
            val conPalos = yo.conPalancas
            cr = 1.9f * u; cx = 2.5f * u; cy = h - (if (conPalos) 4.6f else 2.9f) * u
            val by = if (yo.psp) h - 2.9f * u else cy
            val ax = w - 2.6f * u; val s = 1.25f * u; val r = 0.72f * u
            bs = listOf(B(RexPs1.X, ax, by + s, r, "x", 0xFF7DA8FF.toInt()), B(CIRCULO, ax + s, by, r, "o", 0xFFFF6B81.toInt()), B(CUADRO, ax - s, by, r, "c", 0xFFFF9FE0.toInt()), B(TRIANGULO, ax, by - s, r, "t", 0xFF59D99D.toInt()),
                B(L2, 1.4f * u, 0.9f * u, 0.7f * u, "L2"), B(L1, (if (yo.psp) 1.8f else 3.7f) * u, 0.9f * u, 0.7f * u, "L1"), B(R1, w - (if (yo.psp) 1.8f else 3.7f) * u, 0.9f * u, 0.7f * u, "R1"), B(R2, w - 1.4f * u, 0.9f * u, 0.7f * u, "R2"),
                B(SELECT, w / 2 - 1.5f * u, h - 0.7f * u, 0.5f * u, "SELECT"), B(START, w / 2 + 1.5f * u, h - 0.7f * u, 0.5f * u, "START")).filter { !yo.psp || it.bit != L2 && it.bit != R2 }
            val m = yo.misBotones()
            bs = bs + (0 until minOf(m.length(), RexMandos.TOPE_BOTONES)).map { i -> val o = m.getJSONObject(i); val (xx, yy) = RexMandos.sitioMio(i); val id = o.optString("id", "$i")
                B(o.optInt("b"), w - xx * u, by + yy * u, .72f * u, yo.tituloDe(o), 0xFFFFD34D.toInt(), "mio$id", o.optBoolean("r"), if (o.has("s")) id else null) } +
                (if (yo.pref.getBoolean(yo.clave("rapido"), false)) listOf(B(RAPIDO, w / 2, h - 2.1f * u, .6f * u, "»»", k = "⏩")) else emptyList())
            mx = w / 2 - 0.75f * u; rx = w / 2 + 0.75f * u; my = 0.7f * u; mr = 0.55f * u
            mios = try { JSONObject(yo.pref.getString(clave, "{}")!!) } catch (_: Exception) { JSONObject() }
            bs = bs.map { q -> sitio(q.k, q.x, q.y).let { (x, y, k) -> B(q.bit, x, y, q.r * k, q.t, q.c, q.k, q.repite, q.combo) } }
            sitio("cruz", cx, cy).let { (x, y, k) -> cx = x; cy = y; cr *= k }
            palos = if (conPalos) listOf(5.2f * u to h - 1.6f * u, w - 5.2f * u to h - 1.6f * u).take(if (yo.psp) 1 else 2) else emptyList()
            palos = palos.mapIndexed { k, q -> sitio("palo$k", q.first, q.second).let { (x, y, n) -> prs[k] = 1.2f * u * n; x to y } }
            invalidate()
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            if (moviendo) { mover(e); return true }
            val i = e.actionIndex; val id = e.getPointerId(i); val x = e.getX(i); val y = e.getY(i)
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                    if (hypot(x - w2(), y - my) < mr * 3.2f && y < my + mr * 1.7f) { soltar(); yo.abrirMenu(if (x < w2()) null else "trucos"); return true }
                    palos.forEachIndexed { k, q -> if (hypot(x - q.first, y - q.second) < prs[k] * 1.3f) dedoPalo[id] = k }
                }
                MotionEvent.ACTION_CANCEL -> { soltar(); return true }
            }
            val fuera = when (e.actionMasked) { MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> id; else -> -1 }
            var b = 0; var solos = 0; var firmes = 0
            val tocados = HashSet<String>()
            pos.fill(0f)
            for (k in 0 until e.pointerCount) {
                val d = e.getPointerId(k)
                if (d == fuera) continue
                val px = e.getX(k); val py = e.getY(k)
                val palo = dedoPalo[d]
                if (palo != null) {
                    var dx = (px - palos[palo].first) / prs[palo]; var dy = (py - palos[palo].second) / prs[palo]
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
                for (q in bs) if (hypot(px - q.x, py - q.y) < q.r * 1.35f) { q.combo?.let { tocados.add(it) }; b = b or q.bit; if (q.repite) solos = solos or q.bit else firmes = firmes or q.bit }
            }
            if (fuera >= 0) dedoPalo.remove(fuera)
            if (b and bits.inv() != 0 && yo.pref.getBoolean("vibrar", true)) performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
            bits = b; yo.repetir(solos and firmes.inv())
            // Una combinación arranca al tocarla y se hace entera, aunque se suelte.
            for (id in tocados - combos) { if (yo.barra == null) yo.hacerCombo(id); if (yo.pref.getBoolean("vibrar", true)) performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY) }
            combos = tocados
            yo.tocar(b, corto(pos[0]), corto(pos[1]), corto(pos[2]), corto(pos[3]))
            invalidate()
            return true
        }
        private fun w2() = width / 2f
        private var combos = setOf<String>()
        private fun corto(f: Float) = (f * 32767).toInt()
        private fun soltar() { dedoPalo.clear(); pos.fill(0f); bits = 0; combos = setOf(); yo.tocar(0, 0, 0, 0, 0); invalidate() }

        override fun onDraw(c: Canvas) {
            val op = yo.pref.getInt(yo.clave("opacidad"), 55) / 100f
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
                val si = if (q.combo != null) q.combo in combos else bits and q.bit == q.bit
                val mio = q.k.startsWith("mio")
                if (mio || q.t.length > 1) {
                    // Los propios van en columnas juntas: no se ensanchan y el nombre se achica hasta caber.
                    val an = q.r * if (mio) 1.15f else if (q.t.length > 2) 1.9f else 1.35f
                    rect.set(q.x - an, q.y - q.r * .72f, q.x + an, q.y + q.r * .72f)
                    pinta(if (si) ACENTO else 0xFF000000.toInt(), if (si) .9f else .45f, false); c.drawRoundRect(rect, q.r * .7f, q.r * .7f, p)
                    pinta(q.c, 1f, false); p.textAlign = Paint.Align.CENTER; p.isFakeBoldText = true; p.textSize = q.r * if (q.t.length > 2) .72f else .85f
                    if (mio) p.measureText(q.t).let { if (it > an * 1.85f) p.textSize *= an * 1.85f / it }
                    c.drawText(q.t, q.x, q.y + p.textSize * .36f, p)
                } else {
                    pinta(if (si) q.c else 0xFF000000.toInt(), if (si) .6f else .45f, false); c.drawCircle(q.x, q.y, q.r, p)
                    pinta(q.c, 1f, true); p.strokeWidth = q.r * .13f
                    val k = q.r * .42f
                    when (q.t) {
                        "x", "✕" -> { c.drawLine(q.x - k, q.y - k, q.x + k, q.y + k, p); c.drawLine(q.x - k, q.y + k, q.x + k, q.y - k, p) }
                        "o", "○" -> c.drawCircle(q.x, q.y, k * 1.1f, p)
                        "c", "□" -> c.drawRect(q.x - k, q.y - k, q.x + k, q.y + k, p)
                        else -> { dibujo.rewind(); dibujo.moveTo(q.x, q.y - k * 1.2f); dibujo.lineTo(q.x + k * 1.15f, q.y + k * .8f); dibujo.lineTo(q.x - k * 1.15f, q.y + k * .8f); dibujo.close(); c.drawPath(dibujo, p) }
                    }
                }
            }
            palos.forEachIndexed { k, q ->
                val pr = prs[k]
                pinta(0xFF000000.toInt(), .45f, false); c.drawCircle(q.first, q.second, pr, p)
                pinta(LETRA, .9f, false); c.drawCircle(q.first + pos[k * 2] * pr * .5f, q.second + pos[k * 2 + 1] * pr * .5f, pr * .5f, p)
            }
            if (moviendo) for (q in piezas()) {
                p.style = Paint.Style.STROKE; p.color = if (q.first == elegido) ACENTO else LETRA; p.alpha = if (q.first == elegido) 255 else 110; p.strokeWidth = yo.dp(2).toFloat()
                c.drawCircle(q.second.first, q.second.second, q.third * 1.25f, p)
            }
            // Menú ☰
            pinta(0xFF000000.toInt(), .5f, false); c.drawCircle(mx, my, mr, p)
            pinta(LETRA, 1f, true); p.strokeWidth = mr * .14f
            for (k in -1..1) c.drawLine(mx - mr * .45f, my + k * mr * .33f, mx + mr * .45f, my + k * mr * .33f, p)
            // ⚡ Trucos de una
            pinta(0xFF000000.toInt(), .5f, false); c.drawCircle(rx, my, mr, p)
            pinta(LETRA, 1f, false); dibujo.rewind()
            listOf(.12f to -.62f, -.42f to .12f, -.04f to .12f, -.14f to .62f, .42f to -.14f, .04f to -.14f).forEachIndexed { k, (a, b) -> if (k == 0) dibujo.moveTo(rx + a * mr, my + b * mr) else dibujo.lineTo(rx + a * mr, my + b * mr) }
            dibujo.close(); c.drawPath(dibujo, p)
        }
    }
}
