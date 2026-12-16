//! shell-analyzer CLI：内存马查杀引擎命令行入口。
//! 输出遵循仓库 CLI 输出约定（human / --json / --plain；日志走 stderr，数据走 stdout）。

mod logging;
mod output;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use engine::{attach, client, decompile, jvm};
use logging::LogOpts;
use output::{emit_jsonl, Envelope, Global, OutputMode};
use serde::Serialize;
use std::path::PathBuf;

use shell_analyzer_engine as engine;

#[derive(Parser, Debug)]
#[command(
    name = "shell-analyzer",
    version,
    about = "Java 内存马查杀工具（混合重构版：Rust 客户端 + Java agent）",
    long_about = None
)]
struct Args {
    #[command(flatten)]
    global: Global,
    #[command(flatten)]
    log: LogOpts,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
enum ListKind {
    /// 全部已加载类
    All,
    /// 实现 javax.servlet.Filter 的类
    Filters,
    /// 实现 javax.servlet.Servlet 的类
    Servlets,
    /// 实现 ServletRequestListener 的类
    Listeners,
    /// 实现 org.apache.catalina.Valve 的类
    Valves,
    /// 实现 java.lang.instrument.ClassFileTransformer 的类（注入型）
    Transformers,
}

impl ListKind {
    fn wire(&self) -> &'static str {
        match self {
            ListKind::All => "all",
            ListKind::Filters => "filters",
            ListKind::Servlets => "servlets",
            ListKind::Listeners => "listeners",
            ListKind::Valves => "valves",
            ListKind::Transformers => "transformers",
        }
    }
}

#[derive(Copy, Clone, Debug, ValueEnum)]
enum KillKind {
    /// javax.servlet.Filter 实现
    Filter,
    /// javax.servlet.Servlet 实现
    Servlet,
    /// ServletRequestListener 实现
    Listener,
    /// org.apache.catalina.Valve 实现
    Valve,
    /// ClassFileTransformer 实现（注入型，transform 改写为返回 null）
    Transformer,
}

impl KillKind {
    fn wire(&self) -> &'static str {
        match self {
            KillKind::Filter => "filter",
            KillKind::Servlet => "servlet",
            KillKind::Listener => "listener",
            KillKind::Valve => "valve",
            KillKind::Transformer => "transformer",
        }
    }
}

/// 目标 agent 连接参数（本地注入后 host 默认 127.0.0.1）
#[derive(clap::Args, Debug)]
struct TargetArgs {
    /// agent 地址（默认 127.0.0.1）
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    /// agent 端口
    #[arg(long, default_value_t = engine::protocol::DEFAULT_PORT)]
    port: u16,
    /// 连接密码（注入时设置的密码）
    #[arg(short = 'P', long)]
    password: String,
}

