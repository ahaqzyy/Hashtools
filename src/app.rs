//! 应用层：把配置与子命令组装起来。
//!
//! 入口层只调用 [`run`]，所有「谁处理哪个命令」的判断集中在这里，
//! 后续新增子命令只需改这一处分发。

use std::process::ExitCode;

use crate::cli::{Cli, Command};
use crate::commands;
use crate::config::Config;
use crate::error::Result;

/// 应用运行时上下文。
#[derive(Debug, Clone)]
pub struct App {
    config: Config,
}

impl App {
    /// 使用给定配置创建应用。
    #[must_use]
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行一个子命令。
    pub fn run(&self, command: Command) -> Result<ExitCode> {
        match command {
            Command::Hash(args) => commands::hash::run(args, &self.config),
            Command::Verify(args) => commands::verify::run(args, &self.config),
            Command::List => commands::list::run(&self.config),
        }
    }
}

/// 从解析完成的命令行参数启动应用。
pub fn run(cli: Cli) -> Result<ExitCode> {
    let config = Config::default().with_verbose(cli.verbose);
    App::new(config).run(cli.command)
}
