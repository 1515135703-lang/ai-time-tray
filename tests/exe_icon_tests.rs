#[test]
fn windows_exe_icon_is_embedded_from_app_icon_resource() {
    let cargo = std::fs::read_to_string("Cargo.toml").unwrap();
    let build_rs = std::fs::read_to_string("build.rs").unwrap();

    assert!(cargo.contains("winresource = "));
    assert!(build_rs.contains("assets/app.ico"));
    assert!(build_rs.contains("set_resource_file"));
    assert!(build_rs.contains("1 ICON"));
    assert!(std::path::Path::new("assets/app.ico").exists());
}