impl From<TargetArgs> for engine::client::Target {
    fn from(t: TargetArgs) -> Self {
        engine::client::Target::new(t.host, t.port, t.password)
    }
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// 列出本机 JVM 进程（jps -l）
    Ps {
        /// JDK 路径（缺省走 JAVA_HOME / PATH）
        #[arg(long)]
        jdk: Option<PathBuf>,
    },
    /// 连通性检查（验证 host/port/密码）
    Ping {
        #[command(flatten)]
        target: TargetArgs,
    },
    /// 注入 agent 到本地 JVM 进程
    Inject {
        /// 目标 JVM 进程 ID
        #[arg(long)]
        pid: u32,
        /// 连接密码（建议 8 位以上）
        #[arg(short = 'P', long)]
        password: String,
        /// agent 监听端口
        #[arg(long, default_value_t = engine::protocol::DEFAULT_PORT)]
        port: u16,
        /// JDK 路径（需与目标 JVM 大版本一致；缺省走 JAVA_HOME / PATH）
        #[arg(long)]
        jdk: Option<PathBuf>,
        /// agent 监听地址（默认 127.0.0.1，仅本机可连；远程连接需显式 0.0.0.0）
        #[arg(long, default_value = "127.0.0.1")]
        listen: String,
    },
    /// 查询 agent 上的类清单
    List {
        #[command(flatten)]
        target: TargetArgs,
        /// 类别过滤
        #[arg(short, long, value_enum, default_value_t = ListKind::All)]
        kind: ListKind,
    },
    /// dump 目标类字节码（可选反编译）
    Dump {
        #[command(flatten)]
        target: TargetArgs,
        /// 类全名，如 com.example.MemShell
        #[arg(short, long)]
        class: String,
        /// 输出 .class 文件路径（默认 <SimpleName>.class）
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// 同时反编译为 .java
        #[arg(long)]
        decompile: bool,
        /// 反编译输出目录（默认 ./decompiled）
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// JDK 路径（反编译子进程使用）
        #[arg(long)]
        jdk: Option<PathBuf>,
        /// 反编译器 jar 路径（缺省自动查找 vineflower/quiltflower）
        #[arg(long)]
        decompiler: Option<PathBuf>,
    },
    /// 查杀内存马类
    Kill {
        #[command(flatten)]
        target: TargetArgs,
        /// 内存马类型
        #[arg(short, long, value_enum)]
        kind: KillKind,
        /// 类全名
        #[arg(short, long)]
        class: String,
    },
    /// 停止目标 JVM 里的 agent（释放监听端口）
    Shutdown {
        #[command(flatten)]
        target: TargetArgs,
    },
    /// 反编译本地 .class 文件
    Decompile {
        /// 输入 .class 文件
        input: PathBuf,
        /// 输出目录（默认 ./decompiled）
        #[arg(short, long)]
        out_dir: Option<PathBuf>,
        /// JDK 路径
        #[arg(long)]
        jdk: Option<PathBuf>,
        /// 反编译器 jar 路径
        #[arg(long)]
        decompiler: Option<PathBuf>,
    },
    /// 导出内嵌 agent.jar（远程场景手动注入用）
    ExtractAgent {
        /// 输出目录（默认当前目录）
        #[arg(short, long, conflicts_with = "beside_exe")]
        output: Option<PathBuf>,
        /// 输出到客户端程序所在目录
        #[arg(long)]
        beside_exe: bool,
        /// 已存在时覆盖
        #[arg(long)]
        force: bool,
    },
}

#[derive(Serialize)]
struct PsData {
    jvms: Vec<jvm::JvmProcess>,
    count: usize,
}

#[derive(Serialize)]
struct ListData {
    kind: String,
    count: usize,
    classes: Vec<String>,
}

#[derive(Serialize)]
struct DumpData {
    class: String,
    size: u64,
    class_file: String,
    java_file: Option<String>,
}

fn main() {
    let args = Args::parse();
    logging::init(&args.log);
    let mode = args.global.mode();
    match run(args, mode) {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            if mode == OutputMode::Json {
                Envelope::<serde_json::Value>::err(
                    "shell-analyzer.error/v1",
                    "RUNTIME",
                    &format!("{e:#}"),
                    None,
                )
                .print_err();
            } else {
                tracing::error!(target: logging::CONSOLE_TARGET, "error: {e:#}");
            }
            std::process::exit(output::EXIT_RUNTIME);
        }
    }
}

fn run(args: Args, mode: OutputMode) -> Result<i32> {
    match args.cmd {
        Cmd::Ps { jdk } => cmd_ps(jdk, mode),
        Cmd::Ping { target } => cmd_ping(target.into(), mode),
        Cmd::Inject {
            pid,
            password,
            port,
            jdk,
            listen,
        } => cmd_inject(pid, password, port, jdk, &listen, mode),
        Cmd::List { target, kind } => cmd_list(target.into(), kind, mode),
        Cmd::Dump {
            target,
            class,
            output,
            decompile: do_decompile,
            out_dir,
            jdk,
            decompiler,
        } => cmd_dump(
            target.into(),
            &class,
            output,
            do_decompile,
            out_dir,
            jdk,
            decompiler,
            mode,
        ),
        Cmd::Kill {
            target,
            kind,
            class,
        } => cmd_kill(target.into(), kind, &class, mode),
        Cmd::Shutdown { target } => cmd_shutdown(target.into(), mode),
        Cmd::ExtractAgent {
            output,
            beside_exe,
            force,
        } => cmd_extract_agent(output, beside_exe, force, mode),
        Cmd::Decompile {
            input,
            out_dir,
            jdk,
            decompiler,
        } => cmd_decompile(input, out_dir, jdk, decompiler, mode),
    }
}

