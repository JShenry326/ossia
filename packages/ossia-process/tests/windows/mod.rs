#[test]
fn only_windows_10_1809_clients_use_the_compatibility_path() {
    use windows_version::OsVersion;
    for (build, server, expected) in [
        (17134, false, false),
        (17763, false, true),
        (17763, true, false),
        (18362, false, false),
        (26100, false, false),
    ] {
        assert_eq!(
            super::windows_1809_client(OsVersion::new(10, 0, 0, build), server),
            expected,
            "build {build}, server {server}"
        );
    }
}
