//! shell-analyzer 引擎：JSON 分帧协议客户端、JVM 进程枚举、agent 注入、反编译调度。
//! agent.jar 与注入助手 Loader.class 内嵌于本 crate，运行时释放到临时目录。

pub mod assets;
pub mod attach;
pub mod client;
pub mod decompile;
pub mod jvm;
pub mod names;
pub mod proc;
pub mod protocol;
