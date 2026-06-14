use crate::auto_rescan::{ScanState, SharedScanState};
use crate::reports::build_summary_with_scan_time;
use chrono::Utc;
use std::thread;
use tiny_http::{Header, Response, Server};

pub type SharedIntervals = SharedScanState;

pub fn start_dashboard_server(state: SharedScanState, port: u16) -> String {
    let address = format!("127.0.0.1:{port}");
    let url = format!("http://{address}/");

    thread::spawn(move || {
        let server = match Server::http(&address) {
            Ok(server) => server,
            Err(error) => {
                eprintln!("dashboard server failed: {error}");
                return;
            }
        };

        for request in server.incoming_requests() {
            let path = request.url().to_string();
            let response = if path.starts_with("/api/summary") {
                let state = state
                    .lock()
                    .map(|guard| guard.clone())
                    .unwrap_or_else(|_| ScanState {
                        intervals: Vec::new(),
                        last_scanned_at: Utc::now(),
                    });
                let summary = build_summary_with_scan_time(
                    &state.intervals,
                    Utc::now(),
                    state.last_scanned_at,
                );
                let body =
                    serde_json::to_string_pretty(&summary).unwrap_or_else(|_| "{}".to_string());
                Response::from_string(body).with_header(json_header())
            } else {
                Response::from_string(dashboard_html()).with_header(html_header())
            };

            let _ = request.respond(response);
        }
    });

    url
}

fn html_header() -> Header {
    Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap()
}

fn json_header() -> Header {
    Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    )
    .unwrap()
}

