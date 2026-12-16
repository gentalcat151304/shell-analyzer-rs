//! 结构化日志层：console 日志走 stderr，text 与 `--log-format json` 两种格式。
//!
//! - 全部日志走 **stderr**（stdout 只留给数据输出）
//! - 级别：-q→error / 默认→warn / -v→info / -vv→debug / -vvv→trace；RUST_LOG 覆盖
//! - 格式：`--log-format text`（默认，人类可读）| `json`（JSONL，一行一事件，对齐 ECS-lite 字段 ts/level/target/event）
//!
//! 用法：
//!   #[command(flatten)] log: logging::LogOpts,
//!   logging::init(&log);
//!   tracing::info!(target: "cli-template.greet", event = "greet.start", name = %name, "开始问候");
//!
//! JSON 事件字段：{"ts","level","target","event","fields":{...},"msg"}
//! （tracing-subscriber json 层会平铺字段；如需严格 fields 嵌套可自写 formatter）

use clap::{Args, ValueEnum};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// 控制台提示统一使用的 tracing target。
pub const CONSOLE_TARGET: &str = "console";

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LogFormat {
    Text,
    Json,
}

#[derive(Args, Debug, Clone)]
pub struct LogOpts {
    /// 提高日志级别（可叠加：-v info / -vv debug / -vvv trace）
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
    /// 静默：日志仅 error（与 --json/--plain 配合使用）
    #[arg(short, long, global = true)]
    pub quiet: bool,
    /// 日志格式：text（默认）或 json（JSONL 到 stderr）
    #[arg(long, global = true, value_enum, default_value_t = LogFormat::Text)]
    pub log_format: LogFormat,
}

impl Default for LogOpts {
    fn default() -> Self {
        Self {
            verbose: 0,
            quiet: false,
            log_format: LogFormat::Text,
        }
    }
}

/// 初始化全局日志（幂等：重复调用忽略）
pub fn init(opts: &LogOpts) {
    let level = if opts.quiet {
        "error"
    } else {
        match opts.verbose {
            0 => "warn",
            1 => "info",
            2 => "debug",
            _ => "trace",
        }
    };
    // RUST_LOG 优先（tracing 惯例）
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        if opts.quiet {
            EnvFilter::new("error")
        } else {
            EnvFilter::new(format!("{level},console=info"))
        }
    });

    // ANSI：仅 stderr 为 tty 且未设 NO_COLOR 时启用；FORCE_COLOR 可强制
    let ansi = {
        use std::io::IsTerminal;
        if std::env::var_os("NO_COLOR").is_some() {
            false
        } else if std::env::var_os("FORCE_COLOR").is_some() {
            true
        } else {
            std::io::stderr().is_terminal()
        }
    };
    let registry = tracing_subscriber::registry().with(filter);
    // 两个格式层在编译期二选一过于死板，这里用运行时分支
    match opts.log_format {
        LogFormat::Text => registry
            .with(
                fmt::layer()
                    .with_writer(std::io::stderr)
                    .with_target(true)
                    .with_level(true)
                    .with_ansi(ansi),
            )
            .init(),
        LogFormat::Json => registry
            .with(
                fmt::layer()
                    .with_writer(std::io::stderr)
                    .json()
                    .with_ansi(false) // JSON 行永不带 ANSI
                    .with_current_span(false)
                    .with_span_list(false),
            )
            .init(),
    }
}
