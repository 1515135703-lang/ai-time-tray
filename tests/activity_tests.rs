use ai_time_tray::activity::{merge_events, ActivityEvent, ToolKind};
use chrono::{TimeZone, Utc};

fn event(tool: ToolKind, project_path: &str, minute: u32) -> ActivityEvent {
    ActivityEvent {
        tool,
        project_path: project_path.to_string(),
        session_name: None,
        session_id: Some("session-1".to_string()),
        timestamp: Utc.with_ymd_and_hms(2026, 6, 14, 8, minute, 0).unwrap(),
        source: "test.jsonl".to_string(),
    }
}

#[test]
fn keeps_different_sessions_in_separate_intervals() {
    let mut first = event(ToolKind::Codex, "C:\\work\\app", 0);
    first.session_name = Some("Session A".to_string());
    let mut second = event(ToolKind::Codex, "C:\\work\\app", 1);
    second.session_name = Some("Session B".to_string());

    let intervals = merge_events(vec![first, second], 10, 1);

    assert_eq!(intervals.len(), 2);
    assert_eq!(intervals[0].session_name.as_deref(), Some("Session A"));
    assert_eq!(intervals[1].session_name.as_deref(), Some("Session B"));
}

#[test]
fn merges_events_for_same_tool_and_project_within_ten_minutes() {
    let intervals = merge_events(
        vec![
            event(ToolKind::Codex, "C:\\work\\app", 0),
            event(ToolKind::Codex, "C:\\work\\app", 4),
            event(ToolKind::Codex, "C:\\work\\app", 9),
        ],
        10,
        1,
    );

    assert_eq!(intervals.len(), 1);
    assert_eq!(
        intervals[0].start,
        Utc.with_ymd_and_hms(2026, 6, 14, 8, 0, 0).unwrap()
    );
    assert_eq!(
        intervals[0].end,
        Utc.with_ymd_and_hms(2026, 6, 14, 8, 9, 0).unwrap()
    );
    assert_eq!(intervals[0].duration_seconds(), 9 * 60);
}

#[test]
fn splits_events_when_gap_is_more_than_ten_minutes() {
    let intervals = merge_events(
        vec![
            event(ToolKind::Codex, "C:\\work\\app", 0),
            event(ToolKind::Codex, "C:\\work\\app", 9),
            event(ToolKind::Codex, "C:\\work\\app", 25),
        ],
        10,
        1,
    );

    assert_eq!(intervals.len(), 2);
    assert_eq!(intervals[0].duration_seconds(), 9 * 60);
    assert_eq!(intervals[1].duration_seconds(), 60);
}

#[test]
fn keeps_different_tools_and_projects_in_separate_intervals() {
    let intervals = merge_events(
        vec![
            event(ToolKind::Codex, "C:\\work\\app", 0),
            event(ToolKind::ClaudeCode, "C:\\work\\app", 1),
            event(ToolKind::Codex, "C:\\work\\other", 2),
        ],
        10,
        1,
    );

    assert_eq!(intervals.len(), 3);
    assert!(intervals
        .iter()
        .all(|interval| interval.duration_seconds() == 60));
}
