// Prueba de RexLento.kt sin Android: kotlinc RexLento.kt prueba.kt -include-runtime -d p.jar && java -jar p.jar. Firmado: CAZU
import com.cazu.rex.movil.RexLento
import com.cazu.rex.movil.RexLento.Causa
import java.io.File

fun main() {
    var mal = 0
    fun ok(q: String, x: Any?, y: Any?) { if (x == y) println("✓ $q") else { println("✗ $q: $x, no $y"); mal++ } }
    fun t(h: Double, vararg p: LongArray) = RexLento.Toma((h * 1e9).toLong(), p.mapIndexed { i, x -> i to x }.toMap())
    fun s(x: Double) = (x * 1e9).toLong()
    val cero = t(0.0, longArrayOf(0, 0), longArrayOf(0, 0))
    fun c(trabajo: Double, fila: Double = 0.0, calor: Boolean = false) = RexLento.causa(cero, t(5.0, longArrayOf(s(trabajo * 5), s(fila * 5)), longArrayOf(s(.1), 0)), calor)
    ok("un hilo a tope", c(.95), Causa.PROCESADOR)
    ok("todos esperando", c(.3), Causa.GRAFICA)
    ok("en la fila", c(.6, .35), Causa.OTRAS)
    ok("dudoso", c(.72), Causa.NO_SE)
    ok("el calor manda", c(.95, 0.0, true), Causa.CALOR)
    ok("muy poco rato", RexLento.causa(cero, t(.5, longArrayOf(s(.5), 0)), false), Causa.NO_SE)
    ok("sin hilos en común", RexLento.causa(t(0.0), t(5.0, longArrayOf(1, 1)), false), Causa.NO_SE)
    ok("sin contador de fila", RexLento.causa(t(0.0, longArrayOf(0, -1)), t(5.0, longArrayOf(s(4.9), -1)), false), Causa.PROCESADOR)
    val pasos = listOf("internal_resolution" to 1, "auto_frameskip" to 2, "texture_scaling_level" to 3, "depth_raster" to 4)
    ok("procesador primero", RexLento.ordenar(pasos, Causa.PROCESADOR).map { it.second }, listOf(2, 4, 1, 3))
    ok("gráfica, como siempre", RexLento.ordenar(pasos, Causa.GRAFICA), pasos)
    ok("carpeta que no está", RexLento.tomar(File("/no/hay")).hilos.size, 0)
    // De verdad, con hilos de este programa.
    fun mide(f: () -> Unit): Causa { val h = Thread { try { while (true) f() } catch (_: InterruptedException) {} }.apply { isDaemon = true; start() }; Thread.sleep(300)
        val a = RexLento.tomar(); Thread.sleep(3000); val b = RexLento.tomar(); h.interrupt(); return RexLento.causa(a, b, false) }
    ok("hilo real que duerme", mide { Thread.sleep(12); val z = System.nanoTime(); while (System.nanoTime() - z < 4_000_000) {} }, Causa.GRAFICA)
    ok("hilo real a tope", mide { if (Thread.interrupted()) throw InterruptedException() }, Causa.PROCESADOR)
    if (mal > 0) kotlin.system.exitProcess(1)
}
