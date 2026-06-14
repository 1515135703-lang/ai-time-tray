use crate::activity::{ActivityEvent, ToolKind};
use chrono::{DateTime, Datelike, Local, NaiveDateTime, TimeZone, Utc};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn parse_codex_line(line: &str, source: &str) -> Option<ActivityEvent> {
    let value: Value = serde_json::from_str(line).ok()?;
    let payload = value.get("payload").unwrap_or(&Value::Null);
    let project_path = payload.get("cwd")?.as_str()?.to_string();
    let timestamp = parse_timestamp_value(
        payload
            .get("timestamp")
            .or_else(|| value.get("timestamp"))?,
    )?;
    let session_id = payload
        .get("id")
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| codex_session_id_from_source(source));
    let session_name = payload
        .get("thread_name")
        .or_else(|| payload.get("title"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| {
            session_id
                .as_ref()
                .map(|id| short_session_label("Codex", id))
        });

    Some(ActivityEvent {
        tool: ToolKind::Codex,
        project_path,
        session_name,
        session_id,
        timestamp,
        source: source.to_string(),
    })
}

pub fn parse_claude_line(line: &str, source: &str) -> Option<ActivityEvent> {
    let value: Value = serde_json::from_str(line).ok()?;
    let project_path = value
        .get("cwd")
        .or_else(|| value.get("project"))?
        .as_str()?
        .to_string();
    let timestamp = parse_timestamp_value(value.get("timestamp")?)?;
    let session_id = value
        .get("sessionId")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let session_name = value
        .get("aiTitle")
        .or_else(|| value.get("title"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .or_else(|| {
            session_id
                .as_ref()
                .map(|id| short_session_label("Claude", id))
        });

    Some(ActivityEvent {
        tool: ToolKind::ClaudeCode,
        project_path,
        session_name,
        session_id,
        timestamp,
        source: source.to_string(),
    })
}

pub fn parse_antigravity_cli_history_line(line: &str, source: &str) -> Option<ActivityEvent> {
    let value: Value = serde_json::from_str(line).ok()?;
    let project_path = value
        .get("workspace")
        .or_else(|| value.get("project"))
        .or_else(|| value.get("cwd"))?
        .as_str()?
        .to_string();
    let timestamp = parse_timestamp_value(value.get("timestamp")?)?;
    let session_id = value
        .get("conversationId")
        .or_else(|| value.get("sessionId"))
        .and_then(Value::as_str)
        .map(ToString::to_string)?;
    let session_name = Some(short_session_label("Anti-Gravity", &session_id));

    Some(ActivityEvent {
        tool: ToolKind::AntiGravityCli,
        project_path,
        session_name,
        session_id: Some(session_id),
        timestamp,
        source: source.to_string(),
    })
}

pub fn parse_antigravity_cli_log_line(
    line: &str,
    source: &str,
    current_project: &str,
) -> Option<ActivityEvent> {
    if !line.contains("Forwarding user message to conversation ") {
        return None;
    }

    let timestamp = parse_antigravity_cli_log_timestamp(line)?;
    let session_id = line
        .split("Forwarding user message to conversation ")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .map(ToString::to_string);

    Some(ActivityEvent {
        tool: ToolKind::AntiGravityCli,
        project_path: current_project.to_string(),
        session_name: session_id
            .as_ref()
            .map(|id| short_session_label("Anti-Gravity", id)),
        session_id,
        timestamp,
        source: source.to_string(),
    })
}

pub fn scan_default_logs(home_dir: &Path) -> Vec<ActivityEvent> {
    let mut events = Vec::new();
    let codex_sessions = home_dir.join(".codex").join("sessions");
    let codex_index = home_dir.join(".codex").join("session_index.jsonl");
    let claude_projects = home_dir.join(".claude").join("projects");
    let claude_history = home_dir.join(".claude").join("history.jsonl");
    let antigravity_cli_root = home_dir.join(".gemini").join("antigravity-cli");

    let codex_titles = read_codex_titles(&codex_index);
    events.extend(scan_tree_with_titles(
        &codex_sessions,
        parse_codex_line,
        &codex_titles,
    ));

    let claude_titles = read_claude_titles(&claude_projects);
    if claude_history.exists() {
        events.extend(scan_file_with_titles(
            &claude_history,
            parse_claude_line,
            &claude_titles,
        ));
    }
    events.extend(scan_tree_with_titles(
        &claude_projects,
        parse_claude_line,
        &claude_titles,
    ));
    events.extend(scan_antigravity_cli_logs(&antigravity_cli_root));

    events
}

fn scan_antigravity_cli_logs(root: &Path) -> Vec<ActivityEvent> {
    if !root.exists() {
        return Vec::new();
    }

    let titles = read_antigravity_cli_titles(&root.join("annotations"));
    let mut events = Vec::new();
    let history = root.join("history.jsonl");
    if history.exists() {
        events.extend(scan_file_with_titles(
            &history,
            parse_antigravity_cli_history_line,
            &titles,
        ));
    }

    let logs_root = root.join("log");
    if logs_root.exists() {
        events.extend(
            WalkDir::new(logs_root)
                .into_iter()
                .filter_map(Result::ok)
                .filter(|entry| entry.file_type().is_file())
                .filter(|entry| entry.file_name().to_string_lossy().starts_with("cli-"))
                .flat_map(|entry| scan_antigravity_cli_log_file(entry.path())),
        );
    }

    events
        .into_iter()
        .map(|mut event| {
            if let Some(title) = event.session_id.as_ref().and_then(|id| titles.get(id)) {
                event.session_name = Some(title.clone());
            }
            event
        })
        .collect()
}

fn scan_antigravity_cli_log_file(path: &Path) -> Vec<ActivityEvent> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return Vec::new(),
    };
    let source = display_path(path);
    let mut current_project: Option<String> = None;
    let mut events = Vec::new();

    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if let Some(project) = parse_antigravity_cli_project_from_log(&line) {
            current_project = Some(project);
        }

        if let Some(project) = current_project.as_deref() {
            if let Some(event) = parse_antigravity_cli_log_line(&line, &source, project) {
                events.push(event);
            }
        }
    }

    events
}

