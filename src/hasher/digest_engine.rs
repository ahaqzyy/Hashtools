//! 适配 `digest` 生态（md-5 / sha1 / sha2）的哈希引擎。

use digest::Digest;

use super::HashEngine;

/// 对任意 [`Digest`] 实现的通用包装。
pub struct DigestEngine<D: Digest> {
    inner: D,
}

impl<D: Digest> DigestEngine<D> {
    pub fn new(inner: D) -> Self {
        Self { inner }
    }
}

impl<D: Digest> HashEngine for DigestEngine<D> {
    fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    fn finish(self: Box<Self>) -> Vec<u8> {
        self.inner.finalize().to_vec()
    }
}
