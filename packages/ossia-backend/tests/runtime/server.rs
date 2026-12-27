use super::process_alive;

#[test]
fn parent_liveness_distinguishes_current_and_impossible_pids() {
    assert!(process_alive(std::process::id()));
    assert!(!process_alive(u32::MAX));
}

#[test]
fn only_1809_desktop_launches_allow_a_slow_first_engine_check() {
    use super::child_start_timeout;
    use std::time::Duration;

    let desktop = Some(std::process::id());
    assert_eq!(child_start_timeout(desktop, true), Duration::from_secs(120));
    assert_eq!(child_start_timeout(desktop, false), Duration::from_secs(15));
    assert_eq!(child_start_timeout(None, true), Duration::from_secs(15));
    assert_eq!(child_start_timeout(None, false), Duration::from_secs(15));
}
