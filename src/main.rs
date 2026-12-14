//! 进程入口。
//!
//! 职责只有三件事：解析命令行、调用库层、把错误与退出码翻译给操作系统。

use std::process::ExitCode;

use clap::Parser;

use hashtools::cli::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();

    match hashtools::run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("错误: {error}");
            ExitCode::FAILURE
        }
    }
}
