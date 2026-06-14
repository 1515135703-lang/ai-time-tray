use ai_time_tray::activity::{ActivityInterval, ToolKind};
use ai_time_tray::auto_rescan::{refresh_scan_state, ScanState, AUTO_RESCAN_SECONDS};
use chrono::{TimeZone, Utc};
use std::sync::{Arc, Mutex};

fn interval(project_path: &str) -> ActivityInterval {
    ActivityInterval {
        tool: ToolKind::Codex,
        project_path: project_path.to_string(),
        session_name: Some("Test session".to_string()),
        session_id: Some("session-1".to_string()),
        start: Utc.with_ymd_and_hms(2026, 6, 14, 8, 0, 0).unwrap(),
        end: Utc.with_ymd_and_hms(2026, 6, 14, 8, 1, 0).unwrap(),
        sources: vec!["test.jsonl".to_string()],
    }
}

#[test]
fn automatic_rescan_interval_is_sixty_seconds() {
    assert_eq!(AUTO_RESCAN_SECONDS, 60);
}

#[test]
fn refresh_scan_state_replaces_intervals_and_scan_time() {
    let shared = Arc::new(Mutex::new(ScanState {
        intervals: vec![interval("C:\\old")],
        last_scanned_at: Utc.with_ymd_and_hms(2026, 6, 14, 8, 0, 0).unwrap(),
    }));
    let refreshed_at = Utc.with_ymd_and_hms(2026, 6, 14, 9, 0, 0).unwrap();

    refresh_scan_state(&shared, refreshed_at, || vec![interval("C:\\new")]);

    let state = shared.lock().unwrap();
    assert_eq!(state.intervals.len(), 1);
    assert_eq!(state.intervals[0].project_path, "C:\\new");
    assert_eq!(state.last_scanned_at, refreshed_at);
}
