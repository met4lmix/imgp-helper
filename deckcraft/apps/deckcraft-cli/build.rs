//! Fork change: links the app icon (assets/app-icon/deckcraft-cli.res, made once from deckcraft.ico with the
//! Windows SDK's rc.exe) into deckcraft-cli.exe, so Explorer shows DeckCraft's icon.
//! The linker (link.exe or rust-lld) takes the .res as an input, so the build needs no resource compiler.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app-icon/deckcraft-cli.res");
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows") && target.contains("msvc") {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let res = std::path::Path::new(&dir).join("../../assets/app-icon/deckcraft-cli.res");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
