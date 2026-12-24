// Arma un instalador de prueba con la plantilla de Tauri y los textos, imágenes y ganchos de REX,
// pero con programas de mentira: tarda segundos en vez de compilar REX entero.
// Uso: node armar.js <carpeta nsis de tauri> <carpeta con nsis_tauri_utils.dll> <carpeta de falsos> <versión> <salida.exe>
// Firmado: CAZU
const fs = require("fs"), path = require("path"), { execFileSync } = require("child_process"), H = require("handlebars");
const [tauri, plugins, falsos, version, salida] = process.argv.slice(2).map((a, i) => (i === 3 ? a : path.resolve(a)));
const T = path.resolve(__dirname, "../../src-tauri"), conf = JSON.parse(fs.readFileSync(path.join(T, "tauri.windows.conf.json"), "utf8"));
const b = conf.bundle, n = b.windows.nsis, de = p => path.resolve(T, p), bom = s => "\ufeff" + s.replace(/^\ufeff/, "");
const obra = fs.mkdtempSync(path.join(require("os").tmpdir(), "rex-nsis-"));
fs.cpSync(path.join(tauri, "includes"), obra, { recursive: true });
H.registerHelper("or", (a, c) => a || c);
H.registerHelper("no-escape", a => a);
H.registerHelper("association-description", (a, c) => a || c);
const recursos = Object.fromEntries(Object.values(b.resources).map(r => [path.join(falsos, r), ["", r]]));
const datos = {
  installer_target: "x86-unicode", unicode: true, compression: "lzma", additional_plugins_paths: [plugins], additional_plugins_path: plugins,
  tauri_dir: T, installer_hooks: de(n.installerHooks), manufacturer: b.publisher, homepage: b.homepage, product_name: "REX",
  version, version_with_build: version + ".0", install_mode: "currentUser", license: "", installer_icon: de(n.installerIcon),
  sidebar_image: de(n.sidebarImage), header_image: de(n.headerImage), uninstaller_icon: de(n.uninstallerIcon),
  uninstaller_header_image: de(n.uninstallerHeaderImage), main_binary_name: "REX", main_binary_path: path.join(falsos, "REX.exe"),
  bundle_id: "com.cazu.rex", copyright: b.copyright, out_file: salida, arch: "x64", allow_downgrades: true, install_webview2_mode: "skip",
  display_language_selector: n.displayLanguageSelector, estimated_size: 40000, languages: n.languages, resources: recursos,
  language_files: n.languages.map(l => {
    const f = path.join(obra, l + ".nsh");
    fs.writeFileSync(f, bom(fs.readFileSync(de(n.customLanguageFiles[l]), "utf8")));
    return f;
  }),
};
fs.writeFileSync(path.join(obra, "instalador.nsi"), bom(H.compile(fs.readFileSync(path.join(tauri, "installer.nsi"), "utf8"), { noEscape: true })(datos)));
execFileSync(process.env.MAKENSIS || "makensis", [process.platform === "win32" ? "/V2" : "-V2", "instalador.nsi"], { cwd: obra, stdio: "inherit" });
