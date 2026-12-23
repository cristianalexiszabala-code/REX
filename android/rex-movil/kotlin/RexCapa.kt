// Mando de REX encima de Moonlight: ventana superpuesta con mando táctil + burbuja de REX.
// Manda el ESTADO COMPLETO del mando por UDP al PC cada 8 ms (y al instante cuando cambia).
// Protocolo: /mnt/project-files/mando_celular/PROTOCOLO.md · PC: src-tauri/src/mando.rs
// preparar_android.ps1 lo copia junto a MainActivity.kt y lo registra en el manifiesto.
// Firmado: CAZU
package com.cazu.rex.movil

import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.RectF
import android.hardware.input.InputManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.Process
import android.provider.Settings
import android.util.Base64
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.InputDevice
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.URL
import java.security.MessageDigest
import java.util.concurrent.locks.LockSupport
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min

class RexCapa : Service() {
    companion object {
        const val ABRIR = "com.cazu.rex.CAPA_ABRIR"
        const val CERRAR = "com.cazu.rex.CAPA_CERRAR"
        const val CANAL = "rex_capa"
        // Bits XInput (iguales a mando.rs)
        const val ARRIBA = 0x1; const val ABAJO = 0x2; const val IZQ = 0x4; const val DER = 0x8
        const val START = 0x10; const val BACK = 0x20; const val L3 = 0x40; const val R3 = 0x80
        const val LB = 0x100; const val RB = 0x200; const val A = 0x1000; const val B = 0x2000
        const val X = 0x4000; const val Y = 0x8000
    }

    // ---- estado del mando (lo escribe la vista, lo lee el hilo que envía) ----
    private val cerrojo = Object()
    @Volatile private var botones = 0
    @Volatile private var lx = 0; @Volatile private var ly = 0
    @Volatile private var rx = 0; @Volatile private var ry = 0
    @Volatile private var lt = 0; @Volatile private var rt = 0

    // ---- conexión ----
    private var base = ""; private var llave = ""; private var salida = ""
    @Volatile private var destino: InetAddress? = null
    @Volatile private var puerto = 0
    @Volatile private var clave: ByteArray? = null
    @Volatile private var vivo = false
    @Volatile private var mandoVisible = true
    private var hilo: Thread? = null

    // ---- ventanas ----
    private lateinit var wm: WindowManager
    private var mando: VistaMando? = null
    private var mandoLp: WindowManager.LayoutParams? = null
    private var mandoPuesto = false
    private var burbuja: TextView? = null
    private var menu: LinearLayout? = null
    private val ui = Handler(Looper.getMainLooper())
    // Mando real (Bluetooth/USB) en el celular: Moonlight ya lo manda al PC → el táctil se esconde solo.
    private var porMandoReal = false
    private val oyente = object : InputManager.InputDeviceListener {
        override fun onInputDeviceAdded(id: Int) = revisarMandoReal()
        override fun onInputDeviceRemoved(id: Int) = revisarMandoReal()
        override fun onInputDeviceChanged(id: Int) = revisarMandoReal()
    }
    private val prefs by lazy { getSharedPreferences("rex_capa", MODE_PRIVATE) }

    override fun onBind(i: Intent?): IBinder? = null

