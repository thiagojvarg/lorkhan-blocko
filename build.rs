fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/lorkhan-blocko.ico");
        res.set("ProductName", "Lorkhan Blocko");
        res.set("FileDescription", "Lorkhan Blocko - editor de texto plano");
        res.set("LegalCopyright", "2026 Thiago Joel Velozo");
        res.compile().expect("compilar el recurso de Windows");
    }
}
