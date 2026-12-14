//! 领域层：哈希算法抽象。
//!
//! 这一层只关心「有哪些算法」和「怎么增量喂数据」，不关心命令行、文件或输出格式。
//! 新增算法只需两步：在 [`Algorithm`] 中加一个变体，在 [`create`] 中接上对应引擎。

mod blake_engine;
mod digest_engine;

use std::fmt;
use std::str::FromStr;

use digest::Digest;

use crate::error::AppError;

pub use blake_engine::Blake3Engine;
pub use digest_engine::DigestEngine;

/// 支持的哈希算法。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Algorithm {
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    /// 国密 SM3（GB/T 32905-2016），输出 256 位。
    Sm3,
    Blake3,
}

impl Algorithm {
    /// 全部算法，供 `list` 子命令与测试遍历。
    pub const ALL: [Algorithm; 8] = [
        Algorithm::Md5,
        Algorithm::Sha1,
        Algorithm::Sha224,
        Algorithm::Sha256,
        Algorithm::Sha384,
        Algorithm::Sha512,
        Algorithm::Sm3,
        Algorithm::Blake3,
    ];

    /// 命令行中使用的规范名称。
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Algorithm::Md5 => "md5",
            Algorithm::Sha1 => "sha1",
            Algorithm::Sha224 => "sha224",
            Algorithm::Sha256 => "sha256",
            Algorithm::Sha384 => "sha384",
            Algorithm::Sha512 => "sha512",
            Algorithm::Sm3 => "sm3",
            Algorithm::Blake3 => "blake3",
        }
    }

    /// 摘要字节长度。
    #[must_use]
    pub const fn digest_len(self) -> usize {
        match self {
            Algorithm::Md5 => 16,
            Algorithm::Sha1 => 20,
            Algorithm::Sha224 => 28,
            Algorithm::Sha256 | Algorithm::Sm3 | Algorithm::Blake3 => 32,
            Algorithm::Sha384 => 48,
            Algorithm::Sha512 => 64,
        }
    }

    /// 摘要的十六进制字符长度。
    #[must_use]
    pub const fn hex_len(self) -> usize {
        self.digest_len() * 2
    }

    /// 是否为国密算法。
    #[must_use]
    pub const fn is_guomi(self) -> bool {
        matches!(self, Algorithm::Sm3)
    }

    /// 按摘要字节长度反推算法。
    ///
    /// 注意：sha256、sm3 与 blake3 摘要长度相同（32 字节），这里优先返回 sha256；
    /// 需要其余两者时请显式指定 `--algorithm sm3` / `--algorithm blake3`。
    #[must_use]
    pub fn from_digest_len(len: usize) -> Option<Self> {
        match len {
            16 => Some(Algorithm::Md5),
            20 => Some(Algorithm::Sha1),
            28 => Some(Algorithm::Sha224),
            32 => Some(Algorithm::Sha256),
            48 => Some(Algorithm::Sha384),
            64 => Some(Algorithm::Sha512),
            _ => None,
        }
    }
}

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Algorithm {
    type Err = AppError;

    /// 解析算法名，忽略大小写、空格与连字符（`SHA-256` 等价于 `sha256`）。
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let normalized = input.trim().to_ascii_lowercase().replace(['-', '_'], "");

        match normalized.as_str() {
            "md5" => Ok(Algorithm::Md5),
            "sha1" => Ok(Algorithm::Sha1),
            "sha224" => Ok(Algorithm::Sha224),
            "sha256" => Ok(Algorithm::Sha256),
            "sha384" => Ok(Algorithm::Sha384),
            "sha512" => Ok(Algorithm::Sha512),
            // `gm3` / `sm3-256` 之类写法也接受，方便按国密习惯输入。
            "sm3" | "gm3" => Ok(Algorithm::Sm3),
            "blake3" | "b3" => Ok(Algorithm::Blake3),
            _ => Err(AppError::UnknownAlgorithm(input.trim().to_owned())),
        }
    }
}

/// 增量哈希引擎。
///
/// 用 trait 而不是枚举直接分派，是为了让「digest 家族」和「blake3」这类
/// API 形态不同的实现共用同一套流式读取逻辑。
pub trait HashEngine {
    /// 喂入一段数据。
    fn update(&mut self, data: &[u8]);

    /// 结束计算并取出摘要字节。
    fn finish(self: Box<Self>) -> Vec<u8>;
}

/// 根据算法创建对应的哈希引擎。
#[must_use]
pub fn create(algorithm: Algorithm) -> Box<dyn HashEngine> {
    match algorithm {
        Algorithm::Md5 => Box::new(DigestEngine::new(md5::Md5::new())),
        Algorithm::Sha1 => Box::new(DigestEngine::new(sha1::Sha1::new())),
        Algorithm::Sha224 => Box::new(DigestEngine::new(sha2::Sha224::new())),
        Algorithm::Sha256 => Box::new(DigestEngine::new(sha2::Sha256::new())),
        Algorithm::Sha384 => Box::new(DigestEngine::new(sha2::Sha384::new())),
        Algorithm::Sha512 => Box::new(DigestEngine::new(sha2::Sha512::new())),
        Algorithm::Sm3 => Box::new(DigestEngine::new(sm3::Sm3::new())),
        Algorithm::Blake3 => Box::new(Blake3Engine::new()),
    }
}

/// 一次性计算字节切片的摘要，主要给测试和后续扩展使用。
#[must_use]
pub fn digest_of(algorithm: Algorithm, data: &[u8]) -> Vec<u8> {
    let mut engine = create(algorithm);
    engine.update(data);
    engine.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_accepts_alias_and_case() {
        assert_eq!("SHA-256".parse::<Algorithm>().unwrap(), Algorithm::Sha256);
        assert_eq!(" Blake3 ".parse::<Algorithm>().unwrap(), Algorithm::Blake3);
        assert_eq!("SM3".parse::<Algorithm>().unwrap(), Algorithm::Sm3);
        assert_eq!("gm3".parse::<Algorithm>().unwrap(), Algorithm::Sm3);
        assert!("sha3".parse::<Algorithm>().is_err());
    }

    #[test]
    fn known_vectors() {
        assert_eq!(
            hex::encode(digest_of(Algorithm::Md5, b"abc")),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            hex::encode(digest_of(Algorithm::Sha1, b"abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            hex::encode(digest_of(Algorithm::Sha256, b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex::encode(digest_of(Algorithm::Blake3, b"abc")),
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
    }

    /// SM3 标准测试向量，取自 GB/T 32905-2016 附录 A。
    #[test]
    fn sm3_standard_vectors() {
        assert_eq!(
            hex::encode(digest_of(Algorithm::Sm3, b"abc")),
            "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
        );

        // 第二组：输入为 "abcd" 重复 16 次（共 64 字节）。
        assert_eq!(
            hex::encode(digest_of(Algorithm::Sm3, "abcd".repeat(16).as_bytes())),
            "debe9ff92275b8a138604889c18e5a4d6fdb70e5387e5765293dcba39c0c5732"
        );
    }

    #[test]
    fn only_sm3_is_guomi() {
        for algorithm in Algorithm::ALL {
            assert_eq!(algorithm.is_guomi(), algorithm == Algorithm::Sm3);
        }
    }

    #[test]
    fn digest_len_matches_hex_len() {
        for algorithm in Algorithm::ALL {
            assert_eq!(algorithm.hex_len(), algorithm.digest_len() * 2);
        }
    }
}
