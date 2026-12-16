# 真实靶场查杀实测记录

> 记录 shell-analyzer-rs 在真实 Java 中间件环境中的查杀过程与结果，供工具验收与复现参考。

## 环境

| 项 | 值 |
|---|---|
| 目标应用 | GeoServer 2.22.4（Spring Boot 内嵌 Tomcat 9） |
| 目标运行时 | OpenJDK 17.0.21.1（容器内 `tomcat:9-jdk17-temurin`） |
| 编排位置 | WSL2 内 docker，容器 `cve-2023-51444-vulnerable`，宿主回环 18080 |
| 内存马类型 | `javax.servlet.Filter`（Tomcat 过滤器内存马） |
| 内存马类名 | `org.apache.jsp.MemFilter` |
| 内存马加载器 | `org.apache.jasper.servlet.JasperLoader`（类在内存中定义，磁盘无 class 文件） |
| 客户端 | `shell-analyzer.exe`（Windows），经 WSL 镜像网络访问容器内 agent 监听端口 10032 |

## 查杀前状态

内存马注入后，以令牌头请求可执行系统命令，返回容器内 root 身份与主机名；不带令牌头的常规请求由 Tomcat 返回 404。

## 查杀过程

客户端在目标 JVM 内加载 agent 并监听 10032 端口，随后按类型枚举已加载类，目标内存马类位于过滤器类清单中。

```shell
shell-analyzer.exe ping -P p4ssw0rd
shell-analyzer.exe list --kind filters -P p4ssw0rd
shell-analyzer.exe dump --class org.apache.jsp.MemFilter -P p4ssw0rd --decompile -o MemFilter.class
shell-analyzer.exe kill --kind filter --class org.apache.jsp.MemFilter -P p4ssw0rd
```

反编译输出确认了内存马的执行逻辑：校验请求头令牌后读取 `cmd` 参数，通过 `Runtime.exec("/bin/sh", "-c", cmd)` 执行系统命令。

## 查杀后状态

| 检查项 | 查杀前 | 查杀后 |
|---|---|---|
| 令牌头请求执行命令 | 200，返回 root 身份与主机名 | 404，返回 Tomcat 常规错误页，不再执行命令 |
| 第二次令牌头请求执行命令 | 200，返回命令输出 | 404，返回 Tomcat 常规错误页 |
| 业务接口 `rest/about/version.xml` | 200 | 200 |

内存马的过滤器逻辑被改写为直接放行至过滤器链，业务功能未受影响。内存马类在内存中仍然存在且可被枚举，其方法体已不具备命令执行能力。

## 结论

在真实 GeoServer/Tomcat 环境中，本工具可准确定位过滤器型内存马，取证阶段可导出并反编译其字节码，查杀阶段可移除其恶意逻辑且不影响业务。

## 复现要点

1. 目标 JVM 需与客户端兼容：跨大版本 attach 协议不兼容，注入所用 JDK 由使用者指定（需与目标大版本一致）；JDK 8 / 9+ 的 attach API 差异由 agent.jar 内的 Loader 自适配。
2. 容器化目标需将 agent 监听端口发布到宿主回环，或在中间网络层做端口转发。
3. 查杀依赖 retransform 能力，目标类须可重转换，常规业务类均满足。
4. 过滤器型内存马清除后，过滤器仍注册在容器中并继续放行请求；若需彻底摘除，需另行从容器上下文移除该过滤器。
5. 查杀后的类再 dump 取证不会撤销查杀（agent 0.4 起）：retransform 重放输入是原始字节，dump 会按查杀历史同步重放改写，取证拿到的仍是查杀前的原始字节；0.3 及之前版本 dump 会把查杀回退，dump 后需重新查杀（Tomcat 10.1 容器靶场实测，见 `testenv\stable\shell-analyzer-rs`）。