    override fun onStartCommand(i: Intent?, flags: Int, startId: Int): Int {
        if (i?.action == CERRAR) { cerrarTodo(); return START_NOT_STICKY }
        primerPlano()
        if (!Settings.canDrawOverlays(this)) {
            Toast.makeText(this, "Falta el permiso «Mostrar sobre otras apps» para REX", Toast.LENGTH_LONG).show()
            cerrarTodo(); return START_NOT_STICKY
        }
        base = i?.getStringExtra("base") ?: base
        llave = i?.getStringExtra("llave") ?: llave
        salida = i?.getStringExtra("salida") ?: salida
        val p = i?.getIntExtra("puerto", 0) ?: 0
        val c = i?.getStringExtra("clave")
        if (p > 0 && c != null) usarSesion(p, c)
        else Thread { abrirSesion() }.start()
        wm = getSystemService(WINDOW_SERVICE) as WindowManager
        if (mando == null) ponerVentanas()
        if (hilo == null) {
            arrancarEnvio()
            (getSystemService(INPUT_SERVICE) as InputManager).registerInputDeviceListener(oyente, ui)
            revisarMandoReal()
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        vivo = false
        hilo?.let { LockSupport.unpark(it) }
        try { (getSystemService(INPUT_SERVICE) as InputManager).unregisterInputDeviceListener(oyente) } catch (_: Exception) {}
        quitarVentanas()
        super.onDestroy()
    }

    // ---------------- servicio en primer plano (Android no lo mata detrás de Moonlight) ----------------
    private fun primerPlano() {
        val nm = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= 26)
            nm.createNotificationChannel(NotificationChannel(CANAL, "Mando de REX", NotificationManager.IMPORTANCE_LOW))
        val cerrar = PendingIntent.getService(this, 1, Intent(this, RexCapa::class.java).setAction(CERRAR),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        @Suppress("DEPRECATION")
        val b = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CANAL) else Notification.Builder(this)
        val n = b.setSmallIcon(applicationInfo.icon)
            .setContentTitle("Mando de REX activo")
            .setContentText("Encima de Moonlight. Toca la burbuja ⚡ para opciones.")
            .setOngoing(true)
            .addAction(Notification.Action.Builder(null, "Cerrar mando", cerrar).build())
            .build()
        if (Build.VERSION.SDK_INT >= 34) startForeground(7, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        else startForeground(7, n)
    }

    // ---------------- sesión con el PC ----------------
    private fun usarSesion(p: Int, claveB64: String) {
        val host = try { URL(base).host } catch (e: Exception) { "" }
        Thread {
            try {
                destino = InetAddress.getByName(host)
                clave = Base64.decode(claveB64, Base64.DEFAULT)
                puerto = p
            } catch (e: Exception) { avisar("No encuentro el PC: $host") }
        }.start()
    }

    /** Pide al PC una sesión nueva (mando_abrir). Se usa al «Reconectar» o si no vino del WebView. */
    private fun abrirSesion() {
        try {
            val r = llamar("mando_abrir", if (salida.isEmpty()) "{}" else "{\"salida\":\"$salida\"}")
            val ok = Regex("\"puerto\"\\s*:\\s*(\\d+)").find(r)?.groupValues?.get(1)?.toInt()
            val c = Regex("\"clave\"\\s*:\\s*\"([^\"]+)\"").find(r)?.groupValues?.get(1)
            if (ok == null || c == null) {
                val err = Regex("\"error\"\\s*:\\s*\"([^\"]+)\"").find(r)?.groupValues?.get(1)
                avisar(err ?: "El PC no abrió el mando"); return
            }
            destino = InetAddress.getByName(URL(base).host)
            clave = Base64.decode(c, Base64.DEFAULT)
            puerto = ok
            avisar("🎮 Mando conectado al PC")
        } catch (e: Exception) { avisar("No llego al PC. ¿REX sigue abierto?") }
    }

    private fun llamar(cmd: String, cuerpo: String): String {
        val c = URL("$base/api/llamar/$cmd").openConnection() as HttpURLConnection
        c.connectTimeout = 4000; c.readTimeout = 8000
        c.requestMethod = "POST"; c.doOutput = true
        c.setRequestProperty("Content-Type", "application/json")
        c.setRequestProperty("Authorization", "Bearer $llave")
        c.outputStream.use { it.write(cuerpo.toByteArray()) }
        val s = (if (c.responseCode < 400) c.inputStream else c.errorStream)
        return s?.bufferedReader()?.use { it.readText() } ?: ""
    }

    private fun avisar(t: String) = ui.post { Toast.makeText(this, t, Toast.LENGTH_SHORT).show() }

    private fun hayMandoReal() = InputDevice.getDeviceIds().any { id ->
        val d = InputDevice.getDevice(id) ?: return@any false
        !d.isVirtual && (d.sources and InputDevice.SOURCE_GAMEPAD == InputDevice.SOURCE_GAMEPAD ||
            d.sources and InputDevice.SOURCE_JOYSTICK == InputDevice.SOURCE_JOYSTICK)
    }

    /** Mando real conectado: esconde el táctil y cierra el mando virtual del PC (no hay dos jugadores 1).
     *  Al desconectarlo vuelve el táctil y pide sesión nueva. La burbuja ⚡ se queda siempre. */
    private fun revisarMandoReal() {
        val hay = hayMandoReal()
        if (hay && !porMandoReal && mandoVisible) {
            porMandoReal = true; ponerVisible(false)
            clave = null; Thread { try { llamar("mando_cerrar", "{}") } catch (_: Exception) {} }.start()
            avisar("🎮 Mando real conectado: uso ese (el táctil se esconde)")
        } else if (!hay && porMandoReal) {
            porMandoReal = false; ponerVisible(true)
            Thread { abrirSesion() }.start()
        }
    }

    /** v0.41: esconder ya no es solo «invisible». Android 12+ no deja pasar los toques a
     *  Moonlight por una ventana superpuesta aunque esté vacía: se QUITA la ventana del mando
     *  y se vuelve a poner. La burbuja cambia a 🎮 y un toque en ella devuelve el mando. */
    private fun ponerVisible(si: Boolean) {
        mandoVisible = si
        val v = mando ?: return
        v.soltarTodo()
        try {
            if (si && !mandoPuesto) { wm.addView(v, mandoLp); mandoPuesto = true }
            if (!si && mandoPuesto) { wm.removeView(v); mandoPuesto = false }
        } catch (_: Exception) {}
        burbuja?.text = if (si) "⚡" else "🎮"
    }

    /** Botón 👆 del mando y opción del menú: tocar la pantalla de Moonlight (elegir juego, menús). */
    fun modoTocar() {
        cerrarMenu(); ponerVisible(false)
        avisar("👆 Ya puedes tocar la pantalla. Toca 🎮 para volver al mando")
    }

    // ---------------- envío UDP ----------------
    private fun arrancarEnvio() {
        vivo = true
        hilo = Thread {
            try { Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO) } catch (_: Exception) {}
            val sock = try { DatagramSocket() } catch (e: Exception) { return@Thread }
            val sha = MessageDigest.getInstance("SHA-256")
            val buf = ByteArray(28)
            val pkt = DatagramPacket(buf, 28)
            var seq = 0
            var ultimo = 0L
            while (vivo) {
                val d = destino; val k = clave; val pt = puerto
                // Con el mando escondido basta 10 veces/s (mantiene la sesión; el PC suelta a los 250 ms).
                val paso = if (mandoVisible) 8_000_000L else 100_000_000L
                val ahora = System.nanoTime()
                if (d != null && k != null && pt > 0) {
                    synchronized(cerrojo) {
                        seq++
                        escribir(buf, seq, if (mandoVisible) botones else 0,
                            if (mandoVisible) intArrayOf(lx, ly, rx, ry, lt, rt) else IntArray(6))
                    }
                    sha.reset(); sha.update(k); sha.update(buf, 0, 20)
                    System.arraycopy(sha.digest(), 0, buf, 20, 8)
                    pkt.address = d; pkt.port = pt
                    try { sock.send(pkt) } catch (_: Exception) {}
                    ultimo = ahora
                }
                // Duerme hasta el próximo envío; un cambio en el mando lo despierta al instante.
                LockSupport.parkNanos(max(1_000_000L, paso - (System.nanoTime() - ultimo)))
            }
            // Al cerrar: soltar todo en el PC.
            try { val d = destino; val k = clave
                if (d != null && k != null) {
                    escribir(buf, ++seq, 0, IntArray(6))
                    sha.reset(); sha.update(k); sha.update(buf, 0, 20)
                    System.arraycopy(sha.digest(), 0, buf, 20, 8)
                    pkt.address = d; pkt.port = puerto; sock.send(pkt)
                } } catch (_: Exception) {}
            sock.close()
        }.also { it.start() }
    }

