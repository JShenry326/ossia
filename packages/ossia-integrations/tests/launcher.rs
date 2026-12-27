use super::*;

#[cfg(unix)]
#[test]
fn published_cli_executes_and_updates_after_app_moves() {
    use std::os::unix::fs::PermissionsExt;
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("中文 library");
    let original = work.path().join("original app");
    std::fs::write(&original, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
    std::fs::set_permissions(&original, std::fs::Permissions::from_mode(0o755)).unwrap();
    publish(&home, &original).unwrap();
    publish(&home, &original).unwrap();
    let output = std::process::Command::new(cli_path(&home))
        .args(["--home", "a b", "guide"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "--home\na b\nguide\n"
    );
    let moved = work.path().join("moved app");
    std::fs::rename(original, &moved).unwrap();
    publish(&home, &moved).unwrap();
    assert_eq!(
        std::fs::read_link(cli_path(&home)).unwrap(),
        moved.canonicalize().unwrap()
    );
    publish(&home, &cli_path(&home)).unwrap();
}

#[test]
fn publishing_preserves_foreign_files() {
    let work = tempfile::tempdir().unwrap();
    let entry = cli_path(work.path());
    std::fs::write(&entry, "user content").unwrap();
    assert!(publish(work.path(), &std::env::current_exe().unwrap()).is_err());
    assert_eq!(std::fs::read_to_string(entry).unwrap(), "user content");
}

#[cfg(unix)]
#[test]
fn bound_guide_command_preserves_paths_and_resource_options() {
    use std::os::unix::fs::PermissionsExt;
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("score's 中文 $library");
    std::fs::create_dir(&home).unwrap();
    let cli = cli_path(&home);
    std::fs::write(&cli, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
    std::fs::set_permissions(cli, std::fs::Permissions::from_mode(0o755)).unwrap();
    let env = BTreeMap::from([
        ("OSSIA_ENGINE_ROOT".into(), "/engine's root".into()),
        ("OSSIA_STATIC_DIR".into(), "/ui root".into()),
    ]);
    let output = std::process::Command::new("sh")
        .args(["-c", &guide_command(&home, &env)])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "--home\n{}\n--engine-root\n/engine's root\n--static-dir\n/ui root\nguide\n",
            home.display()
        )
    );
}

#[test]
fn executable_copy_tracks_resources_updates_and_detects_modified_copies() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    std::fs::create_dir(&home).unwrap();
    let source = work.path().join("original executable");
    std::fs::write(&source, b"version one").unwrap();
    publish_copy(&home, &source).unwrap();
    assert_eq!(resource_executable(&cli_path(&home)).unwrap(), source);
    publish_copy(&home, &source).unwrap();
    std::fs::write(&source, b"version two").unwrap();
    publish_copy(&home, &source).unwrap();
    assert_eq!(std::fs::read(cli_path(&home)).unwrap(), b"version two");
    std::fs::write(cli_path(&home), b"foreign executable").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert!(resource_executable(&cli_path(&home)).is_err());
    assert_eq!(
        std::fs::read(cli_path(&home)).unwrap(),
        b"foreign executable"
    );
}

#[test]
fn interrupted_upgrade_retries_only_the_known_executable() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    let source = work.path().join("ossia.exe");
    fs::write(&source, b"new").unwrap();
    publish_copy(&home, &source).unwrap();

    // Simulate shutdown between publishing the new origin and the EXE rename.
    let path = home.join("cli-origin.json");
    let complete = fs::read(&path).unwrap();
    let mut record: serde_json::Value = serde_json::from_slice(&complete).unwrap();
    record["replacing"] = serde_json::to_value(ContentHash::of(b"old")).unwrap();
    fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
    let cli = cli_path(&home);
    fs::write(&cli, b"foreign").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert_eq!(fs::read(&cli).unwrap(), b"foreign");
    fs::write(&cli, b"old").unwrap();
    publish_copy(&home, &source).unwrap();
    assert_eq!(fs::read(&cli).unwrap(), b"new");
    assert_eq!(fs::read(path).unwrap(), complete);
}

#[test]
fn interrupted_runtime_update_recovers_only_recorded_versions() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    let source = work.path().join("ossia.exe");
    let first = "msvcp140.dll";
    let second = "vcruntime140.dll";
    fs::write(&source, b"same executable").unwrap();
    for dll in [first, second] {
        fs::write(work.path().join(dll), b"old").unwrap();
    }
    publish_copy(&home, &source).unwrap();

    // Simulate a shutdown after recording both updates but replacing just one DLL.
    let path = home.join("cli-origin.json");
    let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    record["replacing_runtime"] = record["runtime"].clone();
    for dll in [first, second] {
        record["runtime"][dll] = serde_json::to_value(ContentHash::of(b"new")).unwrap();
        fs::write(work.path().join(dll), b"new").unwrap();
    }
    fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
    fs::write(home.join(first), b"new").unwrap();
    fs::write(home.join(second), b"foreign").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert_eq!(fs::read(home.join(second)).unwrap(), b"foreign");
    fs::write(home.join(second), b"old").unwrap();
    publish_copy(&home, &source).unwrap();
    let final_record: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(final_record.get("replacing_runtime").is_none());
    for dll in [first, second] {
        assert_eq!(fs::read(home.join(dll)).unwrap(), b"new");
        fs::write(work.path().join(dll), b"next").unwrap();
    }
    publish_copy(&home, &source).unwrap();
    for dll in [first, second] {
        assert_eq!(fs::read(home.join(dll)).unwrap(), b"next");
    }
}

