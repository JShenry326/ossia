#![cfg(all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"))]

use std::{fs, process::Command};

#[test]
fn cli_starts_without_a_usable_directml_library() {
    let dir = tempfile::tempdir().unwrap();
    // Isolate the binary from the DirectML redistributable copied by ort-sys.
    // An unusable local DLL makes an eager import fail even on newer Windows.
    let exe = dir.path().join("ossia.exe");
    fs::copy(env!("CARGO_BIN_EXE_ossia-desktop"), &exe).unwrap();
    fs::write(dir.path().join("DirectML.dll"), b"unavailable").unwrap();

    let output = Command::new(exe)
        .current_dir(dir.path())
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.starts_with(b"ossia "), "{output:?}");
}
