use ossia_integrations::HostPaths;

#[test]
fn agent_path_environment_variables_do_not_override_discovery() {
    const FIXTURE: &str = "OSSIA_TEST_AGENT_PATH";
    if let Some(app) = std::env::var_os(FIXTURE) {
        let paths = HostPaths::detected();
        assert!(paths.codex_bin.is_none());
        assert!(paths.dsh_bin.is_none());
        assert!(!paths.workbuddy_apps.contains(&app.into()));
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("WorkBuddy.app");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child.env(FIXTURE, &app);
    for variable in ["OSSIA_CODEX_BIN", "OSSIA_DSH_BIN", "OSSIA_WORKBUDDY_APP"] {
        child.env(variable, &app);
    }
    assert!(child.status().unwrap().success());
}
