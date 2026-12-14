//! blake3 的哈希引擎适配。
//!
//! blake3 不实现 `digest::Digest`，接口形态也不同，因此单独适配，
//! 让上层仍然只面对 [`HashEngine`]。

use super::HashEngine;

/// blake3 增量哈希引擎。
pub struct Blake3Engine {
    inner: blake3::Hasher,
}

impl Blake3Engine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: blake3::Hasher::new(),
        }
    }
}

impl Default for Blake3Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl HashEngine for Blake3Engine {
    fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    fn finish(self: Box<Self>) -> Vec<u8> {
        self.inner.finalize().as_bytes().to_vec()
    }
}