    private fun escribir(b: ByteArray, seq: Int, bot: Int, ej: IntArray) {
        b[0] = 'R'.code.toByte(); b[1] = 'X'.code.toByte(); b[2] = 'M'.code.toByte(); b[3] = '1'.code.toByte()
        for (i in 0..3) b[4 + i] = (seq ushr (8 * i)).toByte()
        b[8] = bot.toByte(); b[9] = (bot ushr 8).toByte()
        for (j in 0..3) { b[10 + 2 * j] = ej[j].toByte(); b[11 + 2 * j] = (ej[j] shr 8).toByte() }
        b[18] = ej[4].toByte(); b[19] = ej[5].toByte()
    }

    /** La vista avisa que algo cambió: se manda ya, sin esperar los 8 ms. */
    fun cambio(bot: Int, l: IntArray) {
        synchronized(cerrojo) { botones = bot; lx = l[0]; ly = l[1]; rx = l[2]; ry = l[3]; lt = l[4]; rt = l[5] }
        hilo?.let { LockSupport.unpark(it) }
    }

    // ---------------- ventanas superpuestas ----------------
    private fun tipo() = if (Build.VERSION.SDK_INT >= 26) WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
        else @Suppress("DEPRECATION") WindowManager.LayoutParams.TYPE_PHONE

