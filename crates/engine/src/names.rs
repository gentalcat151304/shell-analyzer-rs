//! 类名 → 文件名工具：dump 落盘文件名来自用户输入的类名，
//! 末段之外的路径成分虽已剥掉，末段本身仍可能含路径分隔符等非法字符，需过滤。

/// 取类名最后一个 `.` 之后的末段，并把文件系统非法字符（路径分隔符、Windows
/// 保留字符、控制符）替换为 `_`；结果为空时回退 `class`。
/// Windows 保留设备名（CON/NUL/COM1 等，不分大小写）会加 `_` 前缀——
/// dump 文件名来自攻击者可控的类名，直接写 `CON.class` 会命中设备而非落盘。
/// 例：`com.x.Foo$Bar` -> `Foo$Bar`，`../../evil` -> `_evil`，`...` -> `class`，
/// `com.x.CON` -> `_CON`。
pub fn class_file_stem(class: &str) -> String {
    let simple = class.rsplit('.').next().unwrap_or(class);
    let mut out = String::with_capacity(simple.len());
    for c in simple.chars() {
        let keep = c.is_ascii_alphanumeric()
            || matches!(c, '_' | '$' | '-' | ' ')
            || (!c.is_ascii() && !c.is_control());
        out.push(if keep { c } else { '_' });
    }
    if out.is_empty() {
        return "class".to_string();
    }
    if WINDOWS_RESERVED_DEVICES.contains(&out.to_ascii_lowercase().as_str()) {
        return format!("_{out}");
    }
    out
}

/// Windows 保留设备名（小写），作为文件主名时会指向设备
const WINDOWS_RESERVED_DEVICES: [&str; 24] = [
    "con", "prn", "aux", "nul", "com0", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
    "com8", "com9", "lpt0", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_last_segment_and_keeps_inner_class_markers() {
        assert_eq!(class_file_stem("com.example.MemShell"), "MemShell");
        assert_eq!(class_file_stem("MemShell$1"), "MemShell$1");
        assert_eq!(class_file_stem("com.x.过滤器"), "过滤器");
    }

    #[test]
    fn neutralizes_path_segments_and_illegal_chars() {
        assert_eq!(class_file_stem("../../evil"), "_evil");
        assert_eq!(class_file_stem("..\\..\\x"), "_x");
        assert_eq!(class_file_stem("com.x.a:b*c"), "a_b_c");
    }

    #[test]
    fn falls_back_when_empty() {
        assert_eq!(class_file_stem(""), "class");
        assert_eq!(class_file_stem("..."), "class");
        assert_eq!(class_file_stem("///"), "___");
    }

    #[test]
    fn prefixes_windows_reserved_device_names_case_insensitively() {
        assert_eq!(class_file_stem("com.x.CON"), "_CON");
        assert_eq!(class_file_stem("com.x.nul"), "_nul");
        assert_eq!(class_file_stem("com.x.Com1"), "_Com1");
        assert_eq!(class_file_stem("com.x.LPT9"), "_LPT9");
        // 非保留名不受影响
        assert_eq!(class_file_stem("com.x.Consola"), "Consola");
        assert_eq!(class_file_stem("com.x.NullObject"), "NullObject");
    }
}
