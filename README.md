# shell-analyzer-rs

## 项目介绍

shell-analyzer-rs 是面向 Java 内存马的检测与处置工具，采用 Rust 客户端加 Java agent 的混合架构。项目源自 4ra1n/shell-analyzer，客户端含 CLI 与 gpui 界面，负责进程枚举、注入、类枚举、反编译与查杀；agent 运行于目标 JVM，线协议为长度分帧 JSON，无反序列化入口。工具覆盖 Filter、Servlet、Listener、Valve 与 ClassFileTransformer，支持 JDK 8 至 25，已在 Tomcat 9、10.1 与内嵌 Tomcat 验证。客户端二进制内嵌 agent.jar；注入所用 JDK 由使用者指定（`--jdk` / GUI 路径 / JAVA_HOME / PATH）且需与目标 JVM 大版本一致，JDK 8 与 9+ 的 attach API 差异由 agent.jar 内的 Loader 自适配；agent 默认只监听 127.0.0.1，远程需显式放开并限制来源。

## 项目结构

项目是 Cargo workspace：`engine` 实现 4 字节大端长度 + UTF-8 JSON 的 agent 协议、注入、JVM 进程枚举与反编译调度，`cli` 与 `gui` 共用 engine；`agent` 是运行在目标 JVM 内的 Java 8 兼容模块，构建产物落到 `assets` 并被 engine 以 `include_bytes!` 编进客户端；`tests` 保存五类内存马样本与多 JDK 验证脚本，`docs` 记录真实目标验证。

```text
shell-analyzer-rs/
├── .cargo/
│   └── config.toml              # crates.io 走 USTC 国内镜像
├── agent/
│   ├── src/com/n1ar4/
│   │   ├── agent/               # AgentServer、RequestHandler、JSON、查杀/转储
│   │   └── loader/Loader.java   # attach 客户端，自适配 JDK 8 tools.jar 与 9+ jdk.attach 模块
│   ├── lib/asm-9.11.1.jar
│   ├── manifest.mf
│   └── build.cmd                # 产出 assets/agent.jar、Loader.class
├── assets/
│   ├── agent.jar                # 内嵌进客户端二进制
│   └── Loader.class
├── crates/
│   ├── engine/                  # 协议、注入、JVM/进程、反编译调度
│   ├── cli/                     # shell-analyzer.exe
│   └── gui/                     # shell-analyzer-gui.exe（gpui + gpui-component）
├── docs/
│   └── real-target-test.md
├── tests/                       # 五类内存马样本与行为验证脚本
│   ├── *.java                   # 内存马样本与靶进程（javax / jakarta 双命名空间）
│   ├── run-jdks.sh              # 多 JDK 适配验证（注入 → 查杀 → 行为验证）
│   ├── run-release.sh           # release 二进制快速回归（JDK 8 / JDK 23）
│   ├── run-allkinds.sh          # 四类样本联合查杀验证
│   ├── build-tomcat10-app.sh    # 编译 Tomcat 10.1 验证 webapp
│   ├── shot.ps1                 # GUI 窗口截图辅助（调试构建）
│   ├── local.env.example        # 脚本本机路径模板（复制为 local.env 使用，不入库）
│   └── README.md                # 验证环境、依赖与用法说明
├── Cargo.toml                   # workspace 与公共依赖
├── Cargo.lock
├── LICENSE                      # MIT
└── README.md
```

## 使用说明

以下命令在项目根目录执行，PID、密码、全类名等占位值替换为实际内容。

构建 Java agent，使用 JDK 8 编译并产出 assets/agent.jar 与 Loader.class；JDK 8 路径取自 `SA_JDK8` 环境变量，未设置时 `JAVA_HOME` 指向 JDK 8 也可：

```bat
set SA_JDK8=<JDK 8 路径>
agent\build.cmd
agent\test.cmd
```

`agent\test.cmd` 编译并运行 agent 内 Json 解析器自检（需先 build.cmd）。

构建 Rust 客户端前，在同一 cmd 窗口加载 MSVC 环境：

```bat
call "<VS 安装目录>\VC\Auxiliary\Build\vcvars64.bat"
```

以 release 模式构建 workspace，产出 shell-analyzer.exe 与 shell-analyzer-gui.exe：

```bat
cargo build --release
```

构建依赖 `.cargo/config.toml` 中的 USTC 镜像；网络受限时可自行在 `[http]` 段补充代理。

启动 GUI：

```bat
target\release\shell-analyzer-gui.exe
```

