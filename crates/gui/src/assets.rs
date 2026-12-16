//! 内嵌图标资源：gpui-component 的 `IconName` 以 `icons/<name>.svg` 查找资源，
//! 这里把界面实际用到的 Lucide 图标编进二进制，避免额外分发文件。

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// (资源名, 图标内容)。名称需与 gpui-component 的 `IconName::path()` 对应。
const ICONS: &[(&str, &[u8])] = &[
    ("book-open", include_bytes!("../assets/icons/book-open.svg")),
    ("check", include_bytes!("../assets/icons/check.svg")),
    (
        "chevron-down",
        include_bytes!("../assets/icons/chevron-down.svg"),
    ),
    (
        "circle-check",
        include_bytes!("../assets/icons/circle-check.svg"),
    ),
    ("circle-x", include_bytes!("../assets/icons/circle-x.svg")),
    ("close", include_bytes!("../assets/icons/close.svg")),
    ("copy", include_bytes!("../assets/icons/copy.svg")),
    ("eye", include_bytes!("../assets/icons/eye.svg")),
    ("eye-off", include_bytes!("../assets/icons/eye-off.svg")),
    ("file", include_bytes!("../assets/icons/file.svg")),
    ("inbox", include_bytes!("../assets/icons/inbox.svg")),
    ("info", include_bytes!("../assets/icons/info.svg")),
    ("loader", include_bytes!("../assets/icons/loader.svg")),
    ("search", include_bytes!("../assets/icons/search.svg")),
    (
        "triangle-alert",
        include_bytes!("../assets/icons/triangle-alert.svg"),
    ),
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let Some(name) = path
            .strip_prefix("icons/")
            .and_then(|rest| rest.strip_suffix(".svg"))
        else {
            return Ok(None);
        };
        Ok(ICONS
            .iter()
            .find(|(icon, _)| *icon == name)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path == "icons" || path == "icons/" {
            return Ok(ICONS
                .iter()
                .map(|(name, _)| SharedString::from(format!("{name}.svg")))
                .collect());
        }
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_known_icon() {
        let bytes = Assets.load("icons/search.svg").unwrap().unwrap();
        assert!(bytes.windows(4).any(|w| w == b"<svg"));
    }

    #[test]
    fn unknown_paths_are_none() {
        assert!(Assets.load("icons/missing.svg").unwrap().is_none());
        assert!(Assets.load("fonts/mono.ttf").unwrap().is_none());
        assert!(Assets.load("../assets/icons/close.svg").unwrap().is_none());
    }

    #[test]
    fn lists_icon_dir() {
        let names = Assets.list("icons").unwrap();
        assert_eq!(names.len(), ICONS.len());
        assert!(names.iter().any(|name| name == "search.svg"));
    }
}