    @SuppressLint("ClickableViewAccessibility")
    private fun ponerVentanas() {
        val v = VistaMando(this)
        v.escala = prefs.getFloat("escala", 1f); v.opacidad = prefs.getFloat("opacidad", 0.55f)
        val lp = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT, tipo(),
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED, PixelFormat.TRANSLUCENT)
        if (Build.VERSION.SDK_INT >= 28)
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        mando = v; mandoLp = lp
        v.ocultos = prefs.getStringSet("ocultos", emptySet())!!.toSet()

        // Burbuja ⚡ que se arrastra; un toque abre el menú.
        val d = resources.displayMetrics.density
        val bb = TextView(this).apply {
            text = "⚡"; textSize = 20f; gravity = Gravity.CENTER; setTextColor(Color.WHITE)
            background = android.graphics.drawable.GradientDrawable().apply {
                shape = android.graphics.drawable.GradientDrawable.OVAL
                colors = intArrayOf(Color.parseColor("#7C5CFF"), Color.parseColor("#22D3EE"))
                setStroke((2 * d).toInt(), Color.WHITE)
            }
            alpha = 0.85f
        }
        val tam = (48 * d).toInt()
        val bp = WindowManager.LayoutParams(tam, tam, tipo(),
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT).apply {
            gravity = Gravity.TOP or Gravity.START
            x = prefs.getInt("bx", (8 * d).toInt()); y = prefs.getInt("by", (120 * d).toInt())
        }
        var ox = 0f; var oy = 0f; var sx = 0; var sy = 0; var movio = false
        bb.setOnTouchListener { _, e ->
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> { ox = e.rawX; oy = e.rawY; sx = bp.x; sy = bp.y; movio = false }
                MotionEvent.ACTION_MOVE -> {
                    if (hypot(e.rawX - ox, e.rawY - oy) > 12 * d) movio = true
                    if (movio) { bp.x = sx + (e.rawX - ox).toInt(); bp.y = sy + (e.rawY - oy).toInt(); wm.updateViewLayout(bb, bp) }
                }
                MotionEvent.ACTION_UP -> when {
                    movio -> prefs.edit().putInt("bx", bp.x).putInt("by", bp.y).apply()
                    // En modo «tocar la pantalla» un toque devuelve el mando directo.
                    !mandoVisible && !porMandoReal -> { cerrarMenu(); ponerVisible(true) }
                    else -> alternarMenu(bp)
                }
            }
            true
        }
        wm.addView(bb, bp); burbuja = bb
        // Empieza dejando tocar la pantalla: primero se elige el juego en Moonlight.
        ponerVisible(false)
        avisar("Elige el juego en Moonlight y luego toca 🎮 para poner el mando")
    }

    private fun alternarMenu(bp: WindowManager.LayoutParams) {
        menu?.let { wm.removeView(it); menu = null; return }
        val d = resources.displayMetrics.density
        val m = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding((10 * d).toInt(), (8 * d).toInt(), (10 * d).toInt(), (8 * d).toInt())
            background = android.graphics.drawable.GradientDrawable().apply {
                cornerRadius = 14 * d; setColor(Color.argb(235, 20, 18, 34)); setStroke((1 * d).toInt(), Color.parseColor("#7C5CFF"))
            }
        }
        fun opcion(t: String, f: () -> Unit) = m.addView(TextView(this).apply {
            text = t; textSize = 15f; setTextColor(Color.WHITE)
            setPadding((8 * d).toInt(), (9 * d).toInt(), (8 * d).toInt(), (9 * d).toInt())
            setOnClickListener { f() }
        })
        val v = mando
        if (mandoVisible) opcion("👆 Tocar la pantalla (elegir juego, menús)") { modoTocar() }
        else opcion("🎮 Volver al mando de REX") {
            ponerVisible(true); cerrarMenu()
            // Lo mostró a mano con el mando real puesto: sesión nueva con el PC.
            if (porMandoReal) { porMandoReal = false; Thread { abrirSesion() }.start() }
        }
        opcion("⚙ Elegir qué botones se ven") { cerrarMenu(); elegirBotones(bp) }
        opcion("➕ Mando más grande") { v?.let { it.escala = min(1.5f, it.escala + 0.1f); guardar(it) } }
        opcion("➖ Mando más pequeño") { v?.let { it.escala = max(0.6f, it.escala - 0.1f); guardar(it) } }
        opcion("👁 Más / menos transparente") { v?.let { it.opacidad = if (it.opacidad > 0.3f) it.opacidad - 0.15f else 0.85f; guardar(it) } }
        opcion("🔄 Reconectar con el PC") { cerrarMenu(); Thread { abrirSesion() }.start() }
        opcion("⚡ Abrir REX (trucos, partidas)") {
            cerrarMenu()
            packageManager.getLaunchIntentForPackage(packageName)?.let {
                it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT); startActivity(it)
            }
        }
        opcion("✖ Cerrar mando de REX") { cerrarTodo() }
        val mp = WindowManager.LayoutParams(WindowManager.LayoutParams.WRAP_CONTENT, WindowManager.LayoutParams.WRAP_CONTENT, tipo(),
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_WATCH_OUTSIDE_TOUCH or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN, PixelFormat.TRANSLUCENT).apply {
            gravity = Gravity.TOP or Gravity.START; x = bp.x + (52 * d).toInt(); y = bp.y
        }
        m.setOnTouchListener { _, e -> if (e.actionMasked == MotionEvent.ACTION_OUTSIDE) cerrarMenu(); false }
        wm.addView(m, mp); menu = m
    }

    private fun cerrarMenu() { menu?.let { try { wm.removeView(it) } catch (_: Exception) {} }; menu = null }

    /** v0.41: cada jugador elige qué grupos de botones quiere (se guarda en el celular). */
    private fun elegirBotones(bp: WindowManager.LayoutParams) {
        val d = resources.displayMetrics.density
        val ocultos = prefs.getStringSet("ocultos", emptySet())!!.toMutableSet()
        val m = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding((12 * d).toInt(), (10 * d).toInt(), (12 * d).toInt(), (10 * d).toInt())
            background = android.graphics.drawable.GradientDrawable().apply {
                cornerRadius = 14 * d; setColor(Color.argb(240, 20, 18, 34)); setStroke((1 * d).toInt(), Color.parseColor("#7C5CFF"))
            }
        }
        m.addView(TextView(this).apply { text = "Botones que quieres ver"; textSize = 16f; setTextColor(Color.WHITE); setPadding(0, 0, 0, (6 * d).toInt()) })
        for ((g, t) in VistaMando.GRUPOS) m.addView(TextView(this).apply {
            fun pinta() { text = (if (g in ocultos) "⬜  " else "✅  ") + t }
            pinta(); textSize = 15f; setTextColor(Color.WHITE)
            setPadding((4 * d).toInt(), (9 * d).toInt(), (4 * d).toInt(), (9 * d).toInt())
            setOnClickListener {
                if (!ocultos.remove(g)) ocultos.add(g)
                pinta(); prefs.edit().putStringSet("ocultos", ocultos.toSet()).apply()
                mando?.let { v -> v.ocultos = ocultos.toSet(); v.soltarTodo(); v.invalidate() }
            }
        })
        m.addView(TextView(this).apply {
            text = "✓ Listo"; textSize = 15f; setTextColor(Color.parseColor("#22D3EE")); gravity = Gravity.CENTER
            setPadding(0, (10 * d).toInt(), 0, (4 * d).toInt()); setOnClickListener { cerrarMenu() }
        })
        val mp = WindowManager.LayoutParams(WindowManager.LayoutParams.WRAP_CONTENT, WindowManager.LayoutParams.WRAP_CONTENT, tipo(),
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN, PixelFormat.TRANSLUCENT).apply {
            gravity = Gravity.TOP or Gravity.START; x = bp.x + (52 * d).toInt(); y = max(0, bp.y - (60 * d).toInt())
        }
        wm.addView(m, mp); menu = m
    }

    private fun guardar(v: VistaMando) {
        prefs.edit().putFloat("escala", v.escala).putFloat("opacidad", v.opacidad).apply(); v.rehacer()
    }

    private fun quitarVentanas() {
        if (!::wm.isInitialized) return
        for (w in listOf<View?>(menu, burbuja, if (mandoPuesto) mando else null)) try { if (w != null) wm.removeView(w) } catch (_: Exception) {}
        menu = null; burbuja = null; mando = null; mandoPuesto = false
    }

    private fun cerrarTodo() {
        vivo = false
        if (base.isNotEmpty()) Thread { try { llamar("mando_cerrar", "{}") } catch (_: Exception) {} }.start()
        if (Build.VERSION.SDK_INT >= 24) stopForeground(STOP_FOREGROUND_REMOVE) else @Suppress("DEPRECATION") stopForeground(true)
        stopSelf()
    }
}

