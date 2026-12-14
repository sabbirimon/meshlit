fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rerun-if-changed=android/voice.c");
        cc::Build::new()
            .file("android/voice.c")
            .compile("meshlit_voice");
    }
}
