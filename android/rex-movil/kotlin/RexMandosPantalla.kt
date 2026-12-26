// La parte de pantalla de RexMandos.kt: el interruptor por juego, «Mis botones» y compartir ajustes. Firmado: CAZU
package com.cazu.rex.movil

import android.app.AlertDialog
import android.content.ClipData
import android.content.Intent
import android.os.Build
import android.os.SystemClock
import android.text.InputFilter
import android.view.Gravity
import android.widget.FrameLayout
import android.widget.LinearLayout
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

internal const val PEDIR_AJUSTES = 3

/* ---------------- controles solo para este juego ---------------- */
private fun RexPs1.marca(que: String) = "${que}_${consola}_${limpio()}"
internal val RexPs1.propio get() = pref.getBoolean(marca("propio"), false)

/** Todo lo de los controles se guarda con este nombre: el del juego o el de siempre. */
internal fun RexPs1.clave(base: String) = RexMandos.clave(base, consola, if (propio) limpio() else null)

/** La primera vez se copian los controles de ahora; después quedan guardados aunque se apague. */
internal fun RexPs1.ponerPropio(si: Boolean) {
    val e = pref.edit()
    if (si && !pref.getBoolean(marca("hecho"), false)) {
        val todo = pref.all
        for (base in RexMandos.DE_CONTROLES) {
            val para = RexMandos.clave(base, consola, limpio())
            when (val v = todo[RexMandos.clave(base, consola, null)]) { is String -> e.putString(para, v); is Boolean -> e.putBoolean(para, v); is Int -> e.putInt(para, v); else -> e.remove(para) }
        }
        e.putBoolean(RexMandos.clave("palancas", consola, limpio()), conPalancas).putBoolean(marca("hecho"), true)
    }
    e.putBoolean(marca("propio"), si).apply()
    controlesCambiaron()
}
private fun RexPs1.controlesCambiaron() {
    combo.cortar(); rehacerTeclas(); mando.rehacer()
    if (!psp) orden("palancas", JSONObject().put("si", conPalancas))
}

/* ---------------- mis botones y combinaciones ---------------- */
private fun RexPs1.botonesPosibles() = NOMBRES.entries.filter { !psp || it.key !in listOf(RexPs1.L2, RexPs1.R2, RexPs1.L3, RexPs1.R3) }
private fun RexPs1.nombrePaso(b: Int) = if (b == 0) "Soltar" else nombreDe(b)
internal fun RexPs1.tituloDe(o: JSONObject) = o.optString("n").ifEmpty { if (o.has("s")) "Combo" else nombreDe(o.getInt("b")) }

internal fun RexPs1.hacerCombo(id: String) {
    val l = misBotones()
    val o = (0 until l.length()).map { l.getJSONObject(it) }.firstOrNull { it.optString("id") == id } ?: return
    combo.empezar(RexMandos.pasos(o.optJSONArray("s")), refresco, o.optBoolean("v"))
}

internal fun RexPs1.tarjetaMisBotones() = tarjeta {
    mas(letra("➕ Mis botones", 15f, fuerte = true))
    mas(letra("Uno que aprieta varios a la vez, que se repite mientras lo mantienes, o una combinación entera con un toque.", 13f, GRIS))
    val l = misBotones()
    for (i in 0 until l.length()) {
        val o = l.getJSONObject(i)
        val s = RexMandos.pasos(o.optJSONArray("s"))
        mas(LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL
            val que = if (s.isEmpty()) nombreDe(o.getInt("b")) + (if (o.optBoolean("r")) " · se repite" else "") else s.joinToString(" → ") { nombrePaso(it.b) }
            mas(letra((if (o.optString("n").isEmpty()) "" else o.getString("n") + ": ") + que), 1f)
            mas(boton("✏️") { pedirNombre(o.optString("n")) { n -> if (n.isEmpty()) o.remove("n") else o.put("n", n); guardarMios(l) } })
            mas(boton("🗑") { l.remove(i); guardarMios(l) }) })
        if (s.isNotEmpty()) mas(interruptor("Al revés si miro a la izquierda", o.optBoolean("v")) { si -> o.put("v", si); guardarMios(l) })
    }
    if (l.length() < RexMandos.TOPE_BOTONES) {
        mas(boton("Crear uno") { crearBoton(l) })
        mas(boton("✨ Crear una combinación") { crearCombo(l) })
    }
}

