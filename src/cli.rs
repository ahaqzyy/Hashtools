//! 接口层：命令行参数定义。
//!
//! 只描述「用户能输入什么」，不含任何业务逻辑；
//! 参数解析完成后交给 [`crate::app::App`] 执行。

use clap::{Parser, Subcommand};

use crate::commands::{hash::HashArgs, verify::VerifyArgs};

/// 顶层命令行入口。
#[derive(Debug, Parser)]
#[command(
    name = "HashTools",
    version,
    about = "文件与标准输入的哈希计算、校验工具",
    long_about = "HashTools 支持 md5 / sha1 / sha2 系列 / blake3，可对文件或标准输入\n\
                  计算哈希，并对期望值做一致性校验。",
    arg_required_else_help = true
)]
pub struct Cli {
    /// 输出诊断信息到标准错误
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// 要执行的子命令
    #[command(subcommand)]
    pub command: Command,
}

/// 支持的子命令。
#[derive(Debug, Subcommand)]
pub enum Command {
    /// 计算文件或标准输入的哈希值
    Hash(HashArgs),

    /// 校验文件哈希是否与期望值一致
    Verify(VerifyArgs),

    /// 列出支持的哈希算法
    List,
}