fn scan_tree_with_titles(
    root: &Path,
    parser: fn(&str, &str) -> Option<ActivityEvent>,
    titles: &HashMap<String, String>,
) -> Vec<ActivityEvent> {
    if !root.exists() {
        return Vec::new();
    }

    WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "jsonl"))
        .flat_map(|entry| scan_file_with_titles(entry.path(), parser, titles))
        .collect()
}

fn scan_file(path: &Path, parser: fn(&str, &str) -> Option<ActivityEvent>) -> Vec<ActivityEvent> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return Vec::new(),
    };
    let source = display_path(path);

    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| parser(&line, &source))
        .collect()
}

fn scan_file_with_titles(
    path: &Path,
    parser: fn(&str, &str) -> Option<ActivityEvent>,
    titles: &HashMap<String, String>,
) -> Vec<ActivityEvent> {
    scan_file(path, parser)
        .into_iter()
        .map(|mut event| {
            if let Some(title) = event
                .session_id
                .as_ref()
                .and_then(|session_id| titles.get(session_id))
            {
                event.session_name = Some(title.clone());
            }
            event
        })
        .collect()
}

fn read_codex_titles(path: &Path) -> HashMap<String, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return HashMap::new(),
    };

    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| {
            let value: Value = serde_json::from_str(&line).ok()?;
            let id = value.get("id")?.as_str()?.to_string();
            let title = value.get("thread_name")?.as_str()?.to_string();
            Some((id, title))
        })
        .collect()
}

fn read_claude_titles(root: &Path) -> HashMap<String, String> {
    if !root.exists() {
        return HashMap::new();
    }

    WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "jsonl"))
        .flat_map(|entry| read_claude_titles_from_file(entry.path()))
        .collect()
}

fn read_claude_titles_from_file(path: &Path) -> HashMap<String, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return HashMap::new(),
    };

    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| {
            let value: Value = serde_json::from_str(&line).ok()?;
            if value.get("type").and_then(Value::as_str) != Some("ai-title") {
                return None;
            }
            let id = value.get("sessionId")?.as_str()?.to_string();
            let title = value.get("aiTitle")?.as_str()?.to_string();
            Some((id, title))
        })
        .collect()
}

fn read_antigravity_cli_titles(root: &Path) -> HashMap<String, String> {
    if !root.exists() {
        return HashMap::new();
    }

    WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "pbtxt"))
        .filter_map(|entry| {
            let id = entry.path().file_stem()?.to_string_lossy().to_string();
            let title = read_antigravity_cli_title(entry.path())?;
            Some((id, title))
        })
        .collect()
}

fn read_antigravity_cli_title(path: &Path) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    content.lines().find_map(parse_antigravity_cli_title_line)
}

fn parse_antigravity_cli_title_line(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("title:")?.trim();
    let title = rest.strip_prefix('"')?.strip_suffix('"')?;
    Some(title.replace("\\\"", "\""))
}

fn parse_timestamp_value(value: &Value) -> Option<DateTime<Utc>> {
    if let Some(text) = value.as_str() {
        return DateTime::parse_from_rfc3339(text)
            .ok()
            .map(|timestamp| timestamp.with_timezone(&Utc));
    }

    if let Some(milliseconds) = value.as_i64() {
        return Utc.timestamp_millis_opt(milliseconds).single();
    }

    None
}

fn display_path(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

fn codex_session_id_from_source(source: &str) -> Option<String> {
    let file_name = Path::new(source).file_name()?.to_string_lossy();
    let without_extension = file_name.strip_suffix(".jsonl").unwrap_or(&file_name);
    without_extension
        .split('-')
        .rev()
        .take(5)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("-")
        .strip_prefix("")
        .map(ToString::to_string)
        .filter(|id| id.len() == 36 && id.chars().filter(|ch| *ch == '-').count() == 4)
}

pub fn default_home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
}

fn parse_antigravity_cli_project_from_log(line: &str) -> Option<String> {
    if let Some(rest) = line.split("project: synced active project to \"").nth(1) {
        return rest.split('"').next().map(ToString::to_string);
    }

    if let Some(rest) = line.split("project: discovered project \"").nth(1) {
        return rest.split('"').next().map(ToString::to_string);
    }

    None
}

fn parse_antigravity_cli_log_timestamp(line: &str) -> Option<DateTime<Utc>> {
    let text = line.get(1..21)?;
    let year = Local::now().year();
    let with_year = format!("{year}{text}");
    let naive = NaiveDateTime::parse_from_str(&with_year, "%Y%m%d %H:%M:%S%.6f").ok()?;
    Local
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn short_session_label(prefix: &str, id: &str) -> String {
    let short: String = id.chars().take(8).collect();
    format!("{prefix} {short}")
}
