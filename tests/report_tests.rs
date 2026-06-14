use ai_time_tray::activity::{ActivityInterval, ToolKind};
use ai_time_tray::reports::build_summary;
use chrono::{TimeZone, Utc};

fn interval(
    tool: ToolKind,
    project_path: &str,
    start_minute: u32,
    end_minute: u32,
) -> ActivityInterval {
    ActivityInterval {
        tool,
        project_path: project_path.to_string(),
        session_name: None,
        session_id: None,
        start: Utc
            .with_ymd_and_hms(2026, 6, 14, 8, start_minute, 0)
            .unwrap(),
        end: Utc.with_ymd_and_hms(2026, 6, 14, 8, end_minute, 0).unwrap(),
        sources: vec!["test.jsonl".to_string()],
    }
}

fn session_interval(
    tool: ToolKind,
    project_path: &str,
    session_name: &str,
    start_minute: u32,
    end_minute: u32,
) -> ActivityInterval {
    ActivityInterval {
        tool,
        project_path: project_path.to_string(),
        session_name: Some(session_name.to_string()),
        session_id: None,
        start: Utc
            .with_ymd_and_hms(2026, 6, 14, 8, start_minute, 0)
            .unwrap(),
        end: Utc.with_ymd_and_hms(2026, 6, 14, 8, end_minute, 0).unwrap(),
        sources: vec!["test.jsonl".to_string()],
    }
}

fn session_id_interval(
    tool: ToolKind,
    project_path: &str,
    session_id: &str,
    start_minute: u32,
    end_minute: u32,
) -> ActivityInterval {
    ActivityInterval {
        tool,
        project_path: project_path.to_string(),
        session_name: None,
        session_id: Some(session_id.to_string()),
        start: Utc
            .with_ymd_and_hms(2026, 6, 14, 8, start_minute, 0)
            .unwrap(),
        end: Utc.with_ymd_and_hms(2026, 6, 14, 8, end_minute, 0).unwrap(),
        sources: vec!["test.jsonl".to_string()],
    }
}

#[test]
fn summarizes_today_by_tool_and_project() {
    let summary = build_summary(
        &[
            interval(ToolKind::Codex, "C:\\work\\app", 0, 10),
            interval(ToolKind::ClaudeCode, "C:\\work\\app", 20, 25),
            interval(ToolKind::Codex, "C:\\work\\other", 30, 32),
            interval(ToolKind::AntiGravityCli, "C:\\work\\ag", 40, 43),
        ],
        Utc.with_ymd_and_hms(2026, 6, 14, 12, 0, 0).unwrap(),
    );

    assert_eq!(summary.today_total_seconds, 20 * 60);
    assert_eq!(summary.today_by_tool.get("Codex"), Some(&(12 * 60)));
    assert_eq!(summary.today_by_tool.get("Claude Code"), Some(&(5 * 60)));
    assert_eq!(
        summary.today_by_tool.get("Anti-Gravity CLI"),
        Some(&(3 * 60))
    );
    assert_eq!(
        summary.today_by_project.get("C:\\work\\app"),
        Some(&(15 * 60))
    );
    assert_eq!(
        summary.today_by_project.get("C:\\work\\other"),
        Some(&(2 * 60))
    );
    assert_eq!(
        summary.today_by_project.get("C:\\work\\ag"),
        Some(&(3 * 60))
    );

    assert!(summary
        .today_project_rows
        .iter()
        .any(|row| row.tool == "Codex" && row.label == "C:\\work\\app" && row.seconds == 10 * 60));
}

#[test]
fn summarizes_today_by_session_with_tool_on_each_row() {
    let summary = build_summary(
        &[
            session_interval(ToolKind::Codex, "C:\\work\\app", "Fix login", 0, 10),
            session_interval(ToolKind::ClaudeCode, "C:\\work\\app", "Draft copy", 20, 25),
            session_id_interval(
                ToolKind::AntiGravityCli,
                "C:\\work\\ag",
                "dbc04817-ad0c-48f7-89fa-6dc5ce90ea70",
                30,
                32,
            ),
        ],
        Utc.with_ymd_and_hms(2026, 6, 14, 12, 0, 0).unwrap(),
    );

    assert!(summary
        .today_session_rows
        .iter()
        .any(|row| row.tool == "Codex" && row.label == "Fix login" && row.seconds == 10 * 60));
    assert!(summary
        .today_session_rows
        .iter()
        .any(|row| row.tool == "Claude Code"
            && row.label == "Draft copy"
            && row.seconds == 5 * 60));
    assert!(summary
        .today_session_rows
        .iter()
        .any(|row| row.tool == "Anti-Gravity CLI"
            && row.label == "Anti-Gravity CLI dbc04817"
            && row.seconds == 2 * 60));
}

#[test]
fn session_rows_fall_back_to_tool_and_short_session_id_not_project_path() {
    let summary = build_summary(
        &[session_id_interval(
            ToolKind::Codex,
            "C:\\Users\\Administrator\\Documents\\New project",
            "019ec4f7-c444-7ba3-8e65-d330956a2399",
            0,
            10,
        )],
        Utc.with_ymd_and_hms(2026, 6, 14, 12, 0, 0).unwrap(),
    );

    assert!(summary
        .today_session_rows
        .iter()
        .any(|row| row.tool == "Codex" && row.label == "Codex 019ec4f7" && row.seconds == 10 * 60));
    assert!(!summary
        .today_session_rows
        .iter()
        .any(|row| row.label == "C:\\Users\\Administrator\\Documents\\New project"));
}

#[test]
fn excludes_intervals_from_other_days_from_today_summary() {
    let intervals = vec![ActivityInterval {
        tool: ToolKind::Codex,
        project_path: "C:\\old".to_string(),
        session_name: Some("Old work".to_string()),
        session_id: None,
        start: Utc.with_ymd_and_hms(2026, 6, 13, 23, 50, 0).unwrap(),
        end: Utc.with_ymd_and_hms(2026, 6, 13, 23, 55, 0).unwrap(),
        sources: vec![],
    }];

    let summary = build_summary(
        &intervals,
        Utc.with_ymd_and_hms(2026, 6, 14, 12, 0, 0).unwrap(),
    );

    assert_eq!(summary.today_total_seconds, 0);
    assert!(summary.today_by_tool.is_empty());
    assert!(summary.today_by_project.is_empty());
    assert!(summary.today_project_rows.is_empty());
    assert!(summary.today_session_rows.is_empty());
}
