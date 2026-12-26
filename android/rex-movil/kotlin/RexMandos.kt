// Controles por juego, combinaciones de un toque y ajustes compartidos: lo que no necesita Android, para poder
// probarlo sin celular (pruebas/kotlin). La pantalla está en RexMandosPantalla.kt. Firmado: CAZU
package com.cazu.rex.movil

import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.max
import kotlin.math.roundToInt

internal object RexMandos {
    const val TODOS = 0xFFFF
    const val ARRIBA = 16; const val ABAJO = 32; const val IZQ = 64; const val DER = 128
    const val TOPE_BOTONES = 6; const val TOPE_PASOS = 12; const val TOPE_MS = 3000; const val TOPE_NOMBRE = 10
    const val TOPE_ARCHIVO = 64 * 1024
    /** Lo que se copia al poner «controles solo para este juego». */
    val DE_CONTROLES = listOf("mios", "sitios", "mapa", "palancas", "rapido", "tam", "opacidad")
    /** Ajustes que son de este celular: ni se comparten ni se reciben. */
    val SOLO_MIOS = setOf("rex_amigos", "rex_mac", "rex_grafica")

    /** Nombre de la preferencia. `juego` = null: la de siempre, por consola (tamaño y opacidad, para todas). */
    fun clave(base: String, consola: String, juego: String?) =
        if (juego != null) "${base}_${consola}_$juego" else if (base == "tam" || base == "opacidad") base else "${base}_$consola"

    fun nombre(t: String, tope: Int = TOPE_NOMBRE) = t.filter { !it.isISOControl() }.trim().take(tope).trim()

    /* ---------------- combinaciones ---------------- */
    data class Paso(val b: Int, val m: Int)

    /** Los pasos ya limpios: botones conocidos, tiempos buenos, 12 pasos y 3 segundos como mucho. */
    fun limpiar(l: List<Paso>): List<Paso> {
        var queda = TOPE_MS
        val r = ArrayList<Paso>()
        for (p in l) {
            if (r.size >= TOPE_PASOS || queda <= 0) break
            if (p.m <= 0) continue
            val m = minOf(p.m, queda); queda -= m
            r.add(Paso(p.b and TODOS, m))
        }
        return if (r.any { it.b != 0 }) r else emptyList()
    }
    fun pasos(a: JSONArray?): List<Paso> = if (a == null) emptyList() else
        limpiar((0 until minOf(a.length(), 100)).mapNotNull { a.optJSONObject(it) }.map { Paso(it.optInt("b"), it.optInt("m")) })
    fun json(l: List<Paso>) = JSONArray().also { a -> l.forEach { a.put(JSONObject().put("b", it.b).put("m", it.m)) } }

    fun cuadrosDe(ms: Int, fps: Float) = max(2, (ms * (if (fps >= 1f) fps else 60f) / 1000f).roundToInt())
    fun alReves(b: Int) = (b and (IZQ or DER).inv()) or (if (b and IZQ != 0) DER else 0) or (if (b and DER != 0) IZQ else 0)

    /** De lo grabado (momento en ms, botones apretados desde ahí) a pasos. Sin silencios al principio ni al final y, en medio, de 100 ms como mucho. */
    fun grabado(cambios: List<Pair<Long, Int>>, fin: Long): List<Paso> {
        val l = cambios.mapIndexed { i, (t, b) -> Paso(b and TODOS, ((cambios.getOrNull(i + 1)?.first ?: fin) - t).coerceIn(0, TOPE_MS.toLong()).toInt()) }
            .filter { it.m > 0 }.map { if (it.b == 0) Paso(0, minOf(it.m, 100)) else it }
        return limpiar(l.dropWhile { it.b == 0 }.dropLastWhile { it.b == 0 })
    }

    fun plantillas(x: Int, circulo: Int, cuadro: Int) = listOf(
        "Dos botones a la vez" to listOf(Paso(x or circulo, 100)),
        "Doble toque" to listOf(Paso(x, 80), Paso(0, 80), Paso(x, 80)),
        "Cuarto de círculo + botón" to listOf(Paso(ABAJO, 80), Paso(ABAJO or DER, 80), Paso(DER, 80), Paso(DER or cuadro, 100)))

    /** La combinación que se está haciendo. Se mide en cuadros del juego: si el juego va lento, ella también. */
    class Combo {
        private var bits = IntArray(0); private var cuadros = IntArray(0)
        private var paso = 0; private var van = 0
        private var izquierda = false; private var antes = 0
        @get:Synchronized val corriendo get() = paso < bits.size

        /** false si ya hay una andando: no se reinicia. */
        @Synchronized fun empezar(l: List<Paso>, fps: Float, reves: Boolean): Boolean {
            if (corriendo || l.isEmpty()) return false
            val voltear = reves && izquierda
            bits = IntArray(l.size) { if (voltear) alReves(l[it].b) else l[it].b }
            cuadros = IntArray(l.size) { cuadrosDe(l[it].m, fps) }
            paso = 0; van = 0
            return true
        }
        /** Los botones de este cuadro. `persona` y `palanca` sirven para saber hacia dónde mira. */
        @Synchronized fun cuadro(persona: Int, palanca: Int, rapido: Boolean): Int {
            val lado = (persona and (IZQ or DER)) or (if (palanca < -16000) IZQ else if (palanca > 16000) DER else 0)
            val nuevo = lado and antes.inv(); antes = lado
            if (nuevo == IZQ) izquierda = true else if (nuevo == DER) izquierda = false
            if (rapido) cortar()
            if (!corriendo) return 0
            val b = bits[paso]
            if (++van >= cuadros[paso]) { paso++; van = 0 }
            return b
        }
        @Synchronized fun cortar() { bits = IntArray(0); cuadros = IntArray(0); paso = 0; van = 0 }
    }

