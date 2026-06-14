#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use ai_time_tray::activity::{merge_events, ActivityInterval};
use ai_time_tray::auto_rescan::{refresh_scan_state, start_auto_rescan, ScanState};
use ai_time_tray::log_scanner::{default_home_dir, scan_default_logs};
use ai_time_tray::server::{start_dashboard_server, SharedIntervals};
use ai_time_tray::tray::{run_tray, TrayActions};
use chrono::Utc;
use std::sync::{Arc, Mutex};

const GAP_MINUTES: i64 = 10;
const MINIMUM_MINUTES: i64 = 1;
const DASHBOARD_PORT: u16 = 47631;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let intervals: SharedIntervals = Arc::new(Mutex::new(ScanState {
        intervals: load_intervals(),
        last_scanned_at: Utc::now(),
    }));
    let dashboard_url = start_dashboard_server(intervals.clone(), DASHBOARD_PORT);
    start_auto_rescan(intervals.clone(), load_intervals);

    let rescan_intervals = intervals.clone();

    run_tray(
        dashboard_url,
        TrayActions {
            rescan: Box::new(move || {
                refresh_scan_state(&rescan_intervals, Utc::now(), load_intervals);
            }),
        },
    )
}

fn load_intervals() -> Vec<ActivityInterval> {
    let Some(home_dir) = default_home_dir() else {
        return Vec::new();
    };

    merge_events(scan_default_logs(&home_dir), GAP_MINUTES, MINIMUM_MINUTES)
}
