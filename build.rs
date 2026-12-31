fn main() {
    println!("cargo:rerun-if-changed=assets/CuteCursor.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    if std::env::var("TARGET").unwrap().ends_with("windows-gnu") {
        let dest = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.o");
        let status = std::process::Command::new("windres")
            .args(["-i", "assets/app.rc", "-O", "coff", "-o"])
            .arg(&dest)
            .status()
            .unwrap();
        assert!(status.success());
        println!("cargo:rustc-link-arg={}", dest.display());
    }
}
