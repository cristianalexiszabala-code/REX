fn main() {
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && cfg!(windows) {
        let mut r = winresource::WindowsResource::new();
        r.set_icon_with_id("../src-tauri/icons/icon.ico", "1");
        r.set("FileDescription", "REX · fondo del escritorio");
        r.set("ProductName", "REX");
        r.set_manifest_file("rex-fondo.manifest");
        r.compile().expect("recursos");
    }
}
