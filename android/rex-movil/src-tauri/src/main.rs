// En el PC (para probar la ventana) no abre consola. CAZU
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    rex_movil_lib::run()
}