fn cmd_ps(jdk: Option<PathBuf>, mode: OutputMode) -> Result<i32> {
    let java_home = jvm::resolve_java_home(jdk.as_deref())?;
    let jvms = jvm::list_java_processes(&java_home)?;
    let count = jvms.len();
    match mode {
        OutputMode::Human => {
            tracing::info!(target: logging::CONSOLE_TARGET, "{:<8} MAIN CLASS", "PID");
            for p in &jvms {
                tracing::info!(target: logging::CONSOLE_TARGET, "{:<8} {}", p.pid, p.display);
            }
            tracing::info!(target: logging::CONSOLE_TARGET, count, "jps done");
        }
        OutputMode::Json => Envelope::ok("shell-analyzer.ps/v1", &PsData { jvms, count }).print(),
        OutputMode::Plain => {
            for p in &jvms {
                println!("{}\t{}", p.pid, p.display);
            }
        }
        OutputMode::Jsonl => {
            for p in &jvms {
                emit_jsonl(&serde_json::json!({
                    "type": "jvm",
                    "pid": p.pid,
                    "display": p.display,
                }));
            }
            emit_jsonl(&serde_json::json!({"type": "end", "count": count}));
        }
    }
    Ok(output::EXIT_OK)
}

fn cmd_ping(target: engine::client::Target, mode: OutputMode) -> Result<i32> {
    let info = client::ping(&target)?;
    match mode {
        OutputMode::Human => tracing::info!(
            target: logging::CONSOLE_TARGET,
            "agent {}:{} reachable (version {}, {} loaded classes)",
            target.host,
            target.port,
            info.version,
            info.classes_loaded
        ),
        OutputMode::Json => Envelope::ok("shell-analyzer.ping/v1", &info).print(),
        OutputMode::Plain => println!("ok"),
        OutputMode::Jsonl => {
            emit_jsonl(&serde_json::json!({
                "type": "end",
                "version": info.version,
                "classes_loaded": info.classes_loaded,
            }));
        }
    }
    Ok(output::EXIT_OK)
}

fn cmd_inject(
    pid: u32,
    password: String,
    port: u16,
    jdk: Option<PathBuf>,
    listen: &str,
    mode: OutputMode,
) -> Result<i32> {
    let used_home = attach::inject(jdk.as_deref(), pid, port, &password, Some(listen))
        .with_context(|| format!("inject pid {pid}"))?;
    tracing::info!(jdk = %used_home.display(), listen, "inject done");
    match mode {
        OutputMode::Human => tracing::info!(
            target: logging::CONSOLE_TARGET,
            "injected pid {pid} with {} ({}, agent listens on {listen}:{port})",
            used_home.display(),
            jdk.map(|_| "explicit").unwrap_or("JAVA_HOME/PATH")
        ),
        OutputMode::Json => {
            #[derive(Serialize)]
            struct InjectData {
                pid: u32,
                port: u16,
                listen: String,
                jdk_home: String,
                jdk_source: &'static str,
            }
            Envelope::ok(
                "shell-analyzer.inject/v1",
                &InjectData {
                    pid,
                    port,
                    listen: listen.to_string(),
                    jdk_home: used_home.to_string_lossy().to_string(),
                    // 显式 --jdk 或环境解析（JAVA_HOME/PATH）；不再探测目标进程
                    jdk_source: if jdk.is_some() { "explicit" } else { "env" },
                },
            )
            .print()
        }
        OutputMode::Plain => println!("{pid}\t{port}"),
        OutputMode::Jsonl => {
            emit_jsonl(&serde_json::json!({"type": "end", "pid": pid, "port": port}))
        }
    }
    Ok(output::EXIT_OK)
}

