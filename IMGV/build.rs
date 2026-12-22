// Links assets/imgv.res (the exe icon, made from assets/app.ico by rc.exe, see assets/imgv.rc) into the
// Windows exe; link.exe and rust-lld both take a .res file as input.
fn main() {
    println!("cargo:rerun-if-changed=assets/imgv.res");
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows") && target.contains("msvc") {
        let res = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/imgv.res");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
