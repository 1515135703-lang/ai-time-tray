use ai_time_tray::tray::timer_icon_rgba;

#[test]
fn timer_icon_has_transparent_corners_and_visible_clock_face() {
    let rgba = timer_icon_rgba(32);

    assert_eq!(rgba.len(), 32 * 32 * 4);
    assert_eq!(rgba[3], 0);

    let center = ((16 * 32 + 16) * 4) as usize;
    assert_eq!(rgba[center + 3], 255);

    let face = ((20 * 32 + 16) * 4) as usize;
    assert!(rgba[face] > 220);
    assert!(rgba[face + 1] > 230);
    assert!(rgba[face + 2] > 240);
    assert_eq!(rgba[face + 3], 255);
}

#[test]
fn titlebar_window_uses_same_timer_icon_source() {
    let tray_rs = std::fs::read_to_string("src/tray.rs").unwrap();

    assert!(tray_rs.contains("with_window_icon(Some(build_window_icon()))"));
    assert!(tray_rs.contains("build_tray_icon()"));
    assert!(tray_rs.contains("timer_icon_rgba(32)"));
}
