//! 反编译调度：调用外部 vineflower/quiltflower jar（同为 Java 实现，与原版一致）。

use crate::proc::{output_text, run_with_timeout};
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 定位反编译器：显式参数 > 环境变量 SA_DECOMPILER > 二进制同目录下的 vineflower/quiltflower jar。
pub fn find_decompiler(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        if p.exists() {
            return Ok(p.to_path_buf());
        }
        bail!("decompiler not found: {}", p.display());
    }
    if let Some(env_path) = std::env::var_os("SA_DECOMPILER") {
        let p = PathBuf::from(env_path);
        if p.exists() {
            return Ok(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if let Ok(entries) = std::fs::read_dir(dir) {
                let mut jars: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().to_lowercase())
                            .unwrap_or_default();
                        p.extension().map(|e| e == "jar").unwrap_or(false)
                            && (name.starts_with("vineflower") || name.starts_with("quiltflower"))
                    })
                    .collect();
                jars.sort();
                if let Some(jar) = jars.into_iter().next() {
                    return Ok(jar);
                }
            }
        }
    }
    bail!(
        "no decompiler jar found\n\
         hint: put vineflower-*.jar beside the executable, set SA_DECOMPILER, or pass --decompiler\n\
         hint: download from https://repo1.maven.org/maven2/org/vineflower/vineflower/"
    )
}

/// 反编译单个 .class 文件，返回生成的 .java 路径。
pub fn decompile(
    java_home: &Path,
    decompiler_jar: &Path,
    input: &Path,
    out_dir: &Path,
) -> Result<PathBuf> {
    if !input.exists() {
        bail!("input not found: {}", input.display());
    }
    std::fs::create_dir_all(out_dir).context("create out dir")?;

    let java = java_home
        .join("bin")
        .join(if cfg!(windows) { "java.exe" } else { "java" });
    let out_str = out_dir.to_string_lossy().to_string();
    let in_str = input.to_string_lossy().to_string();
    let jar_str = decompiler_jar.to_string_lossy().to_string();
    let out = run_with_timeout(
        &java,
        &["-jar", &jar_str, "--silent", &in_str, &out_str],
        Duration::from_secs(180),
    )
    .context("run decompiler")?;
    if !out.status.success() {
        bail!("decompiler failed: {}", output_text(&out));
    }

    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    match pick_java_file(out_dir, &stem) {
        Some(path) => Ok(path),
        None => bail!("decompiler produced no .java in {}", out_dir.display()),
    }
}

/// 在输出目录中挑选与输入类最匹配的 .java（优先同名/内部类）
fn pick_java_file(out_dir: &Path, stem: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(out_dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "java").unwrap_or(false))
        .collect();
    candidates.sort_by_key(|p| {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let matched =
            name.split('$').next() == Some(stem) || name.trim_end_matches(".java") == stem;
        std::cmp::Reverse(matched)
    });
    candidates.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_matching_class_file() {
        let dir = std::env::temp_dir().join(format!("sa-decompile-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Other.java"), "class Other {}").unwrap();
        std::fs::write(dir.join("MemShell$1.java"), "class Inner {}").unwrap();
        std::fs::write(dir.join("notes.txt"), "not java").unwrap();

        let picked = pick_java_file(&dir, "MemShell").expect("should pick a java file");
        assert_eq!(picked.file_name().unwrap(), "MemShell$1.java");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn returns_none_for_empty_dir() {
        let dir = std::env::temp_dir().join(format!("sa-decompile-empty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(pick_java_file(&dir, "Any").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
