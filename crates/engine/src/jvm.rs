//! 本地 JVM 发现：JDK 路径解析（显式参数 / JAVA_HOME / PATH）+ `jps -l` 进程枚举。
//! 不扫描安装目录、不探测目标进程：java 由使用者指定，需与目标 JVM 大版本一致。

use crate::proc::{output_text, run_with_timeout};
use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct JvmProcess {
    pub pid: u32,
    pub display: String,
}

fn java_bin(java_home: &Path) -> PathBuf {
    let name = if cfg!(windows) { "java.exe" } else { "java" };
    java_home.join("bin").join(name)
}

fn validate_java_home(java_home: &Path) -> Result<()> {
    let java = java_bin(java_home);
    if !java.exists() {
        bail!("not a JDK home ({} not found)", java.display());
    }
    Ok(())
}

/// 解析 JDK 路径：显式参数 > JAVA_HOME > PATH 上的 java。
/// 不做安装目录扫描与目标进程探测，找不到即报错，由使用者指定。
pub fn resolve_java_home(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        let p = p.to_path_buf();
        validate_java_home(&p).with_context(|| format!("invalid --jdk {}", p.display()))?;
        return Ok(p);
    }
    if let Some(home) = std::env::var_os("JAVA_HOME") {
        let p = PathBuf::from(home);
        if validate_java_home(&p).is_ok() {
            return Ok(p);
        }
    }
    if let Some(p) = java_from_path() {
        // <...>/bin/java.exe -> home 为其祖父目录
        if let Some(home) = p.parent().and_then(|bin| bin.parent()) {
            return Ok(home.to_path_buf());
        }
    }
    bail!(
        "no JDK found: pass --jdk <path>, or set JAVA_HOME, or put java on PATH; \
         the JDK major version must match the target JVM"
    )
}

fn java_from_path() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) { "java.exe" } else { "java" };
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(exe);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// 枚举本机 JVM 进程：优先 `jps -l`，失败或为空时回退 `jcmd -l`
/// （部分厂商发行版禁用 perfdata 导致 jps 列不出进程，jcmd 走 attach 通道不受影响）。
pub fn list_java_processes(java_home: &Path) -> Result<Vec<JvmProcess>> {
    if let Ok(procs) = list_via_jps(java_home) {
        if !procs.is_empty() {
            return Ok(procs);
        }
    }
    list_via_jcmd(java_home)
}

fn list_via_jps(java_home: &Path) -> Result<Vec<JvmProcess>> {
    let jps_name = if cfg!(windows) { "jps.exe" } else { "jps" };
    let jps = java_home.join("bin").join(jps_name);
    if !jps.exists() {
        bail!("jps not found at {}", jps.display());
    }
    let out = run_with_timeout(&jps, &["-l"], Duration::from_secs(15)).context("run jps -l")?;
    if !out.status.success() {
        bail!("jps -l failed: {}", output_text(&out));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_pid_lines(&text))
}

fn list_via_jcmd(java_home: &Path) -> Result<Vec<JvmProcess>> {
    let name = if cfg!(windows) { "jcmd.exe" } else { "jcmd" };
    let jcmd = java_home.join("bin").join(name);
    if !jcmd.exists() {
        bail!("neither jps nor jcmd found in {}", java_home.display());
    }
    let out = run_with_timeout(&jcmd, &["-l"], Duration::from_secs(20)).context("run jcmd -l")?;
    if !out.status.success() {
        bail!("jcmd -l failed: {}", output_text(&out));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let procs = parse_pid_lines(&text);
    if procs.is_empty() {
        bail!("no JVM processes found (jps/jcmd both empty)");
    }
    Ok(procs)
}

/// 解析 "pid main-class" 形式的行（jps -l 与 jcmd -l 输出同构）
fn parse_pid_lines(text: &str) -> Vec<JvmProcess> {
    let mut procs = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        let Ok(pid) = parts.next().unwrap_or("").parse::<u32>() else {
            continue;
        };
        let display = parts.next().unwrap_or("").trim().to_string();
        let display = if display.is_empty() {
            "(unknown)".to_string()
        } else {
            display
        };
        procs.push(JvmProcess { pid, display });
    }
    procs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pid_lines_and_skips_garbage() {
        let text = "1234 org.example.Main\n\
                    not-a-line\n\
                    \n\
                    5678   com.demo.App extra args\n\
                    90\n";
        let procs = parse_pid_lines(text);
        assert_eq!(procs.len(), 3);
        assert_eq!(procs[0].pid, 1234);
        assert_eq!(procs[0].display, "org.example.Main");
        assert_eq!(procs[1].pid, 5678);
        assert_eq!(procs[1].display, "com.demo.App extra args");
        assert_eq!(procs[2].pid, 90);
        assert_eq!(procs[2].display, "(unknown)");
    }

    #[test]
    fn rejects_non_java_home() {
        let dir = std::env::temp_dir().join("sa-jdk-test-not-a-jdk");
        std::fs::create_dir_all(&dir).ok();
        assert!(validate_java_home(&dir).is_err());
    }
}
