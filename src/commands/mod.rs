//! 业务层：子命令实现。
//!
//! 每个子命令一个模块，统一签名 `run(args, &Config) -> Result<ExitCode>`，
//! 便于 [`crate::app::App`] 集中分发，也便于单独测试。

pub mod hash;
pub mod list;
pub mod verify;
