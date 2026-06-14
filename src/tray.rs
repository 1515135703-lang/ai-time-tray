use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon as TrayIconImage, TrayIcon, TrayIconBuilder};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Icon as WindowIcon, Window, WindowId};
use wry::{Rect, WebView, WebViewBuilder};

const OPEN_ID: &str = "open-dashboard";
const RESCAN_ID: &str = "rescan";
const QUIT_ID: &str = "quit";

pub struct TrayActions {
    pub rescan: Box<dyn Fn() + Send + Sync + 'static>,
}

pub fn run_tray(
    dashboard_url: String,
    actions: TrayActions,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = TrayApp {
        tray_icon: None,
        window: None,
        webview: None,
        dashboard_url,
        actions,
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}

struct TrayApp {
    tray_icon: Option<TrayIcon>,
    window: Option<Window>,
    webview: Option<WebView>,
    dashboard_url: String,
    actions: TrayActions,
}

impl ApplicationHandler for TrayApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.tray_icon.is_none() {
            self.create_tray_icon();
        }

        if self.window.is_none() {
            self.create_dashboard_window(event_loop);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Wait);

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            match event.id.0.as_str() {
                OPEN_ID => self.show_dashboard_window(event_loop),
                RESCAN_ID => {
                    (self.actions.rescan)();
                    self.reload_dashboard();
                }
                QUIT_ID => event_loop.exit(),
                _ => {}
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.window.as_ref().map(Window::id) != Some(window_id) {
            return;
        }

        match event {
            WindowEvent::Resized(size) => self.resize_webview(size.width, size.height),
            WindowEvent::CloseRequested => {
                if let Some(window) = self.window.as_ref() {
                    window.set_visible(false);
                }
            }
            _ => {}
        }
    }
}

impl TrayApp {
    fn create_tray_icon(&mut self) {
        let menu = Menu::new();
        let open = MenuItem::with_id(MenuId::new(OPEN_ID), "打开统计面板", true, None);
        let rescan = MenuItem::with_id(MenuId::new(RESCAN_ID), "重新扫描日志", true, None);
        let quit = MenuItem::with_id(MenuId::new(QUIT_ID), "退出", true, None);
        let _ = menu.append_items(&[&open, &rescan, &quit]);

        self.tray_icon = TrayIconBuilder::new()
            .with_tooltip("AI 时间统计")
            .with_menu(Box::new(menu))
            .with_icon(build_tray_icon())
            .build()
            .ok();
    }

    fn create_dashboard_window(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title("AI 时间统计")
            .with_window_icon(Some(build_window_icon()))
            .with_inner_size(LogicalSize::new(1080.0, 720.0))
            .with_min_inner_size(LogicalSize::new(860.0, 560.0));

        let Ok(window) = event_loop.create_window(attributes) else {
            return;
        };

        let Ok(webview) = WebViewBuilder::new()
            .with_url(&self.dashboard_url)
            .build_as_child(&window)
        else {
            return;
        };

        let size = window.inner_size();
        self.window = Some(window);
        self.webview = Some(webview);
        self.resize_webview(size.width, size.height);
    }

    fn show_dashboard_window(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            self.create_dashboard_window(event_loop);
        }

        if let Some(window) = self.window.as_ref() {
            window.set_visible(true);
            window.focus_window();
        }
    }

    fn reload_dashboard(&self) {
        if let Some(webview) = self.webview.as_ref() {
            let _ = webview.evaluate_script("window.load && window.load();");
        }
    }

    fn resize_webview(&self, width: u32, height: u32) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let Some(webview) = self.webview.as_ref() else {
            return;
        };

        let size: LogicalSize<f64> =
            winit::dpi::PhysicalSize::new(width, height).to_logical(window.scale_factor());
        let _ = webview.set_bounds(Rect {
            position: LogicalPosition::new(0, 0).into(),
            size: LogicalSize::new(size.width, size.height).into(),
        });
    }
}

fn build_tray_icon() -> TrayIconImage {
    TrayIconImage::from_rgba(timer_icon_rgba(32), 32, 32).expect("valid tray icon")
}

fn build_window_icon() -> WindowIcon {
    WindowIcon::from_rgba(timer_icon_rgba(32), 32, 32).expect("valid window icon")
}

pub fn timer_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    let center = (size as f32 - 1.0) / 2.0;
    let clock_center_y = center + size as f32 * 0.04;
    let radius = size as f32 * 0.37;
    let rim_inner = radius * 0.78;
    let face_radius = radius * 0.68;
    let crown_y = clock_center_y - radius - size as f32 * 0.12;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;
            let dx = fx - center;
            let dy = fy - clock_center_y;
            let dist = (dx * dx + dy * dy).sqrt();

            let mut color = [0, 0, 0, 0];
            let crown = (fx - center).abs() <= size as f32 * 0.11
                && (fy - crown_y).abs() <= size as f32 * 0.06;
            let bridge = (fx - center).abs() <= size as f32 * 0.2
                && (fy - (clock_center_y - radius * 0.96)).abs() <= size as f32 * 0.045;

            if crown || bridge {
                color = [37, 99, 235, 255];
            } else if dist <= radius {
                if dist >= rim_inner {
                    let lift = ((clock_center_y - fy).max(0.0) / size as f32 * 58.0) as u8;
                    color = [
                        29u8.saturating_add(lift),
                        78u8.saturating_add(lift / 2),
                        216,
                        255,
                    ];
                } else if dist <= face_radius {
                    color = [248, 252, 255, 255];
                } else {
                    color = [219, 234, 254, 255];
                }

                let hour_hand =
                    dx.abs() <= size as f32 * 0.032 && dy <= 1.5 && dy >= -(size as f32) * 0.2;
                let minute_hand = (dy + dx * 0.52).abs() <= size as f32 * 0.04
                    && dx >= -(size as f32) * 0.02
                    && dx <= size as f32 * 0.23
                    && dy <= size as f32 * 0.13;
                let center_pin = dist <= size as f32 * 0.055;

                if hour_hand || minute_hand || center_pin {
                    color = [15, 23, 42, 255];
                }

                let tick = (dist - face_radius * 0.83).abs() <= 0.8
                    && (dx.abs() <= 1.0 || dy.abs() <= 1.0);
                if tick {
                    color = [59, 130, 246, 255];
                }
            }

            rgba.extend_from_slice(&color);
        }
    }

    rgba
}
