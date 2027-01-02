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
import android.graphics.Path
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
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.URL
import java.security.MessageDigest
import java.util.concurrent.atomic.AtomicBoolean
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
    private var base = ""; private var llave = ""
    @Volatile private var destino: InetAddress? = null
    @Volatile private var puerto = 0
    @Volatile private var clave: ByteArray? = null
    @Volatile private var vivo = false
    @Volatile private var mandoVisible = true
    private var hilo: Thread? = null
    // Cómo lo recibe el PC, según lo último que respondió («xbox», «teclado», «wasd»).
    @Volatile private var modoPc = ""
    private val cambiandoModo = AtomicBoolean(false)

    // ---- ventanas ----
    private lateinit var wm: WindowManager
    private var mando: VistaMando? = null
    private var mandoLp: WindowManager.LayoutParams? = null
    private var mandoPuesto = false
    private var burbuja: TextView? = null
    private var burbujaLp: WindowManager.LayoutParams? = null
    private var menu: View? = null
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
        val p = i?.getIntExtra("puerto", 0) ?: 0
        val c = i?.getStringExtra("clave")
        // Si el jugador eligió cómo lo recibe el PC, la sesión del WebView no sirve: se abre la propia.
        // (El extra «salida» es lo que respondió el PC, no una elección: no se guarda.)
        if (p > 0 && c != null && elegida().isEmpty()) usarSesion(p, c)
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
            .setContentText("Encima de Moonlight. Mantén pulsada la burbuja «REX» para el menú.")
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
            val pedida = elegida()
            val r = llamar("mando_abrir", if (pedida.isEmpty()) "{}" else "{\"salida\":\"$pedida\"}")
            val ok = Regex("\"puerto\"\\s*:\\s*(\\d+)").find(r)?.groupValues?.get(1)?.toInt()
            val c = Regex("\"clave\"\\s*:\\s*\"([^\"]+)\"").find(r)?.groupValues?.get(1)
            if (ok == null || c == null) {
                val err = Regex("\"error\"\\s*:\\s*\"([^\"]+)\"").find(r)?.groupValues?.get(1)
                avisar(err ?: "El PC no abrió el mando"); return
            }
            destino = InetAddress.getByName(URL(base).host)
            clave = Base64.decode(c, Base64.DEFAULT)
            puerto = ok
            val dio = Regex("\"salida\"\\s*:\\s*\"([^\"]+)\"").find(r)?.groupValues?.get(1) ?: ""
            modoPc = dio
            avisar("Mando conectado al PC (${nombreModo(dio)})")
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

    private fun elegida() = prefs.getString("salida", "") ?: ""

    private fun nombreModo(m: String) = when (m) { "xbox" -> "mando Xbox"; "teclado" -> "flechas"; "wasd" -> "WASD"; else -> m }

    private fun dato(r: String, clave: String) = Regex("\"$clave\"\\s*:\\s*\"([^\"]+)\"").find(r)?.groupValues?.get(1)

    /** 🚶 y el menú: cambia cómo lo recibe el PC sin cortar la sesión. El PC lo recuerda por juego. */
    fun ponerModo(modo: String) {
        if (!cambiandoModo.compareAndSet(false, true)) return
        Thread {
            try {
                val r = llamar("mando_modo", "{\"modo\":\"$modo\"}")
                val dio = dato(r, "modo"); val error = dato(r, "error")
                when {
                    dio != null -> {
                        modoPc = dio
                        val juego = dato(r, "juego")
                        // Ya lo recuerda el PC: que no quede pegada una elección vieja para todos los juegos.
                        if (modo != "siguiente" && juego != null) prefs.edit().remove("salida").apply()
                        avisar("🚶 Ahora: ${nombreModo(dio)}." + if (juego != null) " Se recuerda para $juego" else "")
                    }
                    pcViejo(error) -> {
                        // REX viejo en el PC: se guarda aquí y se abre una sesión nueva, como antes.
                        val nuevo = if (modo != "siguiente") modo else when (elegida()) { "" -> "wasd"; "wasd" -> "teclado"; else -> "xbox" }
                        prefs.edit().putString("salida", if (nuevo == "xbox") "" else nuevo).apply()
                        abrirSesion()
                    }
                    else -> avisar(error ?: "El PC no cambió el mando")
                }
            } catch (e: Exception) { avisar("No llego al PC. ¿REX sigue abierto?") }
            finally { cambiandoModo.set(false) }
        }.start()
    }

    private fun pcViejo(error: String?) = error != null && ("no se puede pedir" in error || "desconocido" in error)

    private fun avisar(t: String) = ui.post { Toast.makeText(this, t, Toast.LENGTH_SHORT).show() }

    private fun hayMandoReal() = InputDevice.getDeviceIds().any { id ->
        val d = InputDevice.getDevice(id) ?: return@any false
        !d.isVirtual && (d.sources and InputDevice.SOURCE_GAMEPAD == InputDevice.SOURCE_GAMEPAD ||
            d.sources and InputDevice.SOURCE_JOYSTICK == InputDevice.SOURCE_JOYSTICK)
    }

    /** Mando real conectado: esconde el táctil y cierra el mando virtual del PC (no hay dos jugadores 1).
     *  Al desconectarlo vuelve el táctil y pide sesión nueva. La burbuja se queda siempre. */
    private fun revisarMandoReal() {
        val hay = hayMandoReal()
        if (hay && !porMandoReal && mandoVisible) {
            porMandoReal = true; ponerVisible(false)
            clave = null; Thread { try { llamar("mando_cerrar", "{}") } catch (_: Exception) {} }.start()
            avisar("Mando real conectado: uso ese (el táctil se esconde)")
        } else if (!hay && porMandoReal) {
            porMandoReal = false; ponerVisible(true)
            Thread { abrirSesion() }.start()
        }
    }

    /** v0.41: esconder ya no es solo «invisible». Android 12+ no deja pasar los toques a
     *  Moonlight por una ventana superpuesta aunque esté vacía: se QUITA la ventana del mando
     *  y se vuelve a poner. La burbuja pasa a decir «Mando» y un toque en ella devuelve el mando. */
    private fun ponerVisible(si: Boolean) {
        mandoVisible = si
        val v = mando ?: return
        if (!si) v.moviendo = false
        v.soltarTodo()
        try {
            if (si && !mandoPuesto) {
                cerrarMenu()   // si quedara abierto, el mando nuevo lo taparía
                wm.addView(v, mandoLp); mandoPuesto = true
                // La burbuja tiene que quedar ENCIMA del mando: si no, el mando se traga sus toques.
                // Con post: esto suele correr dentro del toque de la propia burbuja, y quitarla ahí mismo es delicado.
                ui.post { burbuja?.let { if (mandoPuesto) try { wm.removeViewImmediate(it); wm.addView(it, burbujaLp) } catch (_: Exception) {} } }
            }
            if (!si && mandoPuesto) { wm.removeView(v); mandoPuesto = false }
        } catch (_: Exception) {}
        burbuja?.let { textoBurbuja(it, si) }
    }

    /** Botón 👆 del mando y opción del menú: tocar la pantalla de Moonlight (elegir juego, menús). */
    fun modoTocar() {
        cerrarMenu(); ponerVisible(false)
        avisar("Ya puedes tocar la pantalla. Toca «Mando» para volver")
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
        v.ocultos = ocultos()
        v.cruzPalo = prefs.getBoolean("cruzPalo", false)
        // Una sola vez: quien tenía «Solo lo de RPG» pasa a ver las dos cruces (luego puede esconderlas).
        if (!prefs.getBoolean("dosCruces", false)) {
            v.ocultos = ocultos() - setOf("palo0", "cruz")
            prefs.edit().putStringSet("ocultos2", v.ocultos).putBoolean("dosCruces", true).apply()
        }

        // Burbuja que se arrastra; un toque abre el menú y mantenerla pulsada lo abre siempre.
        val d = resources.displayMetrics.density
        val bb = TextView(this).apply {
            textoBurbuja(this, true); gravity = Gravity.CENTER; setTextColor(LETRA); typeface = android.graphics.Typeface.DEFAULT_BOLD
            background = android.graphics.drawable.GradientDrawable().apply {
                shape = android.graphics.drawable.GradientDrawable.OVAL
                setColor(FONDO); setStroke((1 * d).toInt(), BORDE)
            }
            alpha = 0.85f
        }
        val tam = (48 * d).toInt()
        val bp = WindowManager.LayoutParams(tam, tam, tipo(),
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT).apply {
            gravity = Gravity.TOP or Gravity.START
            x = prefs.getInt("bx", (8 * d).toInt()); y = prefs.getInt("by", (60 * d).toInt())
        }
        var ox = 0f; var oy = 0f; var sx = 0; var sy = 0; var movio = false; var largo = false
        val pulsacionLarga = Runnable { largo = true; bb.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS); abrirMenu() }
        bb.setOnTouchListener { _, e ->
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    ox = e.rawX; oy = e.rawY; sx = bp.x; sy = bp.y; movio = false; largo = false
                    ui.postDelayed(pulsacionLarga, 500)
                }
                MotionEvent.ACTION_MOVE -> {
                    if (!movio && !largo && hypot(e.rawX - ox, e.rawY - oy) > 12 * d) { movio = true; ui.removeCallbacks(pulsacionLarga) }
                    if (movio) { bp.x = sx + (e.rawX - ox).toInt(); bp.y = sy + (e.rawY - oy).toInt(); wm.updateViewLayout(bb, bp) }
                }
                MotionEvent.ACTION_CANCEL -> ui.removeCallbacks(pulsacionLarga)
                MotionEvent.ACTION_UP -> {
                    ui.removeCallbacks(pulsacionLarga)
                    when {
                        largo -> {}
                        movio -> prefs.edit().putInt("bx", bp.x).putInt("by", bp.y).apply()
                        // En modo «tocar la pantalla» un toque devuelve el mando directo.
                        !mandoVisible && !porMandoReal -> { cerrarMenu(); ponerVisible(true) }
                        menu != null -> cerrarMenu()
                        else -> abrirMenu()
                    }
                }
            }
            true
        }
        burbujaLp = bp
        wm.addView(bb, bp); burbuja = bb
        // Empieza dejando tocar la pantalla: primero se elige el juego en Moonlight.
        ponerVisible(false)
        avisar("Elige el juego en Moonlight y luego toca «Mando» para ponerlo")
    }

    fun hayMenu() = menu != null

    /* Mismos colores que los demás menús de REX dentro del juego: sin degradados, brillos ni iconos. */
    private val FONDO = Color.parseColor("#17181a"); private val LINEA = Color.parseColor("#2c2e31")
    private val LETRA = Color.parseColor("#ececea"); private val GRIS = Color.parseColor("#9a9ca0")
    private val BORDE = Color.parseColor("#46494e"); private val PELIGRO = Color.parseColor("#ef7a6d")
    private val PUESTO = Color.parseColor("#f0b429"); private val APRETADO = Color.parseColor("#26282b")

    private fun textoBurbuja(b: TextView, mandoPuesto: Boolean) { b.text = if (mandoPuesto) "REX" else "Mando"; b.textSize = if (mandoPuesto) 13f else 11f }

    private fun dp(n: Int) = (n * resources.displayMetrics.density).toInt()

    private fun caja(color: Int, borde: Int? = null, radio: Int = 6) = android.graphics.drawable.GradientDrawable().apply {
        cornerRadius = radio * resources.displayMetrics.density; setColor(color); if (borde != null) setStroke(dp(1), borde)
    }

    /** Fondo que se aclara al apretar y marca el foco (teclado o mando) con borde claro. */
    private fun conFoco(normal: android.graphics.drawable.Drawable, radio: Int = 6) = android.graphics.drawable.StateListDrawable().apply {
        addState(intArrayOf(android.R.attr.state_pressed), caja(APRETADO, null, radio))
        addState(intArrayOf(android.R.attr.state_focused), caja(APRETADO, null, radio).apply { setStroke(dp(2), LETRA) })
        addState(intArrayOf(), normal)
    }

    private fun panel(): LinearLayout = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

    private fun letrero(t: String, tam: Float, color: Int) = TextView(this).apply { text = t; textSize = tam; setTextColor(color) }

    /** Fila de 48: lo que hace a la izquierda. */
    private fun texto(t: String, f: () -> Unit) = letrero(t, 15f, LETRA).apply {
        setPadding(dp(18), dp(6), dp(18), dp(6)); minHeight = dp(48); gravity = Gravity.CENTER_VERTICAL
        isFocusable = true; background = conFoco(caja(Color.TRANSPARENT, null, 0), 0)
        setOnClickListener { f() }
    }

    /** Botón con borde; [claro] = lo elegido entre varias opciones. */
    private fun boton(t: String, claro: Boolean = false, f: () -> Unit) = letrero(t, 15f, LETRA).apply {
        gravity = Gravity.CENTER; minHeight = dp(44); minWidth = dp(44); setPadding(dp(10), dp(6), dp(10), dp(6))
        isFocusable = true; pintar(this, claro); setOnClickListener { f() }
    }

    private fun pintar(b: TextView, claro: Boolean) {
        b.setTextColor(if (claro) Color.parseColor("#17181a") else LETRA)
        b.background = if (claro) caja(LETRA) else conFoco(caja(Color.TRANSPARENT, BORDE))
    }

    /** Sí/No: interruptor. */
    private fun interruptor(si: Boolean) = FrameLayout(this).apply {
        background = caja(if (si) PUESTO else Color.parseColor("#45484d"), null, 11)
        addView(android.view.View(this@RexCapa).apply { background = caja(if (si) FONDO else Color.parseColor("#d9d9d7"), null, 9) },
            FrameLayout.LayoutParams(dp(18), dp(18), (if (si) Gravity.END else Gravity.START) or Gravity.CENTER_VERTICAL).apply { marginStart = dp(2); marginEnd = dp(2) })
    }

    private fun linea() = android.view.View(this).apply { setBackgroundColor(LINEA); layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(1)) }

    /** Panel pegado a la izquierda y a toda la altura, con barra fija «‹ título  Cerrar» y debajo lo que se desplaza.
     *  Tocar fuera también lo cierra. La ventana no toma el foco (se lo quitaría a Moonlight), así que el «atrás»
     *  del celular no le llega: por eso los dos botones. */
    private fun ventana(m: LinearLayout, titulo: String, volver: () -> Unit = { cerrarMenu() }) {
        cerrarMenu()
        val cabecera = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(52); setPadding(dp(6), 0, dp(6), 0)
            addView(texto("‹", volver).apply { textSize = 24f; setTextColor(GRIS); gravity = Gravity.CENTER; minWidth = dp(44); setPadding(0, 0, 0, 0); contentDescription = "Volver" })
            addView(letrero(titulo, 17f, LETRA).apply { typeface = android.graphics.Typeface.DEFAULT_BOLD; setPadding(dp(6), 0, dp(6), 0) },
                LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(texto("Cerrar") { cerrarMenu() }.apply { setPadding(dp(12), 0, dp(12), 0) })
        }
        val lado = panel().apply {
            isClickable = true; setBackgroundColor(FONDO)
            addView(cabecera, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT))
            addView(linea())
            addView(ScrollView(this@RexCapa).apply { addView(m) }, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f))
        }
        val fondo = FrameLayout(this).apply {
            setBackgroundColor(Color.argb(64, 0, 0, 0))
            addView(lado, FrameLayout.LayoutParams(min(dp(352), resources.displayMetrics.widthPixels), FrameLayout.LayoutParams.MATCH_PARENT, Gravity.START))
            setOnClickListener { cerrarMenu() }
        }
        val mp = WindowManager.LayoutParams(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT, tipo(),
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN, PixelFormat.TRANSLUCENT)
        wm.addView(fondo, mp); menu = fondo
    }

    fun abrirMenu() {
        val v = mando ?: return
        v.soltarTodo()
        val m = panel()
        fun opcion(t: String, f: () -> Unit) = texto(t, f).also { m.addView(it) }
        fun grupo(t: String) = m.addView(letrero(t, 13f, GRIS).apply { setPadding(dp(18), dp(14), dp(18), dp(6)) })
        /** «nombre  −  +» en una fila; el panel sigue abierto. */
        fun menosMas(t: String, menos: () -> Unit, mas: () -> Unit) = m.addView(LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(52); setPadding(dp(18), 0, dp(18), 0)
            addView(letrero(t, 15f, LETRA), LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(boton("−", false, menos), LinearLayout.LayoutParams(dp(56), dp(44)))
            addView(boton("+", false, mas), LinearLayout.LayoutParams(dp(56), dp(44)).apply { marginStart = dp(8) })
        })
        grupo("Cómo lo recibe el PC")
        val marcado = modoPc.ifEmpty { elegida().ifEmpty { "xbox" } }
        m.addView(LinearLayout(this).apply {
            setPadding(dp(18), 0, dp(18), dp(6))
            for ((id, t) in listOf("xbox" to "Mando Xbox", "teclado" to "Flechas", "wasd" to "WASD"))
                addView(boton(t, marcado == id) {
                    cerrarMenu()
                    if (porMandoReal) prefs.edit().putString("salida", if (id == "xbox") "" else id).apply()
                    else ponerModo(id)
                }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = dp(6) })
        })
        grupo("Botones")
        opcion("Mover botones") { cerrarMenu(); mostrarMando(); v.soltarTodo(); v.moviendo = true; v.invalidate() }
        opcion("Elegir qué botones se ven  ›") { elegirBotones() }
        m.addView(LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(48); setPadding(dp(18), 0, dp(18), 0)
            isFocusable = true; background = conFoco(caja(Color.TRANSPARENT, null, 0), 0)
            addView(letrero("La cruz normal también camina", 15f, LETRA), LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(interruptor(v.cruzPalo), LinearLayout.LayoutParams(dp(38), dp(22)))
            setOnClickListener { v.cruzPalo = !v.cruzPalo; prefs.edit().putBoolean("cruzPalo", v.cruzPalo).apply(); abrirMenu() }
        })
        menosMas("Tamaño", { v.escala = max(0.6f, v.escala - 0.1f); guardar(v) }, { v.escala = min(1.5f, v.escala + 0.1f); guardar(v) })
        menosMas("Transparencia", { v.opacidad = min(0.85f, v.opacidad + 0.15f); guardar(v) }, { v.opacidad = max(0.25f, v.opacidad - 0.15f); guardar(v) })
        m.addView(linea())
        if (mandoVisible) opcion("Tocar la pantalla (elegir juego, menús)") { modoTocar() }
        else opcion("Volver al mando de REX") { cerrarMenu(); mostrarMando() }
        opcion("Volver a conectar con el PC") { cerrarMenu(); Thread { abrirSesion() }.start() }
        opcion("Abrir REX (trucos, partidas)") {
            cerrarMenu()
            packageManager.getLaunchIntentForPackage(packageName)?.let {
                it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT); startActivity(it)
            }
        }
        opcion("Quitar el mando de la pantalla") { cerrarConAviso() }.setTextColor(PELIGRO)
        ventana(m, "Mando")
        // Se pregunta al PC sin frenar la ventana; si cambió (otro juego delante), se vuelve a pintar.
        val este = menu
        if (!porMandoReal) Thread {
            val dio = try { dato(llamar("mando_modo", "{}"), "modo") } catch (_: Exception) { null }
            if (dio != null && dio != modoPc) { modoPc = dio; ui.post { if (menu === este) abrirMenu() } }
        }.start()
    }

    private fun mostrarMando() {
        if (mandoVisible) return
        ponerVisible(true)
        // Lo mostró a mano con el mando real puesto: sesión nueva con el PC.
        if (porMandoReal) { porMandoReal = false; Thread { abrirSesion() }.start() }
    }

    private fun cerrarMenu() { menu?.let { try { wm.removeView(it) } catch (_: Exception) {} }; menu = null }

    /** Botones escondidos. v0.44: uno a uno (`ocultos2`); lo guardado por grupos (`ocultos`) se convierte. */
    private fun ocultos(): Set<String> {
        prefs.getStringSet("ocultos2", null)?.let { return it.toSet() }
        return prefs.getStringSet("ocultos", emptySet())!!.flatMap {
            when (it) { "abxy" -> listOf("A", "B", "X", "Y"); "lbrb" -> listOf("LB", "RB"); "ltrt" -> listOf("LT", "RT")
                "menu" -> listOf("⧉", "☰"); "l3r3" -> listOf("L3", "R3"); else -> listOf(it) }
        }.toSet()
    }

    /** Cada jugador elige qué botones quiere, uno a uno (se guarda en el celular). Los que se ven van en claro. */
    private fun elegirBotones() {
        val m = panel().apply { setPadding(dp(15), dp(10), dp(15), dp(12)) }
        val escondidos = ocultos().toMutableSet()
        val casillas = ArrayList<() -> Unit>()
        fun aplicar() {
            prefs.edit().putStringSet("ocultos2", escondidos.toSet()).apply()
            mando?.let { v -> v.ocultos = escondidos.toSet(); v.soltarTodo(); v.invalidate() }
            casillas.forEach { it() }
        }
        fun fila() = LinearLayout(this).also { m.addView(it) }
        fun celda() = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(dp(3), dp(3), dp(3), dp(3)) }
        fila().apply {
            addView(boton("Solo lo de RPG") {
                escondidos.clear()
                escondidos.addAll(VistaMando.BOTONES.map { it.first }.filter { it !in setOf("cruz", "palo0", "A", "B", "X", "LB", "RB", "☰") })
                aplicar()
            }, celda())
            addView(boton("Todos") { escondidos.clear(); aplicar() }, celda())
        }
        m.addView(letrero("Toca para ponerlo o quitarlo", 13f, GRIS).apply { setPadding(dp(3), dp(10), dp(3), dp(4)) })
        for (tres in VistaMando.BOTONES.chunked(3)) {
            val f = fila()
            for ((id, nombre) in tres) {
                val c = boton(nombre) { if (!escondidos.remove(id)) escondidos.add(id); aplicar() }
                val pinta = { pintar(c, id !in escondidos) }
                pinta(); casillas.add(pinta)
                f.addView(c, celda())
            }
            repeat(3 - tres.size) { f.addView(android.view.View(this), celda()) }
        }
        ventana(m, "Botones que quieres ver") { abrirMenu() }
    }

    /** Posiciones movidas por el jugador, como fracción de la pantalla (una por orientación). */
    fun posicion(clave: String): Pair<Float, Float>? {
        val p = prefs.getString("pos_$clave", null)?.split(",") ?: return null
        return (p.getOrNull(0)?.toFloatOrNull() ?: return null) to (p.getOrNull(1)?.toFloatOrNull() ?: return null)
    }
    fun guardarPosicion(clave: String, x: Float, y: Float) = prefs.edit().putString("pos_$clave", "$x,$y").apply()
    fun olvidarPosiciones(sufijo: String) {
        val e = prefs.edit()
        prefs.all.keys.filter { it.startsWith("pos_") && it.endsWith(sufijo) }.forEach { e.remove(it) }
        e.apply()
    }

    fun cerrarConAviso() {
        Toast.makeText(this, "Mando cerrado. Para volver: REX › Jugar aquí", Toast.LENGTH_LONG).show()
        cerrarTodo()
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

/** El mando táctil. Multitáctil: cada dedo agarra un control; deslizar cambia de botón.
 *  La cruz y los palos se quedan agarrados hasta soltar el dedo. */
@SuppressLint("ViewConstructor")
class VistaMando(private val capa: RexCapa) : View(capa) {
    var escala = 1f
    var opacidad = 0.55f
    /** Botones que el jugador escondió (⚙ Elegir qué botones se ven). */
    var ocultos: Set<String> = emptySet()
    var cruzPalo = false
    /** ✋ Mover botones: se arrastran y no se manda nada al PC. */
    var moviendo = false
        set(v) { field = v; agarrado.clear(); invalidate() }

    companion object {
        val BOTONES = listOf("cruz" to "Cruz", "palo0" to "Mover", "palo1" to "Derecha", "A" to "A", "B" to "B", "X" to "X",
            "Y" to "Y", "LB" to "LB", "RB" to "RB", "LT" to "LT", "RT" to "RT", "⧉" to "⧉", "☰" to "☰", "L3" to "L3", "R3" to "R3")
        private val FIJOS = setOf("👆", "⚙", "✖", "🚶")   // no se pueden esconder
    }
    private fun visible(c: Control) = c.nombre !in ocultos

    private class Control(val nombre: String, val bit: Int, var x: Float = 0f, var y: Float = 0f, var r: Float = 0f,
                          val palo: Int = -1, val gatillo: Int = -1, val ancho: Boolean = false)

    // palo: 0 = izquierdo, 1 = derecho. gatillo: 0 = LT, 1 = RT.
    private val ctr = listOf(
        Control("palo0", 0, palo = 0), Control("palo1", 0, palo = 1), Control("cruz", 0),
        Control("A", RexCapa.A), Control("B", RexCapa.B), Control("X", RexCapa.X), Control("Y", RexCapa.Y),
        Control("LB", RexCapa.LB, ancho = true), Control("RB", RexCapa.RB, ancho = true),
        Control("LT", 0, gatillo = 0, ancho = true), Control("RT", 0, gatillo = 1, ancho = true),
        Control("⧉", RexCapa.BACK), Control("☰", RexCapa.START), Control("L3", RexCapa.L3), Control("R3", RexCapa.R3),
        Control("👆", 0), Control("⚙", 0), Control("✖", 0), Control("🚶", 0),
    )
    private val dedo = HashMap<Int, Control>()          // id del dedo → control
    private val agarrado = HashMap<Int, Control>()      // lo mismo al mover botones
    private val palo = Array(2) { FloatArray(2) }       // -1..1
    private var cruz = 0                                // bits de dirección pulsados en la cruz
    private var pidioCerrar = 0L
    private val pinta = Paint(Paint.ANTI_ALIAS_FLAG)
    private val letra = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER; isFakeBoldText = true }
    private val colores = mapOf("A" to 0xFF3DDC84.toInt(), "B" to 0xFFFF5370.toInt(), "X" to 0xFF4FC3F7.toInt(), "Y" to 0xFFFFD54F.toInt())
    private val listo = RectF(); private val comoVenian = RectF()

    override fun onSizeChanged(w: Int, h: Int, ow: Int, oh: Int) = rehacer()

    private fun orientacion() = if (width > height) "_h" else "_v"

    fun rehacer() {
        val w = width.toFloat(); val h = height.toFloat()
        if (w == 0f) return
        val u = min(min(w, h) * 0.1f * escala, w / 15.2f)
        fun p(n: String, x: Float, y: Float, r: Float) { ctr.first { it.nombre == n }.apply { this.x = x; this.y = y; this.r = r } }
        // Cruz de movimiento (palo0) a la izquierda y cruz normal a su lado. Quien ya había movido una
        // de las dos conserva los sitios de antes: con los nuevos se le montarían.
        val antes = capa.posicion("palo0" + orientacion()) != null || capa.posicion("cruz" + orientacion()) != null
        if (antes) { p("cruz", 2.4f * u, h - 3.4f * u, 1.8f * u); p("palo0", 6.1f * u, h - 1.9f * u, 1.4f * u) }
        else { p("palo0", 2.5f * u, h - 3.2f * u, 1.8f * u); p("cruz", 6.3f * u, h - 1.9f * u, 1.45f * u) }
        p("palo1", w - 6.1f * u, h - 1.9f * u, 1.2f * u)
        val ax = w - 2.4f * u; val ay = h - 3.7f * u; val oa = 1.15f * u; val ar = 0.62f * u
        p("A", ax, ay + oa, ar); p("B", ax + oa, ay, ar); p("X", ax - oa, ay, ar); p("Y", ax, ay - oa, ar)
        p("L3", (if (antes) 6.1f else 6.3f) * u, h - 4.2f * u, 0.42f * u); p("R3", w - 6.1f * u, h - 4.2f * u, 0.42f * u)
        val f = 0.9f * u; val g = 0.55f * u
        p("LT", 1.3f * u, f, g); p("LB", 3.7f * u, f, g); p("RB", w - 3.7f * u, f, g); p("RT", w - 1.3f * u, f, g)
        listOf("⧉", "⚙", "👆", "🚶", "✖", "☰").forEachIndexed { i, n -> p(n, w / 2 + (i - 2.5f) * 0.95f * u, f, 0.42f * u) }
        for (c in ctr) capa.posicion(c.nombre + orientacion())?.let { (fx, fy) -> c.x = fx * w; c.y = fy * h }
        letra.textSize = 0.5f * u
        listo.set(w / 2 - 3.2f * u, h / 2 - 0.6f * u, w / 2 - 0.2f * u, h / 2 + 0.6f * u)
        comoVenian.set(w / 2 + 0.2f * u, h / 2 - 0.6f * u, w / 2 + 3.2f * u, h / 2 + 0.6f * u)
        invalidate()
    }

    /** El control bajo el dedo: entre los que alcanzan, el que queda más cerca para su tamaño. */
    private fun bajo(x: Float, y: Float): Control? {
        var mejor: Control? = null; var nota = Float.MAX_VALUE
        for (c in ctr) {
            if (!visible(c)) continue
            val dx = kotlin.math.abs(x - c.x); val dy = kotlin.math.abs(y - c.y)
            val n = if (c.ancho) max(dx / (2f * c.r), dy / c.r) else hypot(dx, dy) / c.r
            val tope = when { c.palo >= 0 -> 1.6f; c.nombre == "cruz" -> 1.25f; c.ancho -> 1.25f; else -> 1.3f }
            if (n < tope && n < nota) { mejor = c; nota = n }
        }
        return mejor
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(e: MotionEvent): Boolean {
        if (moviendo) return mover(e)
        if (capa.hayMenu()) return true
        val antes = HashSet(dedo.values)
        val cruzAntes = cruz
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val i = e.actionIndex
                val c = bajo(e.getX(i), e.getY(i))
                when (c?.nombre) {
                    "👆" -> { soltarTodo(); capa.modoTocar(); return true }
                    "⚙" -> { performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY); capa.abrirMenu(); return true }
                    "🚶" -> { performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY); capa.ponerModo("siguiente"); return true }
                    "✖" -> {
                        performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
                        if (e.eventTime - pidioCerrar < 2000) { soltarTodo(); capa.cerrarConAviso() }
                        else { pidioCerrar = e.eventTime; Toast.makeText(context, "Toca ✖ otra vez para cerrar el mando", Toast.LENGTH_SHORT).show() }
                        return true
                    }
                }
                c?.let { dedo[e.getPointerId(i)] = it; apuntar(it, e.getX(i), e.getY(i)) }
            }
            MotionEvent.ACTION_MOVE -> for (i in 0 until e.pointerCount) {
                val id = e.getPointerId(i); val c = dedo[id]; val x = e.getX(i); val y = e.getY(i)
                if (c != null && (c.palo >= 0 || c.nombre == "cruz")) apuntar(c, x, y)
                else {
                    // Deslizar de un botón a otro (útil en peleas).
                    val n = bajo(x, y)
                    if (n == null || n.palo >= 0 || n.nombre == "cruz" || n.nombre in FIJOS) dedo.remove(id) else dedo[id] = n
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> dedo.remove(e.getPointerId(e.actionIndex))?.let { soltar(it) }
            MotionEvent.ACTION_CANCEL -> { soltarTodo(); return true }
        }
        val ahora = dedo.values.toSet()
        if ((ahora - antes).any { it.palo < 0 && it.nombre != "cruz" } || (cruz != cruzAntes && cruz != 0))
            performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
        enviar()
        return true
    }

    private fun apuntar(c: Control, x: Float, y: Float) {
        var dx = (x - c.x) / c.r; var dy = (y - c.y) / c.r
        val m = hypot(dx, dy)
        if (c.nombre == "cruz") {
            // 8 direcciones por ángulo (sectores de 45°), con zona muerta en el centro.
            cruz = if (m < 0.22f) 0 else {
                val s = Math.floorMod(Math.round(kotlin.math.atan2(dy, dx) / (Math.PI / 4)).toInt(), 8)
                (if (s in 5..7) RexCapa.ARRIBA else 0) or (if (s in 1..3) RexCapa.ABAJO else 0) or
                    (if (s in 3..5) RexCapa.IZQ else 0) or (if (s == 7 || s <= 1) RexCapa.DER else 0)
            }
            return
        }
        if (c.palo < 0) return
        if (m > 1f) { dx /= m; dy /= m }
        palo[c.palo][0] = dx; palo[c.palo][1] = dy
    }

    private fun soltar(c: Control) {
        if (c.palo >= 0) { palo[c.palo][0] = 0f; palo[c.palo][1] = 0f }
        if (c.nombre == "cruz") cruz = 0
    }

    fun soltarTodo() { dedo.clear(); cruz = 0; palo[0].fill(0f); palo[1].fill(0f); enviar() }

    private fun mover(e: MotionEvent): Boolean {
        val i = e.actionIndex
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val x = e.getX(i); val y = e.getY(i)
                if (listo.contains(x, y)) moviendo = false
                else if (comoVenian.contains(x, y)) { capa.olvidarPosiciones(orientacion()); rehacer() }
                else bajo(x, y)?.let { agarrado[e.getPointerId(i)] = it }
            }
            MotionEvent.ACTION_MOVE -> for (j in 0 until e.pointerCount) agarrado[e.getPointerId(j)]?.let {
                it.x = e.getX(j).coerceIn(0f, width.toFloat()); it.y = e.getY(j).coerceIn(0f, height.toFloat())
                invalidate()
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> agarrado.remove(e.getPointerId(i))?.let {
                capa.guardarPosicion(it.nombre + orientacion(), it.x / width, it.y / height)
            }
            MotionEvent.ACTION_CANCEL -> agarrado.clear()
        }
        return true
    }

    private fun enviar() {
        var b = cruz; var lt = 0; var rt = 0
        for (c in dedo.values) { b = b or c.bit; if (c.gatillo == 0) lt = 255; if (c.gatillo == 1) rt = 255 }
        // Zona muerta pequeña para que no derive.
        fun eje(v: Float) = if (kotlin.math.abs(v) < 0.08f) 0 else (v * 32767).toInt().coerceIn(-32767, 32767)
        var lx = eje(palo[0][0]); var ly = -eje(palo[0][1])
        // Si el jugador lo pide, la cruz normal camina como el joystick. ly positivo = arriba.
        if (cruzPalo && cruz != 0 && dedo.values.none { it.palo == 0 }) {
            val dx = (if (cruz and RexCapa.DER != 0) 1 else 0) - (if (cruz and RexCapa.IZQ != 0) 1 else 0)
            val dy = (if (cruz and RexCapa.ARRIBA != 0) 1 else 0) - (if (cruz and RexCapa.ABAJO != 0) 1 else 0)
            val m = if (dx != 0 && dy != 0) 23170 else 32767
            lx = dx * m; ly = dy * m
        }
        capa.cambio(b, intArrayOf(lx, ly, eje(palo[1][0]), -eje(palo[1][1]), lt, rt))
        invalidate()
    }

    override fun onDraw(cv: Canvas) {
        val a = (opacidad * 255).toInt()
        val activos = dedo.values.toSet()
        for (c in ctr) {
            if (c.r == 0f || !visible(c)) continue
            val on = c in activos
            val col = colores[c.nombre] ?: 0xFFB9A8FF.toInt()
            if (c.nombre == "cruz") { dibujarCruz(cv, c, a, col); continue }
            if (c.palo >= 0) {
                pinta.style = Paint.Style.FILL; pinta.color = Color.argb(a / 3, 30, 30, 50); cv.drawCircle(c.x, c.y, c.r, pinta)
                pinta.style = Paint.Style.STROKE; pinta.strokeWidth = c.r * 0.06f; pinta.color = Color.argb(a, 255, 255, 255)
                cv.drawCircle(c.x, c.y, c.r, pinta)
                // Flechitas tenues: esta es la que camina.
                if (c.palo == 0) {
                    letra.color = Color.argb(a * 2 / 3, 255, 255, 255)
                    for ((flecha, dx, dy) in listOf(Triple("▲", 0f, -1f), Triple("▼", 0f, 1f), Triple("◀", -1f, 0f), Triple("▶", 1f, 0f)))
                        cv.drawText(flecha, c.x + dx * c.r * 0.76f, c.y + dy * c.r * 0.76f + letra.textSize * 0.35f, letra)
                }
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
        if (moviendo) {
            for ((rr, t) in listOf(listo to "Listo", comoVenian to "Como venían")) {
                pinta.style = Paint.Style.FILL; pinta.color = Color.argb(235, 20, 18, 34)
                cv.drawRoundRect(rr, rr.height() / 2, rr.height() / 2, pinta)
                letra.color = Color.WHITE; cv.drawText(t, rr.centerX(), rr.centerY() + letra.textSize * 0.35f, letra)
            }
        }
    }

    /** Cruz de una pieza, con las 4 flechas; las pulsadas se iluminan. */
    private fun dibujarCruz(cv: Canvas, c: Control, a: Int, col: Int) {
        val t = c.r * 0.34f; val q = t * 0.45f
        val forma = Path().apply {
            addRoundRect(RectF(c.x - t, c.y - c.r, c.x + t, c.y + c.r), q, q, Path.Direction.CW)
            val h = Path().apply { addRoundRect(RectF(c.x - c.r, c.y - t, c.x + c.r, c.y + t), q, q, Path.Direction.CW) }
            op(h, Path.Op.UNION)
        }
        pinta.style = Paint.Style.FILL; pinta.color = Color.argb(a / 2, 25, 25, 40); cv.drawPath(forma, pinta)
        pinta.style = Paint.Style.STROKE; pinta.strokeWidth = c.r * 0.04f; pinta.color = (col and 0xFFFFFF) or (a shl 24); cv.drawPath(forma, pinta)
        pinta.style = Paint.Style.FILL
        for ((bit, flecha, pos) in listOf(Triple(RexCapa.ARRIBA, "▲", 0f to -1f), Triple(RexCapa.ABAJO, "▼", 0f to 1f),
                                          Triple(RexCapa.IZQ, "◀", -1f to 0f), Triple(RexCapa.DER, "▶", 1f to 0f))) {
            val x = c.x + pos.first * c.r * 0.66f; val y = c.y + pos.second * c.r * 0.66f
            if (cruz and bit != 0) { pinta.color = (col and 0xFFFFFF) or (min(255, a + 90) shl 24); cv.drawCircle(x, y, t * 0.95f, pinta) }
            letra.color = Color.argb(min(255, a + 60), 255, 255, 255)
            cv.drawText(flecha, x, y + letra.textSize * 0.35f, letra)
        }
    }
}
