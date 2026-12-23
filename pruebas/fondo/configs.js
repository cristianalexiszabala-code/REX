// Escribe un config.json por fondo, igual que hace REX. Uso: node configs.js SALIDA
const fs = require("fs"), path = require("path");
const { lista, fuente } = require("../../ui/modulos/rex-fondos.js");
const sal = process.argv[2], ids = [...lista.map(f => f.id), "imagen", "imagenFuego", "imagenCalma"];
for (const id of ids) {
  const d = path.join(sal, id), f = fuente(id);
  fs.mkdirSync(d, { recursive: true });
  const foto = f.img || (id.startsWith("imagen") ? "montana.jpg" : null);
  if (foto) fs.copyFileSync(path.join(__dirname, "../../ui/fondos", foto), path.join(d, "foto.bin"));
  // El Windows de GitHub no tiene gráfica (dibuja con el procesador): se quita el tope para ver los fondos bien.
  fs.writeFileSync(path.join(d, "config.json"), JSON.stringify({ fondo: id, glsl: f.glsl, tinte: f.tinte, suavizado: f.suavizado, foto: foto ? "foto.bin" : "", escala: .6, fps: 10, tope_gpu: 100, pausa_bateria: false }));
}
console.log(ids.join(" "));