fn cmd_list(target: engine::client::Target, kind: ListKind, mode: OutputMode) -> Result<i32> {
    let info = client::list(&target, kind.wire())?;
    let mut classes = info.classes;
    classes.sort();
    let count = classes.len();
    match mode {
        OutputMode::Human => {
            for c in &classes {
                tracing::info!(target: logging::CONSOLE_TARGET, "{c}");
            }
            tracing::info!(target: logging::CONSOLE_TARGET, count, kind = kind.wire(), "list done");
        }
        OutputMode::Json => Envelope::ok(
            "shell-analyzer.list/v1",
            &ListData {
                kind: kind.wire().to_string(),
                count,
                classes,
            },
        )
        .print(),
        OutputMode::Plain => {
            for c in &classes {
                println!("{c}");
            }
        }
        OutputMode::Jsonl => {
            for c in &classes {
                emit_jsonl(&serde_json::json!({"type": "class", "kind": kind.wire(), "name": c}));
            }
            emit_jsonl(&serde_json::json!({"type": "end", "count": count}));
        }
    }
    Ok(output::EXIT_OK)
}

#[allow(clippy::too_many_arguments)]
fn cmd_dump(
    target: engine::client::Target,
    class: &str,
    output: Option<PathBuf>,
    do_decompile: bool,
    out_dir: Option<PathBuf>,
    jdk: Option<PathBuf>,
    decompiler: Option<PathBuf>,
    mode: OutputMode,
) -> Result<i32> {
    let info = client::dump(&target, class)?;
    let bytes = client::dump_bytes(&info)?;
    let out_path = output.unwrap_or_else(|| {
        PathBuf::from(format!("{}.class", engine::names::class_file_stem(class)))
    });
    std::fs::write(&out_path, &bytes).with_context(|| format!("write {}", out_path.display()))?;

    let mut java_file = None;
    if do_decompile {
        let java_home = jvm::resolve_java_home(jdk.as_deref())?;
        let jar = decompile::find_decompiler(decompiler.as_deref())?;
        let dir = out_dir.unwrap_or_else(|| PathBuf::from("decompiled"));
        let java_path =
            decompile::decompile(&java_home, &jar, &out_path, &dir).context("decompile")?;
        java_file = Some(java_path.to_string_lossy().to_string());
    }

    let size = info.size;
    let class_file = out_path.to_string_lossy().to_string();
    match mode {
        OutputMode::Human => {
            tracing::info!(target: logging::CONSOLE_TARGET, "saved {} ({} bytes)", class_file, size);
            if let Some(j) = &java_file {
                tracing::info!(target: logging::CONSOLE_TARGET, "decompiled {j}");
            }
        }
        OutputMode::Json => Envelope::ok(
            "shell-analyzer.dump/v1",
            &DumpData {
                class: class.to_string(),
                size,
                class_file,
                java_file,
            },
        )
        .print(),
        OutputMode::Plain => {
            println!("{class_file}");
            if let Some(j) = &java_file {
                println!("{j}");
            }
        }
        OutputMode::Jsonl => {
            emit_jsonl(&serde_json::json!({
                "type": "end",
                "class": class,
                "class_file": class_file,
                "java_file": java_file,
                "size": size,
            }));
        }
    }
    Ok(output::EXIT_OK)
}

