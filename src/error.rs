//! 统一错误类型。
//!
//! 库层使用 [`thiserror`] 定义结构化错误，调用方（入口层）负责把错误
//! 转换成面向用户的提示与退出码，避免业务代码里散落 `process::exit`。

use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// 库层统一结果类型。
pub type Result<T> = std::result::Result<T, AppError>;

/// 应用可能出现的全部错误。
#[derive(Debug, Error)]
pub enum AppError {
    /// 用户传入了不认识的算法名。
    #[error("未知的哈希算法 `{0}`，可用算法见 `HashTools list`")]
    UnknownAlgorithm(String),

    /// 打开文件失败（保留路径信息，方便定位）。
    #[error("无法打开文件 `{path}`: {source}")]
    OpenFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// 读写过程中的 IO 错误。
    #[error("输入输出失败: {0}")]
    Io(#[from] io::Error),

    /// 期望值不是合法的十六进制串。
    #[error("哈希值 `{0}` 不是合法的十六进制字符串")]
    InvalidHash(String),

    /// 期望值长度与算法摘要长度不符。
    #[error("哈希长度不匹配: {algorithm} 应为 {expected} 位十六进制字符，实际为 {actual} 位")]
    HashLengthMismatch {
        algorithm: String,
        expected: usize,
        actual: usize,
    },

    /// 无法从哈希长度推断算法。
    #[error("无法根据 {0} 位哈希推断算法，请用 `--algorithm` 显式指定")]
    AmbiguousAlgorithm(usize),
}
