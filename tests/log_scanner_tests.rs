use ai_time_tray::activity::ToolKind;
use ai_time_tray::log_scanner::{
    parse_antigravity_cli_history_line, parse_antigravity_cli_log_line, parse_claude_line,
    parse_codex_line, scan_default_logs,
};
use std::fs;

#[test]
fn parses_codex_session_meta_with_cwd() {
    let line = r#"{"timestamp":"2026-06-14T07:10:46.570Z","type":"session_meta","payload":{"id":"019ec4f7","timestamp":"2026-06-14T07:10:37.534Z","cwd":"C:\\Users\\Administrator\\Documents\\New project","originator":"Codex Desktop"}}"#;

    let event = parse_codex_line(line, "codex.jsonl").expect("event");

    assert_eq!(event.tool, ToolKind::Codex);
    assert_eq!(
        event.project_path,
        "C:\\Users\\Administrator\\Documents\\New project"
    );
    assert_eq!(event.session_id.as_deref(), Some("019ec4f7"));
    assert_eq!(event.source, "codex.jsonl");
}

#[test]
fn parses_codex_session_id_from_rollout_source_when_line_has_no_id() {
    let line = r#"{"timestamp":"2026-06-14T07:12:46.570Z","type":"turn_context","payload":{"turn_id":"turn-1","timestamp":"2026-06-14T07:12:46.570Z","cwd":"C:\\Users\\Administrator\\Documents\\New project"}}"#;
    let source = r#"C:\Users\Administrator\.codex\sessions\2026\06\14\rollout-2026-06-14T15-10-37-019ec4f7-c444-7ba3-8e65-d330956a2399.jsonl"#;

    let event = parse_codex_line(line, source).expect("event");

    assert_eq!(
        event.session_id.as_deref(),
        Some("019ec4f7-c444-7ba3-8e65-d330956a2399")
    );
    assert_eq!(event.session_name.as_deref(), Some("Codex 019ec4f7"));
}

#[test]
fn parses_claude_line_with_cwd() {
    let line = r#"{"type":"user","timestamp":"2026-06-04T12:57:16.326Z","cwd":"D:\\gitee 仓库\\外部大脑","sessionId":"dc556eca","message":{"role":"user","content":"secret prompt"}}"#;

    let event = parse_claude_line(line, "claude.jsonl").expect("event");

    assert_eq!(event.tool, ToolKind::ClaudeCode);
    assert_eq!(event.project_path, "D:\\gitee 仓库\\外部大脑");
    assert_eq!(event.session_id.as_deref(), Some("dc556eca"));
}

#[test]
fn parses_claude_history_line_with_project_and_millisecond_timestamp() {
    let line = r#"{"display":"secret prompt","timestamp":1781410969817,"project":"D:\\gitee 仓库\\外部大脑","sessionId":"dc556eca"}"#;

    let event = parse_claude_line(line, "history.jsonl").expect("event");

    assert_eq!(event.tool, ToolKind::ClaudeCode);
    assert_eq!(event.project_path, "D:\\gitee 仓库\\外部大脑");
    assert_eq!(event.session_id.as_deref(), Some("dc556eca"));
}

#[test]
fn ignores_message_content_and_pasted_content() {
    let line = r#"{"display":"do not keep this","pastedContents":{"1":{"content":"private pasted text"}},"timestamp":1781410969817,"project":"D:\\project","sessionId":"s1"}"#;

    let event = parse_claude_line(line, "history.jsonl").expect("event");
    let debug = format!("{event:?}");

    assert!(!debug.contains("do not keep this"));
    assert!(!debug.contains("private pasted text"));
    assert_eq!(event.project_path, "D:\\project");
}

#[test]
fn parses_antigravity_cli_history_line_with_workspace() {
    let line = r#"{"display":"secret prompt","timestamp":1781424769219,"workspace":"C:\\Users\\Administrator\\Desktop","conversationId":"dbc04817-ad0c-48f7-89fa-6dc5ce90ea70"}"#;

    let event = parse_antigravity_cli_history_line(line, "history.jsonl").expect("event");

    assert_eq!(event.tool, ToolKind::AntiGravityCli);
    assert_eq!(event.project_path, "C:\\Users\\Administrator\\Desktop");
    assert_eq!(
        event.session_id.as_deref(),
        Some("dbc04817-ad0c-48f7-89fa-6dc5ce90ea70")
    );
    assert_eq!(event.source, "history.jsonl");
}

#[test]
fn ignores_antigravity_cli_history_lines_without_conversation_id() {
    let line = r#"{"display":"/clear","timestamp":1781403285365,"workspace":"C:\\Users\\Administrator\\Desktop","type":"slash_command"}"#;

    assert!(parse_antigravity_cli_history_line(line, "history.jsonl").is_none());
}

#[test]
fn parses_antigravity_cli_log_forwarding_line_with_current_project() {
    let line = "I0614 14:48:34.224025 31796 conversation_manager.go:463] Forwarding user message to conversation dbc04817-ad0c-48f7-89fa-6dc5ce90ea70 (items=1, media=0)";

    let event = parse_antigravity_cli_log_line(line, "cli.log", "D:\\project").expect("event");

    assert_eq!(event.tool, ToolKind::AntiGravityCli);
    assert_eq!(event.project_path, "D:\\project");
    assert_eq!(
        event.session_id.as_deref(),
        Some("dbc04817-ad0c-48f7-89fa-6dc5ce90ea70")
    );
}

#[test]
fn ignores_antigravity_cli_log_lines_without_user_activity() {
    let line = "I0614 14:48:13.128464 31796 server.go:210] Creating CLI server backend: product=antigravity workspaceDirs=[C:\\Users\\Administrator\\Desktop]";

    assert!(parse_antigravity_cli_log_line(line, "cli.log", "C:\\work\\ag-project").is_none());
}

#[test]
fn antigravity_cli_annotation_title_overrides_short_conversation_id() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join(".gemini").join("antigravity-cli");
    fs::create_dir_all(root.join("annotations")).unwrap();
    fs::write(
        root.join("history.jsonl"),
        r#"{"display":"secret prompt","timestamp":1781424769219,"workspace":"C:\\Users\\Administrator\\Desktop","conversationId":"cd6c9c42-4033-4b96-90a6-749d00eeafe8"}"#,
    )
    .unwrap();
    fs::write(
        root.join("annotations")
            .join("cd6c9c42-4033-4b96-90a6-749d00eeafe8.pbtxt"),
        r#"title:"增加销售额显示数据""#,
    )
    .unwrap();

    let events = scan_default_logs(home.path());

    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].session_name.as_deref(),
        Some("增加销售额显示数据")
    );
}
