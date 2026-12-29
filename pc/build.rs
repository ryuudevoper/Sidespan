fn main() {
    println!("cargo:rerun-if-changed=recursos");
    #[cfg(windows)]
    if std::path::Path::new("recursos/sidespan.ico").exists() {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("recursos/sidespan.ico").set("ProductName", "Sidespan").set("FileDescription", "Sidespan").set("CompanyName", "Nyxz").set("LegalCopyright", "Copyright © 2026 RyuuDev · Licença MIT").set_language(0x0416);
        r.compile().expect("recurso do Windows");
    }
}
