//! `list` 子命令：列出支持的哈希算法。

use std::io::{self, Write};
use std::process::ExitCode;

use crate::config::Config;
use crate::error::Result;
use crate::hasher::Algorithm;

/// 打印算法清单，默认算法与国密算法单独标注。
pub fn run(config: &Config) -> Result<ExitCode> {
    let stdout = io::stdout();
    let mut out = stdout.lock();

    // 表头按显示宽度手工对齐（中文占两个字符宽度，不能直接用 {:width}）。
    writeln!(out, "算法    摘要位数  字符长度  备注")?;

    for algorithm in Algorithm::ALL {
        let mut remarks: Vec<&str> = Vec::new();
        if algorithm == config.default_algorithm {
            remarks.push("默认");
        }
        if algorithm.is_guomi() {
            remarks.push("国密");
        }

        let mut line = format!(
            "{:<6}  {:>8}  {:>8}",
            algorithm.name(),
            algorithm.digest_len() * 8,
            algorithm.hex_len()
        );

        if !remarks.is_empty() {
            line.push_str("  ");
            line.push_str(&remarks.join(" "));
        }

        writeln!(out, "{line}")?;
    }

    out.flush()?;
    Ok(ExitCode::SUCCESS)
}
