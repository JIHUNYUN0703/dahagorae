fn main() {
    tauri_build::build();
    // Keep MSVC from emitting a CodeView record or a separate PDB for releases.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("PROFILE").as_deref() == Ok("release")
    {
        println!("cargo:rustc-link-arg-bin=Dahagorae=/DEBUG:NONE");
    }
}
