fn main() {
    println!("cargo:rerun-if-changed=assets/icone.ico");
    // Data do build no "Sobre". Roda de novo a cada versão (Cargo.toml), não a cada `cargo build`.
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    println!("cargo:rustc-env=DATA_BUILD={}", data_build());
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

/// `dd/mm/aaaa` (UTC) de `SOURCE_DATE_EPOCH` (build reproduzível) ou do relógio.
fn data_build() -> String {
    let segundos = std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or_else(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("relógio antes de 1970").as_secs() as i64
    });
    // Dias desde 1970-01-01 → data civil (algoritmo `civil_from_days` de Howard Hinnant).
    let z = segundos.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = yoe + era * 400 + i64::from(mes <= 2);
    format!("{dia:02}/{mes:02}/{ano}")
}