    /** Dónde sale el botón propio número `i`: cuánto a la izquierda del borde y cuánto bajo la cruceta, en medidas de botón. */
    fun sitioMio(i: Int) = (5.6f + 1.7f * (i % 2)) to floatArrayOf(-1.2f, 0.5f, -2.9f)[(i / 2) % 3]

    /* ---------------- compartir ---------------- */
    /** Un botón propio limpio, o null si no sirve. */
    fun boton(o: JSONObject, i: Int): JSONObject? {
        val s = pasos(o.optJSONArray("s"))
        val b = o.optInt("b") and TODOS
        if (b == 0 && s.isEmpty()) return null
        val id = o.optString("id").takeIf { it.length in 1..12 && it.all { c -> c in 'a'..'z' || c in '0'..'9' } } ?: "a$i"
        val r = JSONObject().put("id", id).put("b", if (s.isEmpty()) b else 0)
        if (s.isEmpty()) r.put("r", o.optBoolean("r")) else r.put("s", json(s)).put("v", o.optBoolean("v"))
        val n = nombre(o.optString("n")); if (n.isNotEmpty()) r.put("n", n)
        return r
    }
    /** Solo las opciones y valores que REX tiene para esta consola. */
    fun filtrar(a: JSONObject?, opciones: Map<String, Set<String>>) = JSONObject().also { r ->
        if (a != null) for ((id, valores) in opciones) {
            val v = a.opt(id) as? String ?: continue
            if (id !in SOLO_MIOS && v in valores) r.put(id, v)
        }
    }
    private fun numero(x: Any?, de: Double, a: Double) = (x as? Number)?.toDouble()?.takeIf { !it.isNaN() }?.coerceIn(de, a)

    /** Los controles limpios. Solo trae lo que venía y sirve. */
    fun controles(m: JSONObject): JSONObject {
        val r = JSONObject()
        val botones = JSONArray(); val ids = HashSet<String>()
        m.optJSONArray("mios")?.let { l ->
            for (i in 0 until minOf(l.length(), 200)) {
                if (botones.length() >= TOPE_BOTONES) break
                val o = boton(l.optJSONObject(i) ?: continue, i) ?: continue
                if (ids.add(o.getString("id"))) botones.put(o)
            }
            r.put("mios", botones)
        }
        m.optJSONObject("sitios")?.let { s ->
            val sitios = JSONObject()
            for (k in listOf("x", "o", "c", "t", "L1", "L2", "R1", "R2", "SELECT", "START", "cruz", "palo0", "palo1", "⏩") + ids.map { "mio$it" }) {
                val a = s.optJSONArray(k) ?: continue
                val x = numero(a.opt(0), 0.0, 1.0) ?: continue; val y = numero(a.opt(1), 0.0, 1.0) ?: continue
                sitios.put(k, JSONArray().put(x).put(y).put(numero(a.opt(2), 0.5, 2.0) ?: 1.0))
            }
            r.put("sitios", sitios)
        }
        (m.opt("palancas") as? Boolean)?.let { r.put("palancas", it) }
        numero(m.opt("tam"), 70.0, 140.0)?.let { r.put("tam", it.toInt()) }
        numero(m.opt("opacidad"), 10.0, 100.0)?.let { r.put("opacidad", it.toInt()) }
        return r
    }

    class Ajeno(val consola: String, val serie: String, val titulo: String, val motor: String, val calidad: String, val ajustes: JSONObject, val mando: JSONObject)

    /** El archivo es de un desconocido: null si no sirve; lo que sobra o no se conoce, se ignora. */
    fun leer(b: ByteArray, opciones: Map<String, Set<String>>): Ajeno? = try {
        if (b.size > TOPE_ARCHIVO) null else {
            val o = JSONObject(String(b, Charsets.UTF_8).removePrefix("\uFEFF"))
            val consola = o.optString("consola")
            if (o.optInt("rexajustes") != 1 || consola !in listOf("ps1", "psp", "ps2")) null else Ajeno(consola, nombre(o.optString("serie"), 24), nombre(o.optString("titulo"), 60),
                nombre(o.optString("motor"), 12), o.optString("calidad").takeIf { it in listOf("ahorro", "equilibrado", "bonito") } ?: "equilibrado",
                filtrar(o.optJSONObject("ajustes"), opciones), controles(o.optJSONObject("mando") ?: JSONObject()))
        }
    } catch (_: Throwable) { null }   // también un JSON tan hondo que llena la pila

    fun archivo(consola: String, serie: String, titulo: String, motor: String, calidad: String, ajustes: JSONObject, mando: JSONObject, celular: String, opciones: Map<String, Set<String>>): String =
        JSONObject().put("rexajustes", 1).put("consola", consola).put("serie", serie).put("titulo", titulo).put("motor", motor).put("calidad", calidad)
            .put("ajustes", filtrar(ajustes, opciones)).put("mando", controles(mando)).put("celular", celular).toString()

    fun nombreArchivo(titulo: String) = nombre(titulo.replace(Regex("[\\\\/:*?\"<>|]"), "_"), 60).trim('.', ' ').ifEmpty { "juego" } + ".rexajustes"
}
