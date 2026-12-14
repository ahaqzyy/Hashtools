//! 基础层：运行时配置。
//!
//! 集中管理默认值，避免魔法数字散落在各处；后续要接配置文件或环境变量，
//! 只需扩展 [`Config`] 的构造方式，业务代码无需改动。

use crate::hasher::Algorithm;

/// 默认读取缓冲区：64 KiB，兼顾吞吐与内存占用。
pub const DEFAULT_BUFFER_SIZE: usize = 64 * 1024;

/// 运行时配置。
#[derive(Debug, Clone)]
pub struct Config {
    /// 未通过 `--algorithm` 指定时使用的默认算法。
    pub default_algorithm: Algorithm,
    /// 分块读取的缓冲区大小（字节）。
    pub buffer_size: usize,
    /// 是否输出诊断信息到标准错误。
    pub verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_algorithm: Algorithm::Sha256,
            buffer_size: DEFAULT_BUFFER_SIZE,
            verbose: false,
        }
    }
}

impl Config {
    /// 覆盖默认算法。
    #[must_use]
    pub fn with_default_algorithm(mut self, algorithm: Algorithm) -> Self {
        self.default_algorithm = algorithm;
        self
    }

    /// 覆盖缓冲区大小，过小的值会被抬到 1 字节以避免空转。
    #[must_use]
    pub fn with_buffer_size(mut self, buffer_size: usize) -> Self {
        self.buffer_size = buffer_size.max(1);
        self
    }

    /// 设置诊断输出开关。
    #[must_use]
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    /// 依据用户选择解析最终使用的算法列表。
    ///
    /// 未指定时回退到默认算法，并保持用户给出的顺序、去重。
    #[must_use]
    pub fn resolve_algorithms(&self, requested: &[Algorithm]) -> Vec<Algorithm> {
        if requested.is_empty() {
            return vec![self.default_algorithm];
        }

        let mut result = Vec::with_capacity(requested.len());
        for algorithm in requested {
            if !result.contains(algorithm) {
                result.push(*algorithm);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_to_default_algorithm() {
        let config = Config::default();
        assert_eq!(config.resolve_algorithms(&[]), vec![Algorithm::Sha256]);
    }

    #[test]
    fn deduplicates_requested_algorithms() {
        let config = Config::default();
        let resolved =
            config.resolve_algorithms(&[Algorithm::Sha1, Algorithm::Md5, Algorithm::Sha1]);

        assert_eq!(resolved, vec![Algorithm::Sha1, Algorithm::Md5]);
    }

    #[test]
    fn buffer_size_is_at_least_one() {
        assert_eq!(Config::default().with_buffer_size(0).buffer_size, 1);
    }
}
