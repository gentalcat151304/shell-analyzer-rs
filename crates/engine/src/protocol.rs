//! 线协议：4 字节大端长度 + UTF-8 JSON 载荷，一连接一请求。

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

pub const DEFAULT_PORT: u16 = 10032;
/// 帧长上限：协议载荷（最大类 dump、数万条类列表）为 MB 级，32MB 已远超所需；
/// 超限帧在读侧分配缓冲前即拒绝，防止未认证连接用 4 字节头触发大额内存分配。
pub const MAX_FRAME: usize = 32 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct Request<'a> {
    pub cmd: &'a str,
    pub pass: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<&'a str>,
}

impl<'a> Request<'a> {
    pub fn new(cmd: &'a str, pass: &'a str) -> Self {
        Self {
            cmd,
            pass,
            kind: None,
            class: None,
        }
    }

    pub fn with_kind(mut self, kind: &'a str) -> Self {
        self.kind = Some(kind);
        self
    }

    pub fn with_class(mut self, class: &'a str) -> Self {
        self.class = Some(class);
        self
    }
}

#[derive(Debug, Deserialize)]
pub struct Response {
    pub ok: bool,
    #[serde(default)]
    pub data: Option<serde_json::Value>,
    #[serde(default)]
    pub error: Option<String>,
}

pub fn read_frame(reader: &mut impl Read) -> Result<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .context("read frame length (connection closed by agent?)")?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len == 0 || len > MAX_FRAME {
        bail!("bad frame length: {len}");
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).context("read frame body")?;
    Ok(buf)
}

pub fn write_frame(writer: &mut impl Write, body: &[u8]) -> Result<()> {
    writer
        .write_all(&(body.len() as u32).to_be_bytes())
        .context("write frame length")?;
    writer.write_all(body).context("write frame body")?;
    writer.flush().context("flush frame")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn frame_roundtrip() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"{\"a\":1}").unwrap();
        let mut cursor = Cursor::new(buf);
        let frame = read_frame(&mut cursor).unwrap();
        assert_eq!(frame, b"{\"a\":1}");
    }

    #[test]
    fn request_serializes_optional_fields_only_when_set() {
        let minimal = serde_json::to_value(Request::new("ping", "pw")).unwrap();
        assert_eq!(minimal["cmd"], "ping");
        assert_eq!(minimal["pass"], "pw");
        assert!(minimal.get("kind").is_none());
        assert!(minimal.get("class").is_none());

        let full = serde_json::to_value(
            Request::new("kill", "pw")
                .with_kind("filter")
                .with_class("com.x.Y"),
        )
        .unwrap();
        assert_eq!(full["kind"], "filter");
        assert_eq!(full["class"], "com.x.Y");
    }

    #[test]
    fn read_frame_rejects_bad_length() {
        // 长度为 0 的帧必须被拒绝，避免空载荷进入解析
        let mut cursor = Cursor::new(vec![0u8, 0, 0, 0]);
        assert!(read_frame(&mut cursor).is_err());
    }

    #[test]
    fn read_frame_rejects_oversize_length_before_alloc() {
        // 超过 MAX_FRAME 的长度必须在分配载荷缓冲之前被拒绝
        let len = (MAX_FRAME + 1) as u32;
        let mut cursor = Cursor::new(len.to_be_bytes().to_vec());
        assert!(read_frame(&mut cursor).is_err());
    }
}