private fun RexPs1.nuevoId() = System.currentTimeMillis().toString(36)

private fun RexPs1.crearBoton(l: JSONArray) {
    val de = botonesPosibles()
    val si = BooleanArray(de.size + 1)
    AlertDialog.Builder(this).setTitle("¿Qué botones aprieta?").setMultiChoiceItems((de.map { it.value } + "🔁 Repetir solo mientras lo mantengo").toTypedArray(), si) { _, i, x -> si[i] = x }
        .setPositiveButton("Crear") { _, _ ->
            val b = de.indices.filter { si[it] }.fold(0) { a, i -> a or de[i].key }
            if (b == 0) avisar("Marca al menos un botón") else { guardarMios(l.put(JSONObject().put("id", nuevoId()).put("b", b).put("r", si[de.size]))); avisar("Listo. Con «Mover los botones» lo pones donde quieras.") }
        }.setNegativeButton("Cancelar", null).show()
}

private fun RexPs1.pedirNombre(antes: String, f: (String) -> Unit) {
    val c = campo("Nombre corto (puede quedar vacío)", numero = false).apply { setText(antes); filters = arrayOf(InputFilter.LengthFilter(RexMandos.TOPE_NOMBRE)); isSingleLine = true }
    AlertDialog.Builder(this).setTitle("Ponle un nombre").setView(c).setPositiveButton("Listo") { _, _ -> f(RexMandos.nombre(c.text.toString())) }.setNegativeButton("Cancelar", null).show()
}

private fun RexPs1.crearCombo(l: JSONArray) {
    val plantillas = RexMandos.plantillas(RexPs1.X, RexPs1.CIRCULO, RexPs1.CUADRO)
    val como = listOf("🔴 Grabar con los botones", "🧩 Armar paso a paso") + plantillas.map { it.first }
    AlertDialog.Builder(this).setTitle("¿Cómo la quieres hacer?").setItems(como.toTypedArray()) { _, i ->
        when (i) { 0 -> grabar(l); 1 -> armar(l, ArrayList()); else -> armar(l, ArrayList(plantillas[i - 2].second)) }
    }.setNegativeButton("Cancelar", null).show()
}

/** La lista de pasos: se toca uno para cambiarlo. */
private fun RexPs1.armar(l: JSONArray, pasos: ArrayList<RexMandos.Paso>) {
    val filas = pasos.mapIndexed { i, p -> "${i + 1}.  ${nombrePaso(p.b)}  ·  ${p.m} ms" } + if (pasos.size < RexMandos.TOPE_PASOS) listOf("➕ Agregar un paso") else emptyList()
    AlertDialog.Builder(this).setTitle("Pasos de la combinación").setItems(filas.toTypedArray()) { _, i -> cambiarPaso(l, pasos, i) }
        .setPositiveButton("Guardar") { _, _ ->
            val s = RexMandos.limpiar(pasos)
            if (s.isEmpty()) { avisar("Agrega al menos un paso con un botón"); armar(l, pasos) }
            else pedirNombre("") { n ->
                val o = JSONObject().put("id", nuevoId()).put("b", 0).put("s", RexMandos.json(s)).put("v", false)
                if (n.isNotEmpty()) o.put("n", n)
                guardarMios(l.put(o)); avisar("Listo. Con «Mover los botones» la pones donde quieras.")
            }
        }.setNegativeButton("Cancelar", null).show()
}
private fun RexPs1.cambiarPaso(l: JSONArray, pasos: ArrayList<RexMandos.Paso>, i: Int) {
    val de = botonesPosibles()
    val hoy = pasos.getOrNull(i)
    val si = BooleanArray(de.size) { hoy != null && hoy.b and de[it].key != 0 }
    val d = AlertDialog.Builder(this).setTitle("Botones del paso (ninguno = soltar)").setMultiChoiceItems(de.map { it.value }.toTypedArray(), si) { _, k, x -> si[k] = x }
        .setPositiveButton("Seguir") { _, _ ->
            val b = de.indices.filter { si[it] }.fold(0) { a, k -> a or de[k].key }
            val ms = intArrayOf(50, 80, 100, 150, 200, 300, 500, 1000)
            AlertDialog.Builder(this).setTitle("¿Cuánto dura?").setItems(ms.map { "$it ms" }.toTypedArray()) { _, k ->
                val p = RexMandos.Paso(b, ms[k]); if (hoy == null) pasos.add(p) else pasos[i] = p; armar(l, pasos)
            }.setOnCancelListener { armar(l, pasos) }.show()
        }.setNegativeButton("Volver") { _, _ -> armar(l, pasos) }.setOnCancelListener { armar(l, pasos) }
    if (hoy != null) d.setNeutralButton("Quitar el paso") { _, _ -> pasos.removeAt(i); armar(l, pasos) }
    d.show()
}

