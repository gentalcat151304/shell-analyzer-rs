//! 子进程运行助手：带超时的同步执行（避免引入 wait-timeout 依赖）。

use anyhow::{bail, Context, Result};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

pub fn run_with_timeout(bin: &Path, args: &[&str], timeout: Duration) -> Result<Output> {
    run_with_timeout_stdin(bin, args, &[], timeout)
}

/// 同 run_with_timeout，并向子进程 stdin 写入数据后立即关闭写端。
/// 写入失败（子进程提前退出）不视为错误，输出仍照常收集；
/// Loader 经此通道接收 agent 参数（含密码），避免明文进入进程命令行。
pub fn run_with_timeout_stdin(
    bin: &Path,
    args: &[&str],
    stdin: &[u8],
    timeout: Duration,
) -> Result<Output> {
    let mut command = Command::new(bin);
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if stdin.is_empty() {
            Stdio::null()
        } else {
            Stdio::piped()
        });
    // GUI 子系统进程（无自己的控制台）派生 java/powershell 等控制台程序时，
    // Windows 会为子进程新建控制台窗口，表现为每次反编译/扫描/注入都闪一个 cmd 窗口。
    // CREATE_NO_WINDOW 让子进程不创建窗口，stdout/stderr 仍经管道正常收集。
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .with_context(|| format!("spawn {}", bin.display()))?;

    if !stdin.is_empty() {
        // 载荷极小且 Loader 在产出任何输出前就读完 stdin，不会形成管道互锁
        if let Some(mut pipe) = child.stdin.take() {
            let _ = pipe.write_all(stdin);
        }
    }

    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => {
                return child.wait_with_output().context("collect output");
            }
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    bail!(
                        "process {} timed out after {}s",
                        bin.display(),
                        timeout.as_secs()
                    );
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => {
                return Err(e).context(format!("wait {}", bin.display()));
            }
        }
    }
}

pub fn output_text(out: &Output) -> String {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut text = stdout.trim().to_string();
    if !stderr.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(stderr.trim());
    }
    text
}
