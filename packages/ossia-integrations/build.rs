use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=windows/launcher.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Compile only the std-only forwarder with a static CRT. The desktop app
    // embeds it so development and packaged builds publish the same entry.
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ossia-cli.exe");
    let mut compiler = Command::new(env::var_os("RUSTC").unwrap());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // Avoid replacing a running launcher just because the link time changed.
        compiler.arg("-Clink-arg=/Brepro");
    }
    let status = compiler
        .args(["--edition=2024", "--target"])
        .arg(env::var_os("TARGET").unwrap())
        .args([
            "-Ctarget-feature=+crt-static",
            "-Copt-level=s",
            "-Cpanic=abort",
            "-Cstrip=symbols",
        ])
        .args(["windows/launcher.rs", "-o"])
        .arg(out)
        .status()
        .expect("compile the Windows CLI launcher");
    assert!(status.success(), "Windows CLI launcher build failed");
}
