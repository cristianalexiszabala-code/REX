// Arma las d3d11.dll (rex-gancho) y d3d9.dll (rex-gancho9) de REX, en 64 y 32 bits. Solo existen en Windows; en los demás no hace nada. CAZU
const { execFileSync } = require("child_process");
if (process.platform === "win32") {
  const t = ["x86_64-pc-windows-msvc", "i686-pc-windows-msvc"], corre = (c, a, cwd = __dirname) => execFileSync(c, a, { stdio: "inherit", cwd });
  corre("rustup", ["target", "add", ...t]);
  for (const d of [__dirname, require("path").join(__dirname, "..", "rex-gancho9")]) corre("cargo", ["build", "--release", "--locked", ...t.flatMap(x => ["--target", x])], d);
}
