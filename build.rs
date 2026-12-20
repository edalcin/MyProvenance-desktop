fn main() {
    println!("cargo:rerun-if-changed=assets/icone.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon("assets/icone.ico")
            .set("ProductName", "MyProvenance")
            .set("FileDescription", "MyProvenance")
            .set("LegalCopyright", "Eduardo Dalcin, GPL-3.0")
            .compile()
            .expect("recursos do .exe (requer o Windows SDK)");
    }
}