fn cmd_kill(
    target: engine::client::Target,
    kind: KillKind,
    class: &str,
    mode: OutputMode,
) -> Result<i32> {
    let info = client::kill(&target, kind.wire(), class)?;
    match mode {
        OutputMode::Human => tracing::info!(
            target: logging::CONSOLE_TARGET,
            "killed {} {} ({} instance(s))",
            info.kind,
            info.class,
            info.instances
        ),
        OutputMode::Json => Envelope::ok("shell-analyzer.kill/v1", &info).print(),
        OutputMode::Plain => println!("ok"),
        OutputMode::Jsonl => {
            emit_jsonl(&serde_json::json!({
                "type": "end",
                "kind": info.kind,
                "class": info.class,
                "instances": info.instances,
            }));
        }
    }
    Ok(output::EXIT_OK)
}

fn cmd_shutdown(target: engine::client::Target, mode: OutputMode) -> Result<i32> {
    client::shutdown(&target)?;
    match mode {
        OutputMode::Human => tracing::info!(target: logging::CONSOLE_TARGET, "agent stopped"),
        OutputMode::Json => Envelope::ok(
            "shell-analyzer.shutdown/v1",
            &serde_json::json!({"stopped": true}),
        )
        .print(),
        OutputMode::Plain => println!("ok"),
        OutputMode::Jsonl => emit_jsonl(&serde_json::json!({"type": "end"})),
    }
    Ok(output::EXIT_OK)
}

fn cmd_extract_agent(
    output: Option<PathBuf>,
    beside_exe: bool,
    force: bool,
    mode: OutputMode,
) -> Result<i32> {
    let dir = if beside_exe {
        let exe = std::env::current_exe().context("resolve current exe")?;
        exe.parent()
            .map(|p| p.to_path_buf())
            .context("resolve exe dir")?
    } else {
        output.unwrap_or_else(|| PathBuf::from("."))
    };
    let path = dir.join("agent.jar");
    if path.exists() && !force {
        bail!("已存在 {}（使用 --force 覆盖）", path.display());
    }
    let path = engine::assets::write_agent_jar(&dir)?;
    let size = engine::assets::AGENT_JAR.len() as u64;
    match mode {
        OutputMode::Human => tracing::info!(
            target: logging::CONSOLE_TARGET,
            "exported {} ({} bytes)",
            path.display(),
            size
        ),
        OutputMode::Json => {
            #[derive(Serialize)]
            struct ExtractData {
                path: String,
                size: u64,
            }
            Envelope::ok(
                "shell-analyzer.extract-agent/v1",
                &ExtractData {
                    path: path.to_string_lossy().to_string(),
                    size,
                },
            )
            .print()
        }
        OutputMode::Plain => println!("{}", path.display()),
        OutputMode::Jsonl => {
            emit_jsonl(&serde_json::json!({
                "type": "end",
                "path": path.to_string_lossy(),
                "size": size,
            }));
        }
    }
    Ok(output::EXIT_OK)
}

fn cmd_decompile(
    input: PathBuf,
    out_dir: Option<PathBuf>,
    jdk: Option<PathBuf>,
    decompiler: Option<PathBuf>,
    mode: OutputMode,
) -> Result<i32> {
    let java_home = jvm::resolve_java_home(jdk.as_deref())?;
    let jar = decompile::find_decompiler(decompiler.as_deref())?;
    let dir = out_dir.unwrap_or_else(|| PathBuf::from("decompiled"));
    let java_path = decompile::decompile(&java_home, &jar, &input, &dir)?;
    match mode {
        OutputMode::Human => {
            tracing::info!(target: logging::CONSOLE_TARGET, "{}", java_path.display())
        }
        OutputMode::Json => {
            #[derive(Serialize)]
            struct D {
                java_file: String,
            }
            Envelope::ok(
                "shell-analyzer.decompile/v1",
                &D {
                    java_file: java_path.to_string_lossy().to_string(),
                },
            )
            .print()
        }
        OutputMode::Plain => println!("{}", java_path.display()),
        OutputMode::Jsonl => {
            emit_jsonl(&serde_json::json!({"type": "end", "java_file": java_path}));
        }
    }
    Ok(output::EXIT_OK)
}