#[test]
fn windows_copy_repairs_and_refreshes_the_bundled_runtime() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("中文 library");
    fs::create_dir(&home).unwrap();
    let source = work.path().join("ossia.exe");
    fs::write(&source, b"version one").unwrap();
    publish_copy(&home, &source).unwrap();
    let runtime = [
        "msvcp140.dll",
        "msvcp140_1.dll",
        "vcruntime140.dll",
        "vcruntime140_1.dll",
    ];
    for name in runtime {
        fs::write(work.path().join(name), name).unwrap();
    }
    fs::write(work.path().join("unrelated.dll"), "other").unwrap();
    publish_copy(&home, &source).unwrap();
    for name in runtime {
        assert_eq!(fs::read_to_string(home.join(name)).unwrap(), name);
    }
    assert!(!home.join("unrelated.dll").exists());
    fs::remove_file(home.join(runtime[1])).unwrap();
    fs::write(work.path().join(runtime[0]), "updated").unwrap();
    fs::write(&source, b"version two").unwrap();
    publish_copy(&home, &source).unwrap();
    assert_eq!(fs::read(home.join(runtime[0])).unwrap(), b"updated");
    assert_eq!(
        fs::read_to_string(home.join(runtime[1])).unwrap(),
        runtime[1]
    );
    assert_eq!(resource_executable(&cli_path(&home)).unwrap(), source);
    publish_copy(&home, &cli_path(&home)).unwrap();
    assert_eq!(resource_executable(&cli_path(&home)).unwrap(), source);
}

#[test]
fn windows_copy_refuses_to_replace_foreign_or_modified_libraries() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    fs::create_dir(&home).unwrap();
    let source = work.path().join("ossia.exe");
    fs::write(&source, b"version one").unwrap();
    let dll = "vcruntime140.dll";
    fs::write(work.path().join(dll), "runtime").unwrap();
    fs::write(home.join(dll), "unmanaged").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert_eq!(fs::read(home.join(dll)).unwrap(), b"unmanaged");
    assert!(!cli_path(&home).exists());
    fs::remove_file(home.join(dll)).unwrap();
    publish_copy(&home, &source).unwrap();
    fs::write(home.join(dll), "modified").unwrap();
    fs::write(&source, b"version two").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert_eq!(fs::read(home.join(dll)).unwrap(), b"modified");
    assert_eq!(fs::read(cli_path(&home)).unwrap(), b"version one");
}

#[test]
fn matching_user_dll_is_not_adopted_on_upgrade() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    fs::create_dir(&home).unwrap();
    let source = work.path().join("ossia.exe");
    fs::write(&source, b"version one").unwrap();
    let dll = "msvcp140.dll";
    fs::write(work.path().join(dll), b"same").unwrap();
    fs::write(home.join(dll), b"same").unwrap();
    publish_copy(&home, &source).unwrap();
    fs::write(work.path().join(dll), b"new").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert_eq!(fs::read(home.join(dll)).unwrap(), b"same");
}

#[test]
fn developer_build_preserves_ownership_of_the_installed_runtime() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    fs::create_dir(&home).unwrap();
    let source = work.path().join("ossia.exe");
    fs::write(&source, b"version one").unwrap();
    let dll = "msvcp140.dll";
    fs::write(work.path().join(dll), b"first").unwrap();
    publish_copy(&home, &source).unwrap();
    fs::remove_file(work.path().join(dll)).unwrap();
    fs::write(&source, b"dev").unwrap();
    publish_copy(&home, &source).unwrap();
    fs::write(work.path().join(dll), b"next").unwrap();
    fs::write(&source, b"version two").unwrap();
    publish_copy(&home, &source).unwrap();
    assert_eq!(fs::read(home.join(dll)).unwrap(), b"next");
}

#[cfg(windows)]
#[test]
fn busy_executable_rolls_back_runtime_and_origin() {
    use std::os::windows::fs::OpenOptionsExt;

    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    fs::create_dir(&home).unwrap();
    let source = work.path().join("ossia.exe");
    let dll = "msvcp140.dll";
    fs::write(&source, b"v1").unwrap();
    fs::write(work.path().join(dll), b"first").unwrap();
    publish_copy(&home, &source).unwrap();
    let origin = fs::read(home.join("cli-origin.json")).unwrap();
    let running = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(cli_path(&home))
        .unwrap();
    fs::write(&source, b"v2").unwrap();
    fs::write(work.path().join(dll), b"second").unwrap();
    assert!(publish_copy(&home, &source).is_err());
    assert_eq!(fs::read(home.join(dll)).unwrap(), b"first");
    assert_eq!(fs::read(home.join("cli-origin.json")).unwrap(), origin);
    drop(running);
    publish_copy(&home, &source).unwrap();
    assert_eq!(fs::read(home.join(dll)).unwrap(), b"second");
}

#[test]
fn publishing_does_not_wait_for_agent_detection() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    let source = work.path().join("ossia.exe");
    fs::write(&source, b"executable").unwrap();
    let lock = crate::record::lock(&home).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let task = std::thread::spawn(move || tx.send(publish_copy(&home, &source)).unwrap());
    let result = rx.recv_timeout(std::time::Duration::from_secs(3));
    drop(lock);
    task.join().unwrap();
    result.unwrap().unwrap();
}

#[test]
fn guide_command_normalizes_verbatim_environment_paths() {
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("library");
    std::fs::create_dir(&home).unwrap();
    let verbatim_home = home.canonicalize().unwrap();
    let env = BTreeMap::from([(
        "OSSIA_ENGINE_ROOT".into(),
        format!(r"\\?\{}", verbatim_home.display()),
    )]);

    let command = guide_command(&verbatim_home, &env);

    assert!(!command.contains(r"\\?\"));
    assert!(command.contains(&path_text(&verbatim_home)));
    assert!(command.contains(&normalize_path(&env["OSSIA_ENGINE_ROOT"])));
}
