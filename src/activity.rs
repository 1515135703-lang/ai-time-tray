use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum ToolKind {
    Codex,
    ClaudeCode,
    AntiGravityCli,
}

impl ToolKind {
    pub fn label(&self) -> &'static str {
        match self {
            ToolKind::Codex => "Codex",
            ToolKind::ClaudeCode => "Claude Code",
            ToolKind::AntiGravityCli => "Anti-Gravity CLI",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActivityEvent {
    pub tool: ToolKind,
    pub project_path: String,
    pub session_name: Option<String>,
    pub session_id: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub source: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActivityInterval {
    pub tool: ToolKind,
    pub project_path: String,
    pub session_name: Option<String>,
    pub session_id: Option<String>,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub sources: Vec<String>,
}

impl ActivityInterval {
    pub fn duration_seconds(&self) -> i64 {
        (self.end - self.start).num_seconds().max(0)
    }
}

pub fn merge_events(
    mut events: Vec<ActivityEvent>,
    gap_minutes: i64,
    minimum_minutes: i64,
) -> Vec<ActivityInterval> {
    events.sort_by(|left, right| {
        left.tool
            .cmp(&right.tool)
            .then(left.project_path.cmp(&right.project_path))
            .then(left.session_id.cmp(&right.session_id))
            .then(left.session_name.cmp(&right.session_name))
            .then(left.timestamp.cmp(&right.timestamp))
    });

    let gap = Duration::minutes(gap_minutes);
    let minimum = Duration::minutes(minimum_minutes);
    let mut intervals: Vec<ActivityInterval> = Vec::new();

    for event in events {
        if let Some(current) = intervals.last_mut() {
            let same_bucket =
                current.tool == event.tool && current.project_path == event.project_path;
            let same_session = current.session_id == event.session_id
                && current.session_name == event.session_name;
            let close_enough = event.timestamp - current.end <= gap;

            if same_bucket && same_session && close_enough {
                if event.timestamp > current.end {
                    current.end = event.timestamp;
                }
                if !current.sources.contains(&event.source) {
                    current.sources.push(event.source);
                }
                continue;
            }
        }

        intervals.push(ActivityInterval {
            tool: event.tool,
            project_path: event.project_path,
            session_name: event.session_name,
            session_id: event.session_id,
            start: event.timestamp,
            end: event.timestamp + minimum,
            sources: vec![event.source],
        });
    }

    intervals
}
