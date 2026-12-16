//! 统一输出层（human / json / jsonl / plain 四形态，约定见 README）。
//!
//! - 四形态：Human（默认）/ Json（单文档信封）/ Jsonl（流式事件）/ Plain（脚本友好）
//! - stdout 只放数据；日志/进度一律 stderr
//! - JSON 信封：{"schema","ok","data"|"error","ts"}；错误含稳定 code + hint
//! - 颜色：尊重 NO_COLOR 环境变量 + isatty 自动判定
//! - 标准退出码常量
//!
//! 用法：
//!   #[command(flatten)] global: output::Global,
//!   let mode = global.mode();
//!   成功: output::Envelope::ok("tool.cmd/v1", &data).print();
//!   失败: output::Envelope::err("tool.cmd/v1", "CODE", "msg", Some("hint")).print();
//!   流式: output::emit_jsonl(&event);

use serde::Serialize;
use std::io::{IsTerminal, Write};

// ---------- 标准退出码 ----------
pub const EXIT_OK: i32 = 0;
pub const EXIT_RUNTIME: i32 = 1;
/// clap 解析错误默认使用该退出码（本工具未显式返回，保留统一层完整接口）
#[allow(dead_code)]
pub const EXIT_USAGE: i32 = 2;
/// 需要人工干预（UAC/确认被拒等），保留统一层完整接口
#[allow(dead_code)]
pub const EXIT_INTERACTIVE: i32 = 3;

// ---------- 输出形态 ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Human,
    Json,
    Jsonl,
    Plain,
}

/// 全局输出参数（放进各工具顶层 Args，clap 全局注入）
#[derive(clap::Args, Debug, Clone, Default)]
pub struct Global {
    /// 单文档 JSON 输出（含 schema 信封）
    #[arg(long, global = true)]
    pub json: bool,
    /// 流式 JSONL 输出（每行一个 type 事件）
    #[arg(long, global = true)]
    pub jsonl: bool,
    /// 纯文本：无颜色无装饰（脚本友好）
    #[arg(long, global = true)]
    pub plain: bool,
    /// 关闭颜色（环境变量 NO_COLOR 亦生效）
    #[arg(long, global = true)]
    pub no_color: bool,
}

impl Global {
    pub fn mode(&self) -> OutputMode {
        if self.json {
            OutputMode::Json
        } else if self.jsonl {
            OutputMode::Jsonl
        } else if self.plain {
            OutputMode::Plain
        } else {
            OutputMode::Human
        }
    }

    /// 是否启用颜色：显式关闭 / NO_COLOR / 非终端 → 否
    /// （本工具输出未着色，保留统一层完整接口）
    #[allow(dead_code)]
    pub fn color(&self) -> bool {
        !self.no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal()
    }
}

// ---------- JSON 信封 ----------
#[derive(Serialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Serialize)]
pub struct Envelope<T: Serialize> {
    pub schema: &'static str,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
    pub ts: String,
}

impl<T: Serialize> Envelope<T> {
    pub fn ok(schema: &'static str, data: T) -> Self {
        Self {
            schema,
            ok: true,
            data: Some(data),
            error: None,
            ts: rfc3339_now(),
        }
    }

    pub fn err(schema: &'static str, code: &str, message: &str, hint: Option<&str>) -> Self {
        Self {
            schema,
            ok: false,
            data: None,
            error: Some(ErrorBody {
                code: code.to_string(),
                message: message.to_string(),
                hint: hint.map(|s| s.to_string()),
            }),
            ts: rfc3339_now(),
        }
    }

    /// 打到 stdout（成功信封）；失败信封请走 stderr 并返回非零退出码
    pub fn print(&self) {
        match serde_json::to_string(self) {
            Ok(line) => {
                println!("{line}");
                let _ = std::io::stdout().flush();
            }
            Err(e) => eprintln!("error: serialize envelope failed: {e}"),
        }
    }

    pub fn print_err(&self) {
        match serde_json::to_string(self) {
            Ok(line) => eprintln!("{line}"),
            Err(e) => eprintln!("error: serialize envelope failed: {e}"),
        }
    }
}

/// 流式事件（--jsonl）：调用方自行定义带 type 字段的事件结构
pub fn emit_jsonl<T: Serialize>(event: &T) {
    match serde_json::to_string(event) {
        Ok(line) => {
            println!("{line}");
            let _ = std::io::stdout().flush();
        }
        Err(e) => eprintln!("error: serialize event failed: {e}"),
    }
}

// ---------- RFC3339 时间戳（无第三方依赖） ----------
pub fn rfc3339_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Howard Hinnant civil_from_days 算法
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
