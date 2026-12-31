fn main() {
    println!("cargo:rerun-if-changed=assets/aula-studio.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        tauri_winres::WindowsResource::new()
            .set_icon("assets/aula-studio.ico")
            .set("FileDescription", "Aula Studio")
            .set("ProductName", "Aula Studio")
            .set("CompanyName", "CBoYXD")
            .set("LegalCopyright", "Copyright 2026 CBoYXD")
            .compile()
            .expect("Failed to embed the Windows icon and version information");
    }
}
