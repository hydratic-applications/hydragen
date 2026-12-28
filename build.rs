fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Windows' usual 1 MiB main stack cannot safely handle the supported
    // 512-container JSONC boundary through decoding and canonical updates.
    // Reserve 8 MiB for the CLI (not every test/library consumer), matching the
    // common Unix CLI stack budget. Windows commits stack pages only as needed.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
            Ok("msvc") => println!("cargo:rustc-link-arg-bin=hydragen=/STACK:8388608"),
            Ok("gnu") => println!("cargo:rustc-link-arg-bin=hydragen=-Wl,--stack,8388608"),
            _ => {}
        }
    }
}
