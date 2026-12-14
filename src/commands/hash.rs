//! `hash` 子命令：计算文件或标准输入的哈希值。

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args;

use crate::config::Config;
use crate::error::Result;
use crate::hasher::{Algorithm, HashEngine, create};
use crate::source;

/// `HashTools hash` 的参数。
#[derive(Debug, Args)]
pub struct HashArgs {
    /// 待计算哈希的文件；`-` 或省略参数表示标准输入
    #[arg(value_name = "FILE", default_value = source::STDIN)]
    pub inputs: Vec<PathBuf>,

    /// 哈希算法，可重复指定或用逗号分隔（默认取配置中的 sha256）
    #[arg(short, long, value_name = "ALGO", value_delimiter = ',')]
    pub algorithm: Vec<Algorithm>,

    /// 以大写十六进制输出
    #[arg(short = 'u', long)]
    pub upper: bool,
}

/// 执行哈希计算。多个算法共用一次读取，输入只被消费一次。
pub fn run(args: HashArgs, config: &Config) -> Result<ExitCode> {
    let algorithms = config.resolve_algorithms(&args.algorithm);
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for input in &args.inputs {
        let mut engines: Vec<Box<dyn HashEngine>> =
            algorithms.iter().map(|algo| create(*algo)).collect();

        let mut reader = source::open(input, config.buffer_size)?;
        let bytes = source::hash_reader(reader.as_mut(), &mut engines, config.buffer_size)?;
        let digests: Vec<Vec<u8>> = engines.into_iter().map(|engine| engine.finish()).collect();

        if config.verbose {
            eprintln!("[info] {} 读取 {bytes} 字节", source::display_name(input));
        }

        for (algorithm, digest) in algorithms.iter().zip(digests) {
            let mut text = hex::encode(digest);
            if args.upper {
                text.make_ascii_uppercase();
            }

            if algorithms.len() > 1 {
                writeln!(out, "{:<7} {}", algorithm.name(), format_line(&text, input))?;
            } else {
                writeln!(out, "{}", format_line(&text, input))?;
            }
        }
    }

    out.flush()?;
    Ok(ExitCode::SUCCESS)
}

/// 输出格式与 `sha256sum` 保持一致：`<hash>  <name>`。
fn format_line(hash: &str, input: &Path) -> String {
    format!("{hash}  {}", source::display_name(input))
}
