//! 本地注入：以指定 JDK 的 java 启动内嵌 Loader，attach 并 loadAgent。
//! JDK 8 / 9+ 的 attach API 差异由 Loader 在 agent.jar 内自适配，客户端不拼 tools.jar。

use crate::assets::{ensure_work_dir, AGENT_JAR_NAME, LOADER_MAIN_CLASS};
use crate::jvm::resolve_java_home;
use crate::proc::{output_text, run_with_timeout_stdin};
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 注入本地 JVM。
/// JDK 由调用方指定：显式参数 > JAVA_HOME > PATH，需与目标 JVM 大版本一致
/// （跨大版本 attach 协议不兼容）。
/// `listen` 为 agent 监听地址：None 或 127.0.0.1 时只监听回环（默认），
/// 显式指定其它地址（如 0.0.0.0）时才放开给外部连接。
/// 返回实际使用的 JDK home，供调用方记录。
pub fn inject(
    java_home: Option<&Path>,
    pid: u32,
    port: u16,
    password: &str,
    listen: Option<&str>,
) -> Result<PathBuf> {
    let work_dir = ensure_work_dir().context("prepare agent work dir")?;
    let agent_path = work_dir.join(AGENT_JAR_NAME);

    let resolved: PathBuf = match java_home {
        Some(explicit) => explicit.to_path_buf(),
        None => resolve_java_home(None)?,
    };

    let cp = work_dir.to_string_lossy().to_string();

    let agent_args = match listen
        .map(str::trim)
        .filter(|host| !host.is_empty() && *host != "127.0.0.1")
    {
        Some(host) => format!("{host}|{port}|{password}"),
        None => format!("{port}|{password}"),
    };
    let java = resolved
        .join("bin")
        .join(if cfg!(windows) { "java.exe" } else { "java" });
    // agent 参数（含密码）经 stdin 传给 Loader，命令行以 "-" 占位，避免明文进进程命令行
    let out = run_with_timeout_stdin(
        &java,
        &[
            "-cp",
            &cp,
            LOADER_MAIN_CLASS,
            &pid.to_string(),
            &agent_path.to_string_lossy(),
            "-",
        ],
        agent_args.as_bytes(),
        Duration::from_secs(60),
    )
    .with_context(|| format!("run loader ({})", resolved.display()))?;

    let text = output_text(&out);
    if text.contains("LOAD_OK") {
        return Ok(resolved);
    }
    if let Some(idx) = text.find("LOAD_ERR") {
        let reason = text[idx + "LOAD_ERR".len()..].trim();
        bail!("inject failed: {reason}");
    }
    bail!("inject failed (exit={:?}): {}", out.status.code(), text)
}
