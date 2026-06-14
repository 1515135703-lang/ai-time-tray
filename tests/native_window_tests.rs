#[test]
fn windows_build_uses_gui_subsystem_to_avoid_console_window() {
    let main_rs = std::fs::read_to_string("src/main.rs").unwrap();

    assert!(main_rs.contains("windows_subsystem = \"windows\""));
}

#[test]
fn tray_opens_native_window_instead_of_external_browser() {
    let main_rs = std::fs::read_to_string("src/main.rs").unwrap();

    assert!(!main_rs.contains("webbrowser::open"));
    assert!(main_rs.contains("run_tray("));
}

#[test]
fn cargo_uses_wry_for_embedded_webview_and_not_webbrowser() {
    let cargo = std::fs::read_to_string("Cargo.toml").unwrap();

    assert!(cargo.contains("wry = "));
    assert!(!cargo.contains("webbrowser = "));
}
