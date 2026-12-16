# 测试样本（多 JDK 适配验证）

本目录是一次性验证环境留下的可复现脚本。**不属于产品运行时**，仅用于回归。

## 文件

| 文件 | 说明 |
|---|---|
| `FakeMemShell.java` | 模拟 javax 命名空间内存马（实现 `javax.servlet.Filter`，doFilter 写 `HACKED`） |
| `BehaviorTarget.java` | 常驻靶进程：周期调用 `FakeMemShell.doFilter`，打印 `HACKED_WRITE`（未查杀）/ `CHAIN_OK`（已查杀） |
| `FakeMemShellJakarta.java` / `BehaviorTargetJakarta.java` | jakarta 命名空间（Tomcat 10+）版本 |
| `RewriteTest.java` | 离线校验 ASM 改写逻辑（不依赖运行中的 JVM） |
| `run-jdks.sh` | 多 JDK 适配验证：注入 → 查杀 → 行为验证 → shutdown |
| `run-release.sh` | release 二进制的快速回归（JDK8 / JDK23） |
| `FakeServletShell.java` / `FakeListenerShell.java` / `FakeValveShell.java` | Servlet / Listener / Valve 型内存马样本 |
| `AllKindsTarget.java` | 四类内存马联合行为靶进程（周期触发并打印各自走向） |
| `run-allkinds.sh` | 四类查杀行为验证（需 `catalina.jar`，见下） |
| `FakeAgentShell.java` / `AgentInjectTarget.java` | 注入型（`ClassFileTransformer`）样本与靶进程：打印 `TRANSFORM:BYTES`（未查杀）/ `TRANSFORM:NULL`（已查杀） |
| `CmdExec.java` | 样本共用命令执行（Linux `/bin/sh -c`，Windows `cmd.exe /c`，stderr 并入 stdout） |
| `CmdFilterShellJakarta.java` / `CmdServletShellJakarta.java` | 真实命令执行内存马样本：Filter 型任意路径 `?cmd=<命令>` 回显输出、Servlet 型 `/cmdsh?cmd=<命令>`；查杀后 cmd 不再被执行（仅用于本地隔离靶场的端到端查杀验证） |
| `tomcat10-app/` | Tomcat 10.1 验证 webapp 源码：jakarta 六个样本（四类计数 + 两个命令执行马）+ `/state` 计数探针，`web.xml` 注册，Valve 由 `ValveInstaller` 反射装入 pipeline |
| `build-tomcat10-app.sh` | 编译上面的 webapp（`<JDK_HOME> <TOMCAT_HOME> [输出目录]`） |
| `embed-tomcat/` | 内嵌 Tomcat 验证程序（`tomcat-embed-core`，与 Spring Boot 内嵌 Tomcat 同一套注册 API） |
| `shot.ps1` | GUI 窗口截图辅助：启动新实例或 `-TargetPid` 附到已有进程，置前后截屏；可选 `-CursorX/-CursorY` 把光标移到指定位置（用于核对悬停态） |

## 真实中间件靶场（docker，唯一保留的容器测试环境）

真实 Tomcat 场景的容器化靶场为本地维护的 docker compose 环境（Tomcat 10.1 容器 +
jakarta 六个内存马样本：四类计数 + Filter/Servlet 两个真实命令执行马，`/state` 计数探针，
端口 9180/9181），启动、注入与查杀验证全流程见其 compose 目录的 README。
本目录的 `run-*.sh` 与样本定位不同：在 Windows 本地直接起不同 JDK 大版本的 java 进程，
覆盖 attach / 字节码兼容性（容器内只有一套 JDK），不使用 docker。

## 界面布局核对（仅调试构建）

`cargo build` 出来的调试版支持 `SA_UI_PREVIEW=1` 填充示例数据（进程、类列表、反编译输出、分级日志），
用于离线核对界面布局；发布版（`--release`）不包含这段代码。

```powershell
$env:SA_UI_PREVIEW = "1"
powershell -ExecutionPolicy Bypass -File tests\shot.ps1 -Out "$env:TEMP\gui.png"
```

## 依赖

- JDK：8 / 17 / 21 / 22 / 23 / 25（脚本经 tests/local.env 的 `S` 定位 Java SDK 根目录，按 `$S/java/<版本>` 取各 JDK）
- servlet-api 4.0.1：javax.servlet-api jar（Maven Central 可取，放入 WORKDIR）
- jakarta.servlet-api 6.0.0：需另行下载（类文件 v55，JDK8 无法编译，需 JDK11+ 编译）
- catalina.jar（Valve 样本 / Tomcat 10 webapp）：从 Tomcat 发行包取 `lib/*.jar`（10.1 用 `lib/servlet-api.jar` + `lib/catalina.jar` + `lib/tomcat-api.jar` + `lib/tomcat-util*.jar`）
- Tomcat 10.1 发行目录（`build-tomcat10-app.sh` 的第二个参数）与 `tomcat-embed-core` / `jakarta.annotation-api`（内嵌验证）

## 用法

脚本的本机路径（`S` / `WORKDIR` / `SA`）集中在 `tests/local.env` 配置（模板见 `local.env.example`，`local.env` 不入库）：

```bash
cp tests/local.env.example tests/local.env
# 编辑 S 与 WORKDIR 后运行
```

```bash
# 准备（示例）：WORKDIR 为 local.env 里的测试工作目录
cd "$WORKDIR"
cp <javax.servlet-api-4.0.1.jar 路径> servlet-api.jar
"$S/java/openjdk-17/bin/javac.exe" -cp servlet-api.jar -d m17 FakeMemShell.java BehaviorTarget.java
"$S/java/oraclejdk-23/bin/javac.exe" -cp servlet-api.jar -d m23 FakeMemShell.java BehaviorTarget.java

# 跑适配验证（每例自动清理 java 进程）
bash run-jdks.sh
```

判定标准：查杀后靶进程日志出现 `CALL:CHAIN_OK (no write)`；查杀前为 `CALL:HACKED_WRITE HACKED`。
