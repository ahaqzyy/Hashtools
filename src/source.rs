//! 基础层：输入源读取。
//!
//! 统一「文件」与「标准输入」两种输入，并以固定大小缓冲区分块读取，
//! 保证处理大文件时内存占用恒定。

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use crate::error::{AppError, Result};
use crate::hasher::{Algorithm, HashEngine, create};

/// 命令行中用 `-` 代表标准输入。
pub const STDIN: &str = "-";

/// 是否为标准输入占位符。
#[must_use]
pub fn is_stdin(path: &Path) -> bool {
    path == Path::new(STDIN)
}

/// 面向用户展示的输入名称（标准输入显示为 `<stdin>`）。
#[must_use]
pub fn display_name(path: &Path) -> String {
    if is_stdin(path) {
        "<stdin>".to_owned()
    } else {
        path.display().to_string()
    }
}

/// 打开输入源。`-` 返回标准输入，其余按文件打开。
pub fn open(path: &Path, buffer_size: usize) -> Result<Box<dyn Read>> {
    if is_stdin(path) {
        return Ok(Box::new(io::stdin().lock()));
    }

    let file = File::open(path).map_err(|source| AppError::OpenFile {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(Box::new(BufReader::with_capacity(buffer_size, file)))
}

/// 分块读取输入，并把每块数据同时喂给所有引擎。
///
/// 一次读取即可算出多个算法的结果，避免同一输入被重复消费
/// （标准输入尤其不可重复读取）。返回读取的总字节数。
pub fn hash_reader(
    reader: &mut dyn Read,
    engines: &mut [Box<dyn HashEngine>],
    buffer_size: usize,
) -> io::Result<u64> {
    hash_reader_with_progress(reader, engines, buffer_size, |_| {})
}

/// 与 [`hash_reader`] 相同，但每读完一块就回调一次累计字节数。
///
/// 图形界面据此渲染进度条；回调在读取线程上执行，应保持轻量。
pub fn hash_reader_with_progress(
    reader: &mut dyn Read,
    engines: &mut [Box<dyn HashEngine>],
    buffer_size: usize,
    mut on_progress: impl FnMut(u64),
) -> io::Result<u64> {
    let mut buffer = vec![0_u8; buffer_size.max(1)];
    let mut total: u64 = 0;

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }

        for engine in engines.iter_mut() {
            engine.update(&buffer[..read]);
        }

        total += read as u64;
        on_progress(total);
    }

    Ok(total)
}

/// 打开文件并算出单个算法的摘要，便于测试与轻量调用。
pub fn hash_path(path: &Path, algorithm: Algorithm, buffer_size: usize) -> Result<Vec<u8>> {
    let mut engines = vec![create(algorithm)];
    let mut reader = open(path, buffer_size)?;
    hash_reader(reader.as_mut(), &mut engines, buffer_size)?;

    let engine = engines.pop().expect("引擎数组长度恒为 1");
    Ok(engine.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_in_memory_source_in_small_chunks() {
        let mut engines = vec![create(Algorithm::Sha256)];
        let mut cursor = io::Cursor::new(b"abc");

        // 缓冲区设为 2 字节，强制跨块读取。
        let bytes = hash_reader(&mut cursor, &mut engines, 2).unwrap();

        assert_eq!(bytes, 3);
        assert_eq!(
            hex::encode(engines.pop().unwrap().finish()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn stdin_placeholder_detection() {
        assert!(is_stdin(Path::new("-")));
        assert!(!is_stdin(Path::new("--")));
        assert_eq!(display_name(Path::new("-")), "<stdin>");
    }

    #[test]
    fn missing_file_reports_path() {
        let Err(err) = open(Path::new("definitely-missing.txt"), 1024) else {
            panic!("打开不存在的文件应当失败");
        };

        assert!(
            err.to_string().contains("definitely-missing.txt"),
            "错误信息应包含路径，实际为: {err}"
        );
    }
}