/** El juego queda en pausa y se anota lo que la persona toca en la pantalla. */
private fun RexPs1.grabar(l: JSONArray) {
    cerrarMenu(); pausa = true
    mando.visibility = android.view.View.VISIBLE
    val cambios = ArrayList<Pair<Long, Int>>()
    grabando = cambios
    barra = LinearLayout(this).apply {
        gravity = Gravity.CENTER_VERTICAL; background = caja(FONDO, 14); setPadding(dp(14), dp(6), dp(2), dp(6))
        mas(letra("🔴 Haz la combinación  ", 15f))
        mas(boton("✓ Listo", true) {
            val s = RexMandos.grabado(cambios, SystemClock.uptimeMillis())
            dejarDeMover()
            if (s.isEmpty()) avisar("No tocaste ningún botón") else armar(l, ArrayList(s))
        })
        mas(boton("✕") { dejarDeMover() })
    }
    raiz.addView(barra, FrameLayout.LayoutParams(-2, -2, Gravity.CENTER))
}

/* ---------------- compartir ajustes ---------------- */
internal fun RexPs1.tarjetaCompartir() = tarjeta {
    mas(letra("🤝 Compartir ajustes", 15f, fuerte = true))
    mas(letra("La calidad y los botones de este juego, en un archivo para mandar a un amigo.", 13f, GRIS))
    mas(boton("📤 Compartir mis ajustes") {
        AlertDialog.Builder(context).setMessage("Lleva la calidad, los botones y el modelo de tu celular. No lleva tus partidas.")
            .setPositiveButton("Compartir") { _, _ -> conOpciones { compartir(it) } }.setNegativeButton("Cancelar", null).show()
    })
    mas(boton("📥 Poner los de un amigo") { startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), PEDIR_AJUSTES) })
}

private fun RexPs1.conOpciones(f: (Map<String, Set<String>>) -> Unit) = orden("opciones") { r ->
    val l = JSONArray(r)
    f((0 until l.length()).map { l.getJSONObject(it) }.associate { o -> val v = o.getJSONArray("valores"); o.getString("id") to (0 until v.length()).map { v.getJSONObject(it).getString("v") }.toSet() })
}

private fun RexPs1.compartir(opciones: Map<String, Set<String>>) {
    val mios = JSONObject().put("mios", misBotones()).put("palancas", conPalancas)
        .put("sitios", try { JSONObject(pref.getString(clave("sitios"), "{}")!!) } catch (_: Exception) { JSONObject() })
        .put("tam", pref.getInt(clave("tam"), 100)).put("opacidad", pref.getInt(clave("opacidad"), 55))
    val texto = RexMandos.archivo(consola, pedido.optString("serie"), pedido.optString("titulo"), pedido.optString("motor"),
        pedido.optString("calidad"), suyosElegidos(), mios, Build.MODEL ?: "", opciones)
    try {
        val f = File(File(cacheDir, "compartir").apply { deleteRecursively(); mkdirs() }, RexMandos.nombreArchivo(pedido.optString("titulo")))
        f.writeText(texto)
        val uri = androidx.core.content.FileProvider.getUriForFile(this, "$packageName.fileprovider", f)
        val i = Intent(Intent.ACTION_SEND).setType("application/octet-stream").putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        i.clipData = ClipData.newRawUri(f.name, uri)
        startActivity(Intent.createChooser(i, "Compartir mis ajustes"))
    } catch (e: Exception) { avisar("No pude preparar el archivo") }
}

