fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Threads that Windows' software renderer starts take their stack size from
    // the program. The usual 1 MB is too little for it on ARM.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
}
