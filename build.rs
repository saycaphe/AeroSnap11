fn main() {
    // Strictly Windows 7 SP1+ compatible pure Win32 GUI binary (zero VCRUNTIME / UCRT / Win8+ static imports),
    // leaving `cargo test --lib` with full standard test harness support.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bin=AeroSnap11=/NODEFAULTLIB");
        println!("cargo:rustc-link-arg-bin=AeroSnap11=/ENTRY:mainCRTStartup");
        println!("cargo:rustc-link-arg-bin=AeroSnap11=/SUBSYSTEM:WINDOWS,6.01");
        println!("cargo:rustc-link-arg-bin=AeroSnap11=/INCREMENTAL:NO");
        println!("cargo:rustc-link-arg-bin=AeroSnap11=/OPT:REF");
        println!("cargo:rustc-link-arg-bin=AeroSnap11=/OPT:ICF");
    }
}