pub fn dashboard_html() -> String {
    r#"<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>AI &#26102;&#38388;&#32479;&#35745;</title>
  <style>
    :root { color-scheme: light; --ink: #172033; --muted: #667085; --line: #e3e8ef; --panel: #ffffff; --page: #f3f5f8; --blue: #2454d6; --green: #14835f; --amber: #a05a00; }
    * { box-sizing: border-box; }
    body { margin: 0; font-family: "Segoe UI", "Microsoft YaHei", Arial, sans-serif; background: var(--page); color: var(--ink); }
    .app-shell { min-height: 100vh; padding: 24px; }
    main { max-width: 1160px; margin: 0 auto; }
    .topbar { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 18px; }
    h1 { font-size: 25px; line-height: 1.2; margin: 0; font-weight: 720; }
    .status-pill { display: inline-flex; align-items: center; min-height: 30px; padding: 0 10px; border: 1px solid #cdd8ee; border-radius: 999px; background: #f8fbff; color: #34476a; font-size: 13px; white-space: nowrap; }
    .metric-strip { display: grid; grid-template-columns: 1.25fr repeat(3, 1fr); gap: 12px; }
    .summary-card { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 16px; min-width: 0; box-shadow: 0 10px 24px rgba(24, 34, 51, 0.05); }
    .summary-card.total { border-top: 3px solid var(--blue); }
    .summary-card.codex { border-top: 3px solid var(--green); }
    .summary-card.claude { border-top: 3px solid var(--amber); }
    .summary-card.ag { border-top: 3px solid #6b7280; }
    .label { color: var(--muted); font-size: 13px; }
    .value { font-size: 29px; font-weight: 720; margin-top: 7px; white-space: nowrap; }
    .records-panel { margin-top: 18px; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; box-shadow: 0 10px 24px rgba(24, 34, 51, 0.05); overflow: hidden; }
    .toolbar { display: flex; align-items: center; gap: 8px; padding: 14px 16px; border-bottom: 1px solid var(--line); }
    .toolbar-title { color: var(--muted); font-size: 13px; font-weight: 600; }
    .mode-button { border: 1px solid #cbd3df; background: #fff; color: #1c2430; padding: 7px 12px; border-radius: 6px; cursor: pointer; font-weight: 600; }
    .mode-button.active { background: var(--blue); border-color: var(--blue); color: #fff; }
    .scan-time { margin-left: auto; }
    h2 { font-size: 18px; margin: 0; padding: 16px 16px 0; }
    table { width: 100%; border-collapse: collapse; margin-top: 8px; background: white; }
    th, td { padding: 11px 16px; border-bottom: 1px solid #edf0f4; text-align: left; }
    th { color: var(--muted); font-size: 13px; font-weight: 650; background: #fafbfc; }
    td { font-size: 14px; }
    tr:hover td { background: #f8fafc; }
    @media (max-width: 860px) { .metric-strip { grid-template-columns: repeat(2, minmax(0, 1fr)); } .app-shell { padding: 18px; } }
    @media (max-width: 620px) { .metric-strip { grid-template-columns: 1fr; } .toolbar { flex-wrap: wrap; } .scan-time { margin-left: 0; width: 100%; } }
  </style>
</head>
<body>
  <div class="app-shell">
    <main>
      <header class="topbar">
        <h1>AI &#26102;&#38388;&#32479;&#35745;</h1>
        <span class="status-pill">&#25176;&#30424;&#36816;&#34892;&#20013;</span>
      </header>
      <section class="metric-strip">
        <div class="summary-card total"><div class="label">&#20170;&#26085;&#24635;&#35745;</div><div id="total" class="value">--</div></div>
        <div class="summary-card codex"><div class="label">Codex</div><div id="codex" class="value">--</div></div>
        <div class="summary-card claude"><div class="label">Claude Code</div><div id="claude" class="value">--</div></div>
        <div class="summary-card ag"><div class="label">Anti-Gravity CLI</div><div id="antigravity" class="value">--</div></div>
      </section>
      <section class="records-panel">
        <div class="toolbar">
          <span class="toolbar-title">&#32479;&#35745;&#26041;&#24335;</span>
          <button class="mode-button active" data-mode="project">&#39033;&#30446;&#30446;&#24405;</button>
          <button class="mode-button" data-mode="session">&#20250;&#35805;&#21517;&#31216;</button>
          <span id="last-scan" class="scan-time status-pill">--</span>
        </div>
        <h2 id="table-title">&#20170;&#26085;&#39033;&#30446;</h2>
        <table>
          <thead><tr><th>&#36719;&#20214;</th><th id="label-heading">&#39033;&#30446;</th><th>&#26102;&#38388;</th></tr></thead>
          <tbody id="records"></tbody>
        </table>
      </section>
    </main>
  </div>
  <script>
    let currentMode = 'project';
    let latestData = null;
    const fmt = (seconds) => {
      const minutes = Math.round(seconds / 60);
      const h = Math.floor(minutes / 60);
      const m = minutes % 60;
      return h ? `${h}\u5c0f\u65f6${m}\u5206` : `${m}\u5206`;
    };
    const fmtScanTime = (value) => {
      if (!value) return '--';
      const date = new Date(value);
      if (Number.isNaN(date.getTime())) return '--';
      return `\u6700\u540e\u626b\u63cf ${date.toLocaleTimeString()}`;
    };
    function renderRows() {
      if (!latestData) return;
      const rowsData = currentMode === 'session'
        ? (latestData.today_session_rows || [])
        : (latestData.today_project_rows || []);
      document.getElementById('table-title').textContent = currentMode === 'session' ? '\u4eca\u65e5\u4f1a\u8bdd' : '\u4eca\u65e5\u9879\u76ee';
      document.getElementById('label-heading').textContent = currentMode === 'session' ? '\u4f1a\u8bdd' : '\u9879\u76ee';
      const rows = rowsData
        .sort((a, b) => b.seconds - a.seconds)
        .map((row) => `<tr><td>${row.tool}</td><td>${row.label}</td><td>${fmt(row.seconds)}</td></tr>`)
        .join('');
      document.getElementById('records').innerHTML = rows || '<tr><td colspan="3">\u4eca\u5929\u8fd8\u6ca1\u6709\u65e5\u5fd7\u6d3b\u52a8</td></tr>';
    }
    async function load() {
      const data = await fetch('/api/summary').then(r => r.json());
      latestData = data;
      document.getElementById('total').textContent = fmt(data.today_total_seconds || 0);
      document.getElementById('codex').textContent = fmt((data.today_by_tool || {})['Codex'] || 0);
      document.getElementById('claude').textContent = fmt((data.today_by_tool || {})['Claude Code'] || 0);
      document.getElementById('antigravity').textContent = fmt((data.today_by_tool || {})['Anti-Gravity CLI'] || 0);
      document.getElementById('last-scan').textContent = fmtScanTime(data.last_scanned_at);
      renderRows();
    }
    document.querySelectorAll('.mode-button').forEach((button) => {
      button.addEventListener('click', () => {
        currentMode = button.dataset.mode;
        document.querySelectorAll('.mode-button').forEach((item) => item.classList.toggle('active', item === button));
        renderRows();
      });
    });
    load();
    setInterval(load, 30000);
  </script>
</body>
</html>"#
        .to_string()
}
