//! 内嵌资源：agent.jar 与 Loader.class 随二进制分发，运行时释放到临时目录。

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub static AGENT_JAR: &[u8] = include_bytes!("../../../assets/agent.jar");
pub static LOADER_CLASS: &[u8] = include_bytes!("../../../assets/Loader.class");

pub const AGENT_JAR_NAME: &str = "shell-analyzer-agent.jar";
/// Loader 的包路径（classpath 根下的相对路径）
pub const LOADER_CLASS_NAME: &str = "com/n1ar4/loader/Loader.class";
pub const LOADER_MAIN_CLASS: &str = "com.n1ar4.loader.Loader";

/// 将内嵌 agent.jar 导出为独立文件（用于远程场景手动注入）。
/// 文件名为 agent.jar；目录不存在时创建。返回导出路径。
pub fn write_agent_jar(dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    let path = dir.join("agent.jar");
    fs::write(&path, AGENT_JAR).with_context(|| format!("write {}", path.display()))?;
    Ok(path)
}

/// 释放内嵌资源到临时工作目录并返回目录路径。
pub fn ensure_work_dir() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join("shell-analyzer-rs");
    fs::create_dir_all(&dir).context("create work dir")?;
    let loader_path = dir.join(LOADER_CLASS_NAME);
    if let Some(parent) = loader_path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    fs::write(&loader_path, LOADER_CLASS)
        .with_context(|| format!("write {}", loader_path.display()))?;
    let agent_path = dir.join(AGENT_JAR_NAME);
    fs::write(&agent_path, AGENT_JAR).with_context(|| format!("write {}", agent_path.display()))?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_jar_magic() {
        // zip/jar 魔数 PK\x03\x04
        assert_eq!(&AGENT_JAR[..4], &[0x50, 0x4b, 0x03, 0x04]);
    }

    #[test]
    fn writes_standalone_agent_jar() {
        let dir = std::env::temp_dir().join(format!("sa-extract-test-{}", std::process::id()));
        let path = write_agent_jar(&dir).expect("should write agent.jar");
        assert!(path.exists());
        assert_eq!(path.file_name().unwrap(), "agent.jar");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes, AGENT_JAR);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
