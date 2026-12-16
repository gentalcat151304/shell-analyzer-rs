//! agent 客户端：连接、请求、类型化结果。

use crate::protocol::{read_frame, write_frame, Request, Response};
use anyhow::{bail, Context, Result};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// agent 目标（本地注入后即 127.0.0.1:port）
#[derive(Debug, Clone)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub password: String,
}

impl Target {
    pub fn new(host: impl Into<String>, port: u16, password: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            port,
            password: password.into(),
        }
    }
}

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const IO_TIMEOUT: Duration = Duration::from_secs(300);

pub fn call(target: &Target, req: &Request) -> Result<Response> {
    let addr = format!("{}:{}", target.host, target.port);
    let sock_addr = addr
        .to_socket_addrs()
        .with_context(|| format!("resolve agent addr {addr}"))?
        .next()
        .with_context(|| format!("resolve agent addr {addr}"))?;
    let mut stream = TcpStream::connect_timeout(&sock_addr, CONNECT_TIMEOUT)
        .with_context(|| format!("connect agent at {addr}"))?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .context("set read timeout")?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .context("set write timeout")?;
    let body = serde_json::to_vec(req).context("encode request")?;
    write_frame(&mut stream, &body)?;
    let resp_bytes = read_frame(&mut stream)?;
    let resp: Response = serde_json::from_slice(&resp_bytes).context("decode response")?;
    if !resp.ok {
        bail!(
            "agent error: {}",
            resp.error.as_deref().unwrap_or("unknown")
        );
    }
    Ok(resp)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PingInfo {
    pub version: String,
    #[serde(rename = "classesLoaded")]
    pub classes_loaded: u64,
}

#[derive(Debug, Deserialize)]
pub struct ListInfo {
    pub classes: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct DumpInfo {
    pub class: String,
    pub size: u64,
    pub bytes: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct KillInfo {
    pub class: String,
    pub kind: String,
    pub instances: u64,
}

pub fn ping(target: &Target) -> Result<PingInfo> {
    let resp = call(target, &Request::new("ping", &target.password))?;
    let info: PingInfo = serde_json::from_value(resp.data.unwrap_or_default())?;
    Ok(info)
}

/// kind 取值与 agent 端一致：all / filters / servlets / listeners / valves / transformers
pub fn list(target: &Target, kind: &str) -> Result<ListInfo> {
    let req = Request::new("list", &target.password).with_kind(kind);
    let resp = call(target, &req)?;
    let info: ListInfo = serde_json::from_value(resp.data.unwrap_or_default())?;
    Ok(info)
}

pub fn dump(target: &Target, class: &str) -> Result<DumpInfo> {
    let req = Request::new("dump", &target.password).with_class(class);
    let resp = call(target, &req)?;
    let info: DumpInfo = serde_json::from_value(resp.data.unwrap_or_default())?;
    Ok(info)
}

/// kind 取值与 agent 端一致：filter / servlet / listener / valve / transformer
pub fn kill(target: &Target, kind: &str, class: &str) -> Result<KillInfo> {
    let req = Request::new("kill", &target.password)
        .with_kind(kind)
        .with_class(class);
    let resp = call(target, &req)?;
    let info: KillInfo = serde_json::from_value(resp.data.unwrap_or_default())?;
    Ok(info)
}

pub fn shutdown(target: &Target) -> Result<()> {
    call(target, &Request::new("shutdown", &target.password))?;
    Ok(())
}

pub fn dump_bytes(info: &DumpInfo) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(&info.bytes)
        .context("decode base64 bytecode")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read as _, Write as _};

    /// 起一次性假 agent（127.0.0.1 随机端口）：读一帧请求后回一帧预置响应，返回监听端口
    fn fake_agent(response: &[u8]) -> u16 {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let response = response.to_vec();
        std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut len_buf = [0u8; 4];
            sock.read_exact(&mut len_buf).unwrap();
            let len = u32::from_be_bytes(len_buf) as usize;
            let mut body = vec![0u8; len];
            sock.read_exact(&mut body).unwrap();
            // 请求应为合法 JSON（至少含 cmd 字段），否则回错误帧也不影响断言
            assert!(serde_json::from_slice::<serde_json::Value>(&body).is_ok());
            let mut out = Vec::with_capacity(4 + response.len());
            out.extend_from_slice(&(response.len() as u32).to_be_bytes());
            out.extend_from_slice(&response);
            sock.write_all(&out).unwrap();
        });
        port
    }

    fn target(port: u16) -> Target {
        Target::new("127.0.0.1", port, "pw")
    }

    #[test]
    fn ping_decodes_typed_info() {
        let port = fake_agent(br#"{"ok":true,"data":{"version":"0.3","classesLoaded":891}}"#);
        let info = ping(&target(port)).unwrap();
        assert_eq!(info.version, "0.3");
        assert_eq!(info.classes_loaded, 891);
    }

    #[test]
    fn agent_error_surfaces_message() {
        let port = fake_agent(br#"{"ok":false,"error":"bad password"}"#);
        let err = ping(&target(port)).unwrap_err().to_string();
        assert!(err.contains("bad password"), "{err}");
    }

    #[test]
    fn dump_roundtrip_decodes_bytes() {
        let port =
            fake_agent(br#"{"ok":true,"data":{"class":"com.x.A","size":4,"bytes":"AAECAw=="}}"#);
        let info = dump(&target(port), "com.x.A").unwrap();
        assert_eq!(info.size, 4);
        assert_eq!(dump_bytes(&info).unwrap(), vec![0u8, 1, 2, 3]);
    }

    #[test]
    fn bad_frame_length_yields_error() {
        // 假 agent 只回一个超限长度头：读侧必须在分配载荷缓冲之前拒绝
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let header = ((crate::protocol::MAX_FRAME + 1) as u32).to_be_bytes();
            sock.write_all(&header).unwrap();
        });
        assert!(ping(&target(port)).is_err());
    }
}