internal fun RexPs1.leerAjeno(uri: android.net.Uri) {
    val b = try {
        contentResolver.openInputStream(uri)!!.use { i -> val b = ByteArray(RexMandos.TOPE_ARCHIVO + 1); var n = 0; while (n < b.size) { val k = i.read(b, n, b.size - n); if (k < 0) break; n += k }; b.copyOf(n) }
    } catch (e: Exception) { return avisar("No pude leer ese archivo") }
    if (b.size > RexMandos.TOPE_ARCHIVO) return avisar("Ese archivo es demasiado grande para ser de ajustes")
    conOpciones { opciones ->
        val a = RexMandos.leer(b, opciones) ?: return@conOpciones avisar("Ese archivo no es de ajustes de REX")
        if (a.consola != consola) return@conOpciones avisar("Esos ajustes son de otra consola (${a.consola.uppercase()}): no se pueden poner aquí")
        val serie = pedido.optString("serie")
        val otro = if (a.serie.isNotEmpty() && serie.isNotEmpty()) a.serie != serie else a.titulo != RexMandos.nombre(pedido.optString("titulo"), 60)
        if (otro) AlertDialog.Builder(this).setMessage("Es de otro juego (${a.titulo.ifEmpty { "sin nombre" }}). ¿Ponerlo igual?")
            .setPositiveButton("Ponerlo") { _, _ -> ponerAjeno(a) }.setNegativeButton("No", null).show()
        else ponerAjeno(a)
    }
}

/** Los botones entran como controles de este juego. «Deshacer» deja todo como estaba. */
private fun RexPs1.ponerAjeno(a: RexMandos.Ajeno) {
    val claves = RexMandos.DE_CONTROLES.map { RexMandos.clave(it, consola, limpio()) } + marca("propio") + marca("hecho")
    val antes = pref.all.filterKeys { it in claves }
    val ajustesAntes = ajustes().toString(); val calidadAntes = pedido.optString("calidad")
    val pasajerosAntes = HashMap(pasajeros)

    ponerPropio(true)
    val e = pref.edit()
    a.mando.optJSONArray("mios")?.let { e.putString(clave("mios"), it.toString()) }
    a.mando.optJSONObject("sitios")?.let { e.putString(clave("sitios"), it.toString()) }
    if (a.mando.has("palancas")) e.putBoolean(clave("palancas"), a.mando.getBoolean("palancas"))
    if (a.mando.has("tam")) e.putInt(clave("tam"), a.mando.getInt("tam"))
    if (a.mando.has("opacidad")) e.putInt(clave("opacidad"), a.mando.getInt("opacidad"))
    e.apply()
    controlesCambiaron()
    val nuevos = JSONObject(a.ajustes.toString())
    for (k in RexMandos.SOLO_MIOS) if (ajustes().has(k)) nuevos.put(k, ajustes().get(k))
    pedido.put("calidad", a.calidad).put("ajustes", nuevos)
    pasajeros.clear(); fase = 0
    guardarAjustes { ver("ajustes") }

    val motor = if (consola == "psp" && a.motor != pedido.optString("motor")) "\n\nEse archivo usa otro motor de PSP. El tuyo no cambia." else ""
    AlertDialog.Builder(this).setMessage("Listo. Si va lento, REX lo ajusta.$motor").setPositiveButton("Dejarlos", null)
        .setNegativeButton("Deshacer") { _, _ ->
            val d = pref.edit()
            for (k in claves) when (val v = antes[k]) { is String -> d.putString(k, v); is Boolean -> d.putBoolean(k, v); is Int -> d.putInt(k, v); else -> d.remove(k) }
            d.apply()
            controlesCambiaron()
            pedido.put("calidad", calidadAntes).put("ajustes", JSONObject(ajustesAntes))
            pasajeros.clear(); pasajeros.putAll(pasajerosAntes)
            guardarAjustes { ver("ajustes") }
        }.show()
}
