// Pruebas de RexMandos.kt sin Android (ver mandos.sh). Firmado: CAZU
import com.cazu.rex.movil.RexMandos
import com.cazu.rex.movil.RexMandos.Paso
import org.json.JSONArray
import org.json.JSONObject

private var mal = 0
private fun es(que: String, si: Boolean) { if (!si) { mal++; println("MAL: $que") } }

fun main() {
    val X = 1; val CUADRO = 2; val O = 256; val IZQ = RexMandos.IZQ; val DER = RexMandos.DER
    // Claves
    es("clave general", RexMandos.clave("mios", "psp", null) == "mios_psp" && RexMandos.clave("tam", "psp", null) == "tam")
    es("clave por juego", RexMandos.clave("mios", "psp", "FIFA") == "mios_psp_FIFA" && RexMandos.clave("tam", "ps2", "FIFA") == "tam_ps2_FIFA")
    // Combinaciones por cuadros
    es("ms a cuadros", RexMandos.cuadrosDe(100, 60f) == 6 && RexMandos.cuadrosDe(100, 30f) == 3 && RexMandos.cuadrosDe(1, 60f) == 2 && RexMandos.cuadrosDe(100, 0f) == 6)
    val c = RexMandos.Combo()
    val pasos = listOf(Paso(X, 100), Paso(0, 50), Paso(O, 50))
    es("empieza", c.empezar(pasos, 60f, false))
    es("no se reinicia", !c.empezar(pasos, 60f, false))
    val salio = (1..14).map { c.cuadro(0, 0, false) }
    es("cuadro a cuadro $salio", salio == List(6) { X } + List(3) { 0 } + List(3) { O } + listOf(0, 0))
    es("termina", !c.corriendo && c.empezar(pasos, 60f, false))
    es("⏩ la corta", c.cuadro(0, 0, true) == 0 && !c.corriendo)
    c.empezar(pasos, 60f, false); c.cortar(); es("cortar", c.cuadro(0, 0, false) == 0)
    // Al revés
    es("espejo", RexMandos.alReves(IZQ or X) == DER or X && RexMandos.alReves(DER) == IZQ && RexMandos.alReves(IZQ or DER) == IZQ or DER)
    val d = listOf(Paso(DER or CUADRO, 100))
    c.cuadro(IZQ, 0, false); c.cuadro(0, 0, false); c.empezar(d, 60f, true); es("mira a la izquierda", c.cuadro(0, 0, false) == IZQ or CUADRO); c.cortar()
    c.cuadro(DER, 0, false); c.empezar(d, 60f, true); es("vuelve a la derecha", c.cuadro(0, 0, false) == DER or CUADRO); c.cortar()
    c.cuadro(0, -30000, false); c.empezar(d, 60f, true); es("con la palanca", c.cuadro(0, 0, false) == IZQ or CUADRO); c.cortar()
    c.empezar(d, 60f, false); es("sin el interruptor no voltea", c.cuadro(0, 0, false) == DER or CUADRO); c.cortar()
    // Topes y grabación
    es("12 pasos", RexMandos.limpiar(List(40) { Paso(X, 10) }).size == 12)
    es("3 segundos", RexMandos.limpiar(List(12) { Paso(X, 1000) }).sumOf { it.m } == 3000)
    es("negativos", RexMandos.limpiar(listOf(Paso(X, -5), Paso(X, 0))).isEmpty())
    es("solo silencios", RexMandos.limpiar(listOf(Paso(0, 100))).isEmpty())
    val g = RexMandos.grabado(listOf(0L to 0, 500L to X, 580L to 0, 1580L to O, 1680L to 0), 9000L)
    es("grabado $g", g == listOf(Paso(X, 80), Paso(0, 100), Paso(O, 100)))
    // Los seis botones no se tapan entre ellos
    val s = (0 until 6).map { RexMandos.sitioMio(it) }
    es("sitios $s", s.indices.all { i -> s.indices.all { j -> i == j || kotlin.math.abs(s[i].first - s[j].first) >= 1.69f || kotlin.math.abs(s[i].second - s[j].second) >= 1.44f } })

    // El archivo de un desconocido
    val ops = mapOf("internal_resolution" to setOf("480x272", "960x544"), "rex_grafica" to setOf("vulkan"), "rex_mac" to setOf("x"))
    fun leer(t: String) = RexMandos.leer(t.toByteArray(), ops)
    es("dañado", leer("{\"rexajustes\":1,") == null && leer("") == null && leer("[1,2]") == null && leer("hola") == null)
    es("sin marca o consola rara", leer("{\"consola\":\"psp\"}") == null && leer("{\"rexajustes\":1,\"consola\":\"../x\"}") == null)
    es("enorme", leer("{\"rexajustes\":1,\"consola\":\"psp\",\"r\":\"" + "a".repeat(70_000) + "\"}") == null)
    es("muy hondo", leer("{\"rexajustes\":1,\"consola\":\"psp\",\"r\":" + "[".repeat(30_000) + "]".repeat(30_000) + "}").let { true })
    val muchos = JSONArray().also { a -> repeat(100) { a.put(JSONObject().put("id", "b$it").put("b", X).put("n", "nombre larguísimo <b>$it")) } }
    val a = leer(JSONObject().put("rexajustes", 1).put("consola", "psp").put("calidad", "hackeada").put("titulo", "T\n" + "x".repeat(200))
        .put("ajustes", JSONObject().put("internal_resolution", "960x544").put("rex_grafica", "vulkan").put("rex_mac", "x").put("rex_amigos", "1.2.3.4").put("otra", "si").put("cache_iso", 5))
        .put("mando", JSONObject().put("mios", muchos).put("tam", 9999).put("opacidad", -3).put("palancas", "si")
            .put("sitios", JSONObject().put("x", JSONArray().put(7).put(-1).put(99)).put("../y", JSONArray().put(0).put(0).put(1)).put("o", "no").put("mio" + "b0", JSONArray().put(.5).put(.5)))).toString())!!
    es("opciones raras ${a.ajustes}", a.ajustes.length() == 1 && a.ajustes.getString("internal_resolution") == "960x544")
    es("calidad y título", a.calidad == "equilibrado" && a.titulo.length <= 60 && '\n' !in a.titulo)
    val m = a.mando.getJSONArray("mios")
    es("100 botones", m.length() == 6 && m.getJSONObject(0).getString("n").length <= 10)
    es("topes", a.mando.getInt("tam") == 140 && a.mando.getInt("opacidad") == 10 && !a.mando.has("palancas"))
    val x = a.mando.getJSONObject("sitios")
    es("sitios $x", x.length() == 2 && x.getJSONArray("x").getDouble(0) == 1.0 && x.getJSONArray("x").getDouble(1) == 0.0 && x.getJSONArray("x").getDouble(2) == 2.0 && x.getJSONArray("miob0").getDouble(2) == 1.0)
    val raro = RexMandos.boton(JSONObject("{\"id\":\"../../x\",\"b\":-1,\"s\":[{\"b\":99999999,\"m\":-4},{\"b\":65537,\"m\":999999}]}"), 0)!!
    es("botón raro $raro", raro.getString("id") == "a0" && raro.getInt("b") == 0 && raro.getJSONArray("s").toString() == "[{\"b\":1,\"m\":3000}]")
    es("botón vacío", RexMandos.boton(JSONObject("{\"b\":65536}"), 0) == null)
    // Ida y vuelta
    val t = RexMandos.archivo("psp", "ULUS1", "Juego", "rex", "bonito", JSONObject().put("internal_resolution", "480x272").put("rex_mac", "x"),
        JSONObject().put("mios", JSONArray().put(JSONObject().put("id", "z1").put("b", 0).put("v", true).put("n", "Tiro").put("s", RexMandos.json(pasos)))).put("tam", 90), "Cel", ops)
    es("no sale lo del celular", "rex_mac" !in t)
    val v = leer(t)!!
    es("ida y vuelta", v.serie == "ULUS1" && v.calidad == "bonito" && v.motor == "rex" && v.mando.getInt("tam") == 90 && RexMandos.pasos(v.mando.getJSONArray("mios").getJSONObject(0).getJSONArray("s")) == pasos)
    es("nombre de archivo", RexMandos.nombreArchivo("../a/b:c") == "_a_b_c.rexajustes" && RexMandos.nombreArchivo("") == "juego.rexajustes")

    println(if (mal == 0) "Todo bien" else "$mal mal")
    kotlin.system.exitProcess(if (mal == 0) 0 else 1)
}
