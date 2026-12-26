// Por qué va lento un juego: lo dicen los hilos de REX. Uno a tope = el procesador; todos con ratos libres = esperan
// a la gráfica; listos pero en la fila = otras apps les quitan turno. El calor manda sobre todo lo demás.
// Sin nada de Android aquí, para poder probarlo (pruebas/kotlin/lento.kt). Firmado: CAZU
package com.cazu.rex.movil

import java.io.File

object RexLento {
    enum class Causa(val dice: String) {
        CALOR("lo frena el calor"), PROCESADOR("lo frena el procesador"), GRAFICA("lo frena la gráfica"), OTRAS("otras apps le quitan fuerza"), NO_SE("")
    }
    /** Lo que llevaba cada hilo en un momento: cuánto trabajó y cuánto esperó turno, en nanosegundos (espera -1 = no se sabe). */
    class Toma(val hora: Long, val hilos: Map<Int, LongArray>)

    fun tomar(raiz: File = File("/proc/self/task"), hora: Long = System.nanoTime()): Toma {
        val m = HashMap<Int, LongArray>()
        for (d in raiz.listFiles() ?: emptyArray()) try {
            val s = File(d, "schedstat").let { f -> if (f.canRead()) f.readText().trim().split(' ').mapNotNull { it.toLongOrNull() } else emptyList() }
            m[d.name.toInt()] = if (s.size >= 2 && s[0] > 0) longArrayOf(s[0], s[1]) else {
                // Sin ese archivo: el contador normal, de a 10 ms.
                val c = File(d, "stat").readText().substringAfterLast(") ").split(' ')
                longArrayOf((c[11].toLong() + c[12].toLong()) * 10_000_000L, -1)
            }
        } catch (_: Exception) {} // el hilo terminó mientras se leía
        return Toma(hora, m)
    }

    /** Entre dos tomas de un rato lento. Si no está claro, NO_SE: mejor callar que culpar a quien no es. */
    fun causa(a: Toma, b: Toma, caliente: Boolean): Causa {
        if (caliente) return Causa.CALOR
        val rato = (b.hora - a.hora).toDouble()
        if (rato < 1e9) return Causa.NO_SE
        val (tid, trabajo) = b.hilos.mapNotNull { (t, x) -> a.hilos[t]?.let { t to (x[0] - it[0]) / rato } }.maxByOrNull { it.second } ?: return Causa.NO_SE
        val x = b.hilos.getValue(tid); val y = a.hilos.getValue(tid)
        val fila = if (x[1] < 0 || y[1] < 0) 0.0 else (x[1] - y[1]) / rato
        return when {
            fila >= .2 && trabajo + fila >= .8 -> Causa.OTRAS
            trabajo >= .85 -> Causa.PROCESADOR
            trabajo <= .6 -> Causa.GRAFICA
            else -> Causa.NO_SE
        }
    }

    /** Lo que alivia al procesador; el resto de los pasos alivia a la gráfica. */
    private val DEL_PROCESADOR = setOf("auto_frameskip", "frameskip", "depth_raster", "frameskip_type", "gpu_thread_rendering", "neon_enhancement_enable")
    /** Los mismos pasos, primero los que atacan la causa. El orden de siempre no cambia dentro de cada grupo. */
    fun <T> ordenar(pasos: List<Pair<String, T>>, c: Causa) = if (c == Causa.PROCESADOR) pasos.sortedBy { it.first !in DEL_PROCESADOR } else pasos
}
