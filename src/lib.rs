//! # HashTools
//!
//! 一个用于计算与校验文件 / 标准输入哈希值的命令行工具库。
//!
//! ## 分层结构
//!
//! | 层 | 模块 | 职责 |
//! | --- | --- | --- |
//! | 入口层 | [`main`](../main/index.html) | 进程入口，解析参数、映射退出码 |
//! | 应用层 | [`app`] | 组装配置、分发子命令 |
//! | 接口层 | [`cli`] | 命令行参数定义（clap derive） |
//! | 业务层 | [`commands`] | `hash` / `verify` / `list` 三个子命令的实现 |
//! | 领域层 | [`hasher`] | 算法枚举与增量哈希引擎抽象 |
//! | 基础层 | [`source`]、[`config`]、[`error`] | 输入源读取、运行时配置、统一错误 |
//!
//! 依赖方向始终自上而下：业务层不感知 clap 之外的入口细节，
//! 领域层不依赖任何命令行或 IO 概念，便于单元测试与复用。

pub mod app;
pub mod cli;
pub mod commands;
pub mod config;
pub mod error;
pub mod hasher;
pub mod source;

pub use app::run;
pub use error::{AppError, Result};