/** El mando táctil. Multitáctil: cada dedo agarra un control; deslizar cambia de botón. */
@SuppressLint("ViewConstructor")
class VistaMando(private val capa: RexCapa) : View(capa) {
    var escala = 1f
    var opacidad = 0.55f
    /** Grupos que el jugador escondió (⚙ Elegir qué botones se ven). */
    var ocultos: Set<String> = emptySet()

    companion object {
        val GRUPOS = listOf("cruz" to "Cruz (flechas)", "palo0" to "Joystick izquierdo", "palo1" to "Joystick derecho",
            "abxy" to "A B X Y", "lbrb" to "LB y RB", "ltrt" to "LT y RT", "menu" to "⧉ y ☰ (menú)", "l3r3" to "L3 y R3")
        private fun grupo(n: String) = when (n) {
            "▲", "▼", "◀", "▶" -> "cruz"; "A", "B", "X", "Y" -> "abxy"; "LB", "RB" -> "lbrb"; "LT", "RT" -> "ltrt"
            "⧉", "☰" -> "menu"; "L3", "R3" -> "l3r3"; else -> ""
        }
    }
    private fun visible(c: Control) = (if (c.palo >= 0) "palo${c.palo}" else grupo(c.nombre)) !in ocultos

    private class Control(val nombre: String, val bit: Int, var x: Float = 0f, var y: Float = 0f, var r: Float = 0f,
                          val palo: Int = -1, val gatillo: Int = -1, val ancho: Boolean = false)

