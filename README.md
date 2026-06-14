# AI Time Tray

AI Time Tray 是一个 Windows 系统托盘小工具，用本地日志统计 AI 编程助手的使用时长。

它当前支持：

- Codex Desktop
- Claude Code CLI
- Anti-Gravity CLI

## 功能

- 按天统计总使用时长。
- 分别展示 Codex、Claude Code、Anti-Gravity CLI 的使用时长。
- 支持按项目目录或会话名称分组统计。
- 明细记录会显示使用的软件、项目、会话、开始时间、结束时间和持续时间。
- 关闭窗口后继续在系统托盘运行。
- 每 60 秒自动扫描一次本地日志。
- 原生 WebView2 窗口，不需要打开外部浏览器。

## 隐私

本工具只读取本机日志来推算活动时间、项目路径、会话名称和工具来源。数据保存在本地，不会上传到服务器。

建议在公开 issue 或截图前检查页面中的项目路径和会话名称，避免泄露私人目录名或项目名。

## 运行要求

- Windows 10 或 Windows 11
- Microsoft Edge WebView2 Runtime
- Rust 工具链，用于从源码构建

大多数 Windows 机器已经预装 WebView2 Runtime。如果窗口无法打开，可以从 Microsoft 官方渠道安装 WebView2 Runtime。

## 从源码运行

```powershell
cargo run
```

## 构建发布版

```powershell
cargo build --release
```

构建完成后，程序位于：

```text
target\release\ai-time-tray.exe
```

如果要发给别人使用，建议把 release 构建出来的 exe 重命名为 `AI时间统计.exe`，并通过 GitHub Releases 发布，而不是把 `dist` 或 `target` 目录提交到源码仓库。

## 日志来源

程序会扫描以下本地目录：

- `%USERPROFILE%\.codex`
- `%USERPROFILE%\.claude`
- `%USERPROFILE%\.gemini\antigravity-cli`

统计逻辑基于日志文件里的事件时间和活动间隔推算，因此它适合统计“工具实际产生会话活动”的时间，而不是单纯统计程序是否打开。

## 开发

运行测试：

```powershell
cargo test
```

代码结构：

- `src/main.rs`：程序入口
- `src/tray.rs`：托盘、原生窗口和前端页面
- `src/parser.rs`：日志扫描与使用记录解析
- `assets/app.ico`：应用图标
- `build.rs`：Windows exe 图标资源嵌入

## License

MIT
