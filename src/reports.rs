use crate::activity::ActivityInterval;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SummaryRow {
    pub tool: String,
    pub label: String,
    pub seconds: i64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Summary {
    pub generated_at: DateTime<Utc>,
    pub last_scanned_at: DateTime<Utc>,
    pub today: NaiveDate,
    pub today_total_seconds: i64,
    pub today_by_tool: BTreeMap<String, i64>,
    pub today_by_project: BTreeMap<String, i64>,
    pub today_project_rows: Vec<SummaryRow>,
    pub today_session_rows: Vec<SummaryRow>,
    pub interval_count: usize,
}

pub fn build_summary(intervals: &[ActivityInterval], now: DateTime<Utc>) -> Summary {
    let today = now.date_naive();
    let mut today_total_seconds = 0;
    let mut today_by_tool = BTreeMap::new();
    let mut today_by_project = BTreeMap::new();
    let mut project_rows: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut session_rows: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut interval_count = 0;

    for interval in intervals {
        if interval.start.date_naive() != today {
            continue;
        }

        let seconds = interval.duration_seconds();
        today_total_seconds += seconds;
        interval_count += 1;
        *today_by_tool
            .entry(interval.tool.label().to_string())
            .or_insert(0) += seconds;
        *today_by_project
            .entry(interval.project_path.clone())
            .or_insert(0) += seconds;

        let tool = interval.tool.label().to_string();
        *project_rows
            .entry((tool.clone(), interval.project_path.clone()))
            .or_insert(0) += seconds;
        let session_label = session_label(interval);
        *session_rows.entry((tool, session_label)).or_insert(0) += seconds;
    }

    let today_project_rows = rows_from_map(project_rows);
    let today_session_rows = rows_from_map(session_rows);

    Summary {
        generated_at: now,
        last_scanned_at: now,
        today,
        today_total_seconds,
        today_by_tool,
        today_by_project,
        today_project_rows,
        today_session_rows,
        interval_count,
    }
}

pub fn build_summary_with_scan_time(
    intervals: &[ActivityInterval],
    now: DateTime<Utc>,
    last_scanned_at: DateTime<Utc>,
) -> Summary {
    let mut summary = build_summary(intervals, now);
    summary.last_scanned_at = last_scanned_at;
    summary
}

fn session_label(interval: &ActivityInterval) -> String {
    if let Some(name) = interval
        .session_name
        .as_ref()
        .filter(|name| !name.is_empty())
    {
        return name.clone();
    }

    if let Some(id) = interval.session_id.as_ref().filter(|id| !id.is_empty()) {
        let short: String = id.chars().take(8).collect();
        return format!("{} {short}", interval.tool.label());
    }

    format!("{} unknown session", interval.tool.label())
}

fn rows_from_map(rows: BTreeMap<(String, String), i64>) -> Vec<SummaryRow> {
    let mut rows: Vec<SummaryRow> = rows
        .into_iter()
        .map(|((tool, label), seconds)| SummaryRow {
            tool,
            label,
            seconds,
        })
        .collect();
    rows.sort_by(|left, right| {
        right
            .seconds
            .cmp(&left.seconds)
            .then(left.tool.cmp(&right.tool))
            .then(left.label.cmp(&right.label))
    });
    rows
}