![GUI 主界面](docs/img/gui-main.png)

GUI 的操作顺序是扫描进程、选中进程注入、连接 agent、刷新类列表，再按类型页签 dump 或查杀；查杀需在具体类型页签下进行，agent 默认监听 127.0.0.1，客户端必须与目标 JVM 同机同用户。上图调试构建以 `SA_UI_PREVIEW=1` 填充示例数据，展示扫描进程、类型页签类列表、反编译输出与分级日志四块区域。

类名筛选支持两种模式：默认按包含匹配（忽略大小写），点工具栏的「正则」开关切换为正则匹配（同样默认忽略大小写，表达式里可用 `(?-i)` 关闭），表达式无效时类列表会显示具体原因。筛选表达式可以存为预设：点工具栏的书本图标打开菜单，应用某个预设、把当前表达式保存为预设、或删除与当前表达式相同的预设；预设保存在 GUI 同目录的 `shell-analyzer-gui.presets.json`，该目录不可写时回退到 `%APPDATA%\shell-analyzer-rs\filter-presets.json`，没有任何配置文件时使用内置默认预设。

CLI 列出本机 JVM 进程：

```bat
target\release\shell-analyzer.exe ps
```

注入 agent，密码建议 8 位以上；需要远程连接时加 `--listen 0.0.0.0`：

```bat
target\release\shell-analyzer.exe inject --pid PID -P 密码
```

检查 agent 连通性：

```bat
target\release\shell-analyzer.exe ping -P 密码
```

按类型查询类清单，kind 可取 all、filters、servlets、listeners、valves、transformers：

```bat
target\release\shell-analyzer.exe list --kind filters -P 密码
```

dump 目标类并反编译：

```bat
target\release\shell-analyzer.exe dump --class 全类名 -P 密码 --decompile
```

按类型查杀，kind 可取 filter、servlet、listener、valve、transformer：

```bat
target\release\shell-analyzer.exe kill --kind filter --class 全类名 -P 密码
```

停止 agent 并释放监听端口：

```bat
target\release\shell-analyzer.exe shutdown -P 密码
```

远程或容器场景先导出内嵌 agent.jar：

```bat
target\release\shell-analyzer.exe extract-agent --beside-exe
```

把 agent.jar 放到目标机器，用与目标 JVM 大版本一致的 java 执行手动注入，并显式监听 0.0.0.0：

```bat
java -jar agent.jar PID "0.0.0.0|10032|密码"
```

之后 CLI 用 `--host 目标IP` 连接；两参形式由 Loader 按自身所在 jar 定位 agent.jar，JDK 8 与 9+ 均可直接运行，无需再拼 tools.jar。容器内监听 127.0.0.1 时宿主机端口映射无法转发，必须显式 0.0.0.0。

CLI 默认 human 输出为 console 日志（text 到 stderr，`--log-format json` 输出 JSONL），`--json` 输出单文档信封，`--plain` 适合脚本；机器数据仍走 stdout。反编译依赖 vineflower jar，放在客户端同目录，或设置 `SA_DECOMPILER`，或传 `--decompiler`；下载地址为 https://repo1.maven.org/maven2/org/vineflower/vineflower/。

## 行为验证

tests/ 下的脚本在本地靶进程上回归注入与查杀，覆盖 JDK 8–25 与 javax/jakarta 双命名空间。脚本的本机路径（Java SDK 根目录、工作目录）集中在 `tests/local.env` 配置，模板见 `tests/local.env.example`（`local.env` 不入库）：

```bash
cp tests/local.env.example tests/local.env
bash tests/run-jdks.sh        # 多 JDK 适配验证：注入 → 查杀 → 行为验证
bash tests/run-release.sh     # release 二进制快速回归
bash tests/run-allkinds.sh    # 四类样本联合查杀验证
```

各脚本依赖与详细用法见 tests/README.md；真实 Tomcat 容器化靶场的完整查杀记录见 docs/real-target-test.md。

## 使用边界

支持范围为 Tomcat 9/10.1 与内嵌 Tomcat，其它容器未验证；JDK 21 起动态加载 agent 会打印告警，必要时通过 `-XX:+EnableDynamicAgentLoading` 启动目标 JVM。

## 许可

以 MIT 许可发布（见 LICENSE）。项目源自 4ra1n/shell-analyzer（MIT），agent 沿用其 `com.n1ar4` 包名；仅供本地靶场复现与分析学习，请勿用于正式与生产环境。
