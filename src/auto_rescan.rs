use crate::activity::ActivityInterval;
use chrono::{DateTime, Utc};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const AUTO_RESCAN_SECONDS: u64 = 60;

#[derive(Clone, Debug)]
pub struct ScanState {
    pub intervals: Vec<ActivityInterval>,
    pub last_scanned_at: DateTime<Utc>,
}

pub type SharedScanState = Arc<Mutex<ScanState>>;

pub fn refresh_scan_state(
    state: &SharedScanState,
    scanned_at: DateTime<Utc>,
    load_intervals: impl FnOnce() -> Vec<ActivityInterval>,
) {
    let refreshed = load_intervals();
    if let Ok(mut guard) = state.lock() {
        guard.intervals = refreshed;
        guard.last_scanned_at = scanned_at;
    }
}

pub fn start_auto_rescan(
    state: SharedScanState,
    load_intervals: impl Fn() -> Vec<ActivityInterval> + Send + 'static,
) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(AUTO_RESCAN_SECONDS));
        refresh_scan_state(&state, Utc::now(), &load_intervals);
    });
}
