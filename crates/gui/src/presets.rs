//! 筛选预设：类名筛选表达式（正则/包含两种模式），可保存为配置文件。
//! 加载顺序：exe 同目录 → 用户配置目录；都不存在时使用内置默认预设。
//! 保存时优先写 exe 同目录（便携），写不进去（如 Program Files）则回退用户配置目录。

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SCHEMA: &str = "shell-analyzer.filter-presets/v1";

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct FilterPreset {
    /// 菜单里显示的名字（新增时默认取表达式本身）
    pub name: String,
    /// 表达式：正则模式按（默认忽略大小写的）正则匹配，包含模式按小写子串匹配
    pub pattern: String,
    pub regex: bool,
}

#[derive(Serialize, Deserialize)]
struct PresetFile {
    schema: String,
    presets: Vec<FilterPreset>,
}

/// 预设集合与其来源文件
pub struct PresetStore {
    pub presets: Vec<FilterPreset>,
    pub path: PathBuf,
}

/// 内置默认预设（仅当没有任何配置文件时使用）
pub fn default_presets() -> Vec<FilterPreset> {
    vec![
        FilterPreset {
            name: "常见内存马关键字".into(),
            pattern: "memshell|mem_filter|backdoor|behinder|godzilla".into(),
            regex: true,
        },
        FilterPreset {
            name: "JSP 定义的类".into(),
            pattern: "^org\\.apache\\.jsp".into(),
            regex: true,
        },
        FilterPreset {
            name: "Filter 实现类".into(),
            pattern: "Filter$".into(),
            regex: true,
        },
        FilterPreset {
            name: "Tomcat 内部类".into(),
            pattern: "^org\\.apache\\.(tomcat|catalina|coyote)".into(),
            regex: true,
        },
    ]
}

fn exe_dir_file() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    Some(dir.join("shell-analyzer-gui.presets.json"))
}

fn user_config_file() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|base| {
            PathBuf::from(base)
                .join("shell-analyzer-rs")
                .join("filter-presets.json")
        })
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("shell-analyzer-rs").join("filter-presets.json"))
    }
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(path) = exe_dir_file() {
        paths.push(path);
    }
    if let Some(path) = user_config_file() {
        paths.push(path);
    }
    paths
}

/// 加载预设：第一个可读且合法的文件生效；否则返回内置默认（保存目标指向用户目录）
pub fn load() -> PresetStore {
    for path in candidate_paths() {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(file) = serde_json::from_str::<PresetFile>(&text) {
            return PresetStore {
                presets: file.presets,
                path,
            };
        }
    }
    let path = user_config_file().unwrap_or_else(|| PathBuf::from("filter-presets.json"));
    PresetStore {
        presets: default_presets(),
        path,
    }
}

/// 保存预设：优先原路径，其次 exe 同目录，最后用户配置目录；返回实际写入路径
pub fn save(store: &PresetStore) -> Result<PathBuf> {
    let mut targets = vec![store.path.clone()];
    targets.extend(candidate_paths());
    let mut seen = std::collections::HashSet::new();
    targets.retain(|path| seen.insert(path.clone()));

    let file = PresetFile {
        schema: SCHEMA.to_string(),
        presets: store.presets.clone(),
    };
    let text = serde_json::to_string_pretty(&file).context("serialize presets")?;

    let mut last_error = None;
    for path in targets {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match std::fs::write(&path, &text) {
            Ok(()) => return Ok(path),
            Err(err) => last_error = Some(err),
        }
    }
    match last_error {
        Some(err) => bail!("写入预设文件失败: {err}"),
        None => bail!("没有可写的预设文件位置"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_presets_are_valid_regex() {
        for preset in default_presets() {
            assert!(!preset.pattern.is_empty());
            if preset.regex {
                regex::Regex::new(&preset.pattern).expect("default preset compiles");
            }
        }
    }

    #[test]
    fn preset_file_roundtrip() {
        let presets = vec![FilterPreset {
            name: "demo".into(),
            pattern: "Filter$".into(),
            regex: true,
        }];
        let file = PresetFile {
            schema: SCHEMA.into(),
            presets: presets.clone(),
        };
        let text = serde_json::to_string_pretty(&file).unwrap();
        let parsed: PresetFile = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.schema, SCHEMA);
        assert_eq!(parsed.presets, presets);
    }

    #[test]
    fn save_writes_readable_file() {
        // 用临时目录验证 save 的写盘与回读
        let dir = std::env::temp_dir().join("shell-analyzer-rs-presets-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("filter-presets.json");
        let store = PresetStore {
            presets: default_presets(),
            path: path.clone(),
        };
        let written = save(&store).unwrap();
        assert_eq!(written, path);
        let text = std::fs::read_to_string(&path).unwrap();
        let parsed: PresetFile = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.presets.len(), default_presets().len());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
