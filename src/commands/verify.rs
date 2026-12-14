//! `verify` 子命令：校验文件哈希是否与期望值一致。
//!
//! 退出码约定：`0` 校验通过，`1` 校验失败，其他非零值为运行错误。

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Args;

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::hasher::Algorithm;
use crate::source;

/// `HashTools verify` 的参数。
#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// 待校验的文件
    #[arg(value_name = "FILE")]
    pub input: PathBuf,

    /// 期望的哈希值（十六进制，大小写不敏感）
    #[arg(value_name = "EXPECTED")]
    pub expected: String,

    /// 哈希算法；省略时按哈希长度自动推断
    #[arg(short, long, value_name = "ALGO")]
    pub algorithm: Option<Algorithm>,
}

/// 执行校验。
pub fn run(args: VerifyArgs, config: &Config) -> Result<ExitCode> {
    let expected = normalize(&args.expected)?;
    let algorithm = resolve_algorithm(args.algorithm, &expected)?;

    let actual = hex::encode(source::hash_path(
        &args.input,
        algorithm,
        config.buffer_size,
    )?);

    let name = source::display_name(&args.input);
    let stdout = io::stdout();
    let mut out = stdout.lock();

    if actual == expected {
        writeln!(out, "OK      {name} ({algorithm})")?;
        return Ok(ExitCode::SUCCESS);
    }

    writeln!(out, "FAILED  {name} ({algorithm})")?;
    writeln!(out, "  期望: {expected}")?;
    writeln!(out, "  实际: {actual}")?;
    Ok(ExitCode::from(1))
}

/// 校验并规范化期望值（去空白、转小写）。
fn normalize(raw: &str) -> Result<String> {
    let value = raw.trim().to_ascii_lowercase();

    if value.is_empty() || !value.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(AppError::InvalidHash(raw.to_owned()));
    }

    Ok(value)
}

/// 确定算法：显式指定优先，否则按长度推断，并校验长度是否匹配。
fn resolve_algorithm(requested: Option<Algorithm>, expected: &str) -> Result<Algorithm> {
    let algorithm = match requested {
        Some(algorithm) => algorithm,
        None => Algorithm::from_digest_len(expected.len() / 2)
            .ok_or(AppError::AmbiguousAlgorithm(expected.len()))?,
    };

    if expected.len() != algorithm.hex_len() {
        return Err(AppError::HashLengthMismatch {
            algorithm: algorithm.name().to_owned(),
            expected: algorithm.hex_len(),
            actual: expected.len(),
        });
    }

    Ok(algorithm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_hex_input() {
        assert!(normalize("zzz").is_err());
        assert!(normalize("  ").is_err());
    }

    #[test]
    fn infers_algorithm_from_length() {
        let sha1 = "a".repeat(40);
        assert_eq!(resolve_algorithm(None, &sha1).unwrap(), Algorithm::Sha1);

        let blake3_like = "a".repeat(64);
        // 64 位十六进制同时匹配 sha256 与 blake3，默认取 sha256。
        assert_eq!(
            resolve_algorithm(None, &blake3_like).unwrap(),
            Algorithm::Sha256
        );
    }

    #[test]
    fn reports_length_mismatch() {
        let err = resolve_algorithm(Some(Algorithm::Sha512), &"a".repeat(40)).unwrap_err();
        assert!(matches!(err, AppError::HashLengthMismatch { .. }));
    }
}
