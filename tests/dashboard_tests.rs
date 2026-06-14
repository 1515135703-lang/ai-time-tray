use ai_time_tray::server::dashboard_html;

#[test]
fn dashboard_uses_chinese_product_title() {
    let html = dashboard_html();

    assert!(html.contains("<title>AI &#26102;&#38388;&#32479;&#35745;</title>"));
    assert!(html.contains("<h1>AI &#26102;&#38388;&#32479;&#35745;</h1>"));
    assert!(!html.contains("<h1>AI Time Tray</h1>"));
}

#[test]
fn dashboard_has_antigravity_cli_card() {
    let html = dashboard_html();

    assert!(html.contains("Anti-Gravity CLI"));
    assert!(html.contains("id=\"antigravity\""));
    assert!(html.contains("['Anti-Gravity CLI']"));
}

#[test]
fn dashboard_has_grouping_toggle_and_tool_column() {
    let html = dashboard_html();

    assert!(html.contains("data-mode=\"project\""));
    assert!(html.contains("data-mode=\"session\""));
    assert!(html.contains("today_project_rows"));
    assert!(html.contains("today_session_rows"));
    assert!(html.contains("<th>&#36719;&#20214;</th>"));
}

#[test]
fn dashboard_shows_last_scan_time_from_summary() {
    let html = dashboard_html();

    assert!(html.contains("id=\"last-scan\""));
    assert!(html.contains("last_scanned_at"));
    assert!(html.contains("\\u6700\\u540e\\u626b\\u63cf"));
}

#[test]
fn dashboard_dynamic_time_labels_do_not_use_html_entities() {
    let html = dashboard_html();

    assert!(!html.contains("`${h}&#23567;&#26102;${m}&#20998;`"));
    assert!(!html.contains("`${m}&#20998;`"));
    assert!(html.contains(r"`${h}\u5c0f\u65f6${m}\u5206`"));
    assert!(html.contains(r"`${m}\u5206`"));
}

#[test]
fn dashboard_uses_polished_desktop_app_layout() {
    let html = dashboard_html();

    assert!(html.contains("app-shell"));
    assert!(html.contains("summary-card"));
    assert!(html.contains("metric-strip"));
    assert!(html.contains("records-panel"));
    assert!(html.contains("status-pill"));
}
