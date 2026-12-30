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
fn migrate_legacy_copy_and_retarget_after_moves() {
    let home = tempfile::tempdir().unwrap();
    let entry = cli_path(home.path());
    let app = home.path().join("app/ossia.exe");
    let moved = home.path().join("other location/ossia.exe");
    fs::write(&entry, b"old app").unwrap();
    fs::write(
        home.path().join("cli-origin.json"),
        serde_json::json!({
            "source":app, "sha256":ContentHash::of(b"old app")
        })
        .to_string(),
    )
    .unwrap();
    assert_eq!(resource_executable(&entry).unwrap(), app);
    let publish = |path: &Path| publish_launcher(home.path(), path, b"launcher");
    fs::write(&entry, b"foreign").unwrap();
    assert!(publish(&app).is_err());
    assert_eq!(fs::read(&entry).unwrap(), b"foreign");
    fs::write(&entry, b"old app").unwrap();
    publish(&app).unwrap();
    publish(&moved).unwrap();
    assert_eq!(fs::read(&entry).unwrap(), b"launcher");
    let record = fs::read_to_string(home.path().join("cli-launcher.txt")).unwrap();
    assert_eq!(record.lines().next().unwrap(), moved.to_str().unwrap());
    fs::write(&entry, b"foreign").unwrap();
    assert!(publish(&app).is_err());
    assert_eq!(fs::read(&entry).unwrap(), b"foreign");
}

#[test]
fn interrupted_launcher_updates_accept_only_the_previous_and_new_entries() {
    for bytes in [b"old".as_slice(), b"new", b"user"] {
        let home = tempfile::tempdir().unwrap();
        let target = home.path().join("app/ossia.exe");
        let entry = cli_path(home.path());
        let record = home.path().join("cli-launcher.txt");
        let ready = format!(
            "{}\n{}\n",
            target.display(),
            ContentHash::of(b"new").as_str()
        );
        fs::write(
            &record,
            format!("{ready}{}\n", ContentHash::of(b"old").as_str()),
        )
        .unwrap();
        fs::write(&entry, bytes).unwrap();
        let result = publish_launcher(home.path(), &target, b"new");
        if bytes == b"user" {
            assert!(result.is_err());
            assert_eq!(fs::read(entry).unwrap(), bytes);
        } else {
            result.unwrap();
            assert_eq!(fs::read(entry).unwrap(), b"new");
            assert_eq!(fs::read_to_string(record).unwrap(), ready);
        }
    }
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

#[cfg(windows)]
#[test]
fn windows_launcher_forwards_arguments_and_exit_status() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let work = tempfile::tempdir().unwrap();
    let home = work.path().join("中文 library");
    let target = std::env::current_exe().unwrap();
    publish(&home, &target).unwrap();
    let launcher = cli_path(&home);
    assert!(fs::read(&launcher).unwrap() != fs::read(&target).unwrap());
    let mut child = Command::new(&launcher)
        .current_dir(work.path())
        .args(["--exact", "launcher::tests::windows_child", "--nocapture"])
        .env("OSSIA_TEST_FORWARD", "yes")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "中文 payload").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(37));
    assert!(String::from_utf8_lossy(&output.stdout).contains("from child 中文 payload"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("child error"));
}

#[cfg(windows)]
#[test]
fn windows_child() {
    if std::env::var("OSSIA_TEST_FORWARD").as_deref() == Ok("yes") {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        println!("from child {input}");
        eprintln!("child error");
        std::process::exit(37);
    }
}

#[cfg(windows)]
#[test]
fn locked_launcher_retargets_then_updates_after_exit() {
    use std::os::windows::fs::OpenOptionsExt;
    let work = tempfile::tempdir().unwrap();
    let home = work.path();
    let app = home.join("app/ossia.exe");
    let moved = home.join("moved/ossia.exe");
    let entry = cli_path(home);
    publish_launcher(home, &app, b"old").unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&entry)
        .unwrap();
    publish_launcher(home, &moved, b"new").unwrap();
    assert_eq!(fs::read(&entry).unwrap(), b"old");
    let record = fs::read_to_string(home.join("cli-launcher.txt")).unwrap();
    assert_eq!(record.lines().next(), moved.to_str());
    drop(lock);
    publish_launcher(home, &moved, b"new").unwrap();
    assert_eq!(fs::read(&entry).unwrap(), b"new");
}