    // palo: 0 = izquierdo, 1 = derecho. gatillo: 0 = LT, 1 = RT.
    private val ctr = listOf(
        Control("", 0, palo = 0), Control("", 0, palo = 1),
        Control("▲", RexCapa.ARRIBA), Control("▼", RexCapa.ABAJO), Control("◀", RexCapa.IZQ), Control("▶", RexCapa.DER),
        Control("A", RexCapa.A), Control("B", RexCapa.B), Control("X", RexCapa.X), Control("Y", RexCapa.Y),
        Control("LB", RexCapa.LB, ancho = true), Control("RB", RexCapa.RB, ancho = true),
        Control("LT", 0, gatillo = 0, ancho = true), Control("RT", 0, gatillo = 1, ancho = true),
        Control("⧉", RexCapa.BACK), Control("☰", RexCapa.START), Control("L3", RexCapa.L3), Control("R3", RexCapa.R3),
        Control("👆", 0),   // v0.41: dejar de mandar botones y tocar la pantalla de Moonlight
    )
    private val dedo = HashMap<Int, Control>()          // id del dedo → control
    private val palo = Array(2) { FloatArray(2) }       // -1..1
    private val pinta = Paint(Paint.ANTI_ALIAS_FLAG)
    private val letra = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER; isFakeBoldText = true }
    private val colores = mapOf("A" to 0xFF3DDC84.toInt(), "B" to 0xFFFF5370.toInt(), "X" to 0xFF4FC3F7.toInt(), "Y" to 0xFFFFD54F.toInt())

    override fun onSizeChanged(w: Int, h: Int, ow: Int, oh: Int) = rehacer()

    fun rehacer() {
        val w = width.toFloat(); val h = height.toFloat()
        if (w == 0f) return
        val u = min(w, h) * 0.1f * escala
        fun p(n: String, x: Float, y: Float, r: Float) { ctr.first { it.nombre == n && it.palo < 0 }.apply { this.x = x; this.y = y; this.r = r } }
        ctr[0].apply { x = 2.6f * u; y = h - 2.6f * u; r = 1.5f * u }            // palo izquierdo
        ctr[1].apply { x = w - 5.6f * u; y = h - 2.0f * u; r = 1.2f * u }        // palo derecho
        val cx = 2.6f * u; val cy = h - 6.6f * u; val o = 1.05f * u; val br = 0.55f * u
        p("▲", cx, cy - o, br); p("▼", cx, cy + o, br); p("◀", cx - o, cy, br); p("▶", cx + o, cy, br)
        val ax = w - 2.4f * u; val ay = h - 5.4f * u; val oa = 1.15f * u; val ar = 0.62f * u
        p("A", ax, ay + oa, ar); p("B", ax + oa, ay, ar); p("X", ax - oa, ay, ar); p("Y", ax, ay - oa, ar)
        p("LT", 1.8f * u, 0.9f * u, 0.55f * u); p("LB", 1.8f * u, 2.2f * u, 0.55f * u)
        p("RT", w - 1.8f * u, 0.9f * u, 0.55f * u); p("RB", w - 1.8f * u, 2.2f * u, 0.55f * u)
        p("⧉", w / 2 - 1.3f * u, h - 0.8f * u, 0.45f * u); p("☰", w / 2 + 1.3f * u, h - 0.8f * u, 0.45f * u)
        p("L3", 4.9f * u, h - 4.3f * u, 0.42f * u); p("R3", w - 7.6f * u, h - 3.4f * u, 0.42f * u)
        p("👆", w / 2, 0.8f * u, 0.5f * u)
        letra.textSize = 0.5f * u
        invalidate()
    }

    private fun bajo(x: Float, y: Float): Control? {
        // Los palos agarran desde un poco más lejos (más fácil de acertar sin mirar).
        ctr.firstOrNull { it.palo >= 0 && visible(it) && hypot(x - it.x, y - it.y) < it.r * 1.6f }?.let { return it }
        return ctr.filter { it.palo < 0 && visible(it) }.minByOrNull { hypot(x - it.x, y - it.y) / it.r }
            ?.takeIf { hypot(x - it.x, y - it.y) < it.r * (if (it.ancho) 1.6f else 1.3f) }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(e: MotionEvent): Boolean {
        val antes = HashSet(dedo.values)
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val i = e.actionIndex
                val c = bajo(e.getX(i), e.getY(i))
                if (c?.nombre == "👆") { soltarTodo(); capa.modoTocar(); return true }
                c?.let { dedo[e.getPointerId(i)] = it; mover(it, e.getX(i), e.getY(i)) }
            }
            MotionEvent.ACTION_MOVE -> for (i in 0 until e.pointerCount) {
                val id = e.getPointerId(i); val c = dedo[id]; val x = e.getX(i); val y = e.getY(i)
                if (c != null && c.palo >= 0) {
                    // Se salió mucho del palo: lo suelta (vuelve al centro).
                    if (hypot(x - c.x, y - c.y) > c.r * 2.6f) { dedo.remove(id); centrar(c) } else mover(c, x, y)
                } else {
                    // Deslizar de un botón a otro (útil en peleas y en la cruz).
                    val n = bajo(x, y)
                    if (n == null || n.palo >= 0 || n.nombre == "👆") dedo.remove(id) else dedo[id] = n
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> dedo.remove(e.getPointerId(e.actionIndex))?.let { if (it.palo >= 0) centrar(it) }
            MotionEvent.ACTION_CANCEL -> { soltarTodo(); return true }
        }
        val ahora = dedo.values.toSet()
        if ((ahora - antes).any { it.palo < 0 }) performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
        enviar()
        return true
    }

    private fun mover(c: Control, x: Float, y: Float) {
        if (c.palo < 0) return
        var dx = (x - c.x) / c.r; var dy = (y - c.y) / c.r
        val m = hypot(dx, dy)
        if (m > 1f) { dx /= m; dy /= m }
        palo[c.palo][0] = dx; palo[c.palo][1] = dy
    }

    private fun centrar(c: Control) { palo[c.palo][0] = 0f; palo[c.palo][1] = 0f }

    fun soltarTodo() { dedo.clear(); palo[0].fill(0f); palo[1].fill(0f); enviar() }

    private fun enviar() {
        var b = 0; var lt = 0; var rt = 0
        for (c in dedo.values) { b = b or c.bit; if (c.gatillo == 0) lt = 255; if (c.gatillo == 1) rt = 255 }
        // Zona muerta pequeña para que no derive.
        fun eje(v: Float) = if (kotlin.math.abs(v) < 0.08f) 0 else (v * 32767).toInt().coerceIn(-32767, 32767)
        capa.cambio(b, intArrayOf(eje(palo[0][0]), -eje(palo[0][1]), eje(palo[1][0]), -eje(palo[1][1]), lt, rt))
        invalidate()
    }

    override fun onDraw(cv: Canvas) {
        val a = (opacidad * 255).toInt()
        val activos = dedo.values.toSet()
        for (c in ctr) {
            if (c.r == 0f || !visible(c)) continue
            val on = c in activos
            val col = colores[c.nombre] ?: 0xFFB9A8FF.toInt()
            if (c.palo >= 0) {
                pinta.style = Paint.Style.FILL; pinta.color = Color.argb(a / 3, 30, 30, 50); cv.drawCircle(c.x, c.y, c.r, pinta)
                pinta.style = Paint.Style.STROKE; pinta.strokeWidth = c.r * 0.06f; pinta.color = Color.argb(a, 255, 255, 255)
                cv.drawCircle(c.x, c.y, c.r, pinta)
                val px = c.x + palo[c.palo][0] * c.r * 0.6f; val py = c.y + palo[c.palo][1] * c.r * 0.6f
                pinta.style = Paint.Style.FILL; pinta.color = (col and 0xFFFFFF) or ((if (on) min(255, a + 80) else a) shl 24)
                cv.drawCircle(px, py, c.r * 0.45f, pinta)
                continue
            }
            pinta.style = Paint.Style.FILL
            pinta.color = if (on) (col and 0xFFFFFF) or (min(255, a + 90) shl 24) else Color.argb(a / 2, 25, 25, 40)
            if (c.ancho) { val rr = RectF(c.x - c.r * 2f, c.y - c.r, c.x + c.r * 2f, c.y + c.r); cv.drawRoundRect(rr, c.r, c.r, pinta)
                pinta.style = Paint.Style.STROKE; pinta.strokeWidth = c.r * 0.08f; pinta.color = (col and 0xFFFFFF) or (a shl 24); cv.drawRoundRect(rr, c.r, c.r, pinta)
            } else { cv.drawCircle(c.x, c.y, c.r, pinta)
                pinta.style = Paint.Style.STROKE; pinta.strokeWidth = c.r * 0.08f; pinta.color = (col and 0xFFFFFF) or (a shl 24); cv.drawCircle(c.x, c.y, c.r, pinta)
            }
            letra.color = Color.argb(min(255, a + 60), 255, 255, 255)
            cv.drawText(c.nombre, c.x, c.y + letra.textSize * 0.35f, letra)
        }
    }
}
