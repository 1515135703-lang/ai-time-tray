fn main() {
    #[cfg(target_os = "windows")]
    {
        let temp_dir = std::env::temp_dir().join("ai_time_tray_resource");
        std::fs::create_dir_all(&temp_dir).expect("create temp resource dir");
        let temp_icon = temp_dir.join("app.ico");
        let temp_rc = temp_dir.join("resource.rc");
        std::fs::copy("assets/app.ico", &temp_icon).expect("copy app icon");

        let icon_path = temp_icon
            .display()
            .to_string()
            .replace('\\', "\\\\");
        let rc = format!(
            r#"#pragma code_page(65001)
1 ICON "{}"
"#,
            icon_path
        );
        std::fs::write(&temp_rc, rc).expect("write resource script");

        let mut resource = winresource::WindowsResource::new();
        resource.set_resource_file(temp_rc.to_str().expect("resource path"));
        resource.set_output_directory(temp_dir.to_str().expect("resource output dir"));
        resource.compile().expect("compile Windows resources");
    }
}
