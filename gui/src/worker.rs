//! 后台计算线程。
//!
//! 大文件哈希不能放在 UI 线程上做，否则窗口会卡死。这里把计算丢到独立线程，
//! 通过 channel 回传进度与结果，UI 每帧 `try_recv` 非阻塞地取消息。

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use eframe::egui;
use hashtools::config::DEFAULT_BUFFER_SIZE;
use hashtools::hasher::{Algorithm, HashEngine, create};
use hashtools::source;

/// 待计算的数据源。
pub enum Source {
    /// 磁盘文件，按块流式读取。
    File(PathBuf),
    /// 内存中的文本，直接喂给引擎。
    Text(String),
}

/// 一条哈希结果。
#[derive(Debug, Clone)]
pub struct HashResult {
    pub algorithm: Algorithm,
    pub hex: String,
}

/// 后台线程回传的消息。
pub enum WorkerMsg {
    Progress { read: u64, total: Option<u64> },
    Finished(Vec<HashResult>),
    Failed(String),
}

/// 计算任务的句柄，由 UI 侧持有。
pub struct Job {
    rx: Receiver<WorkerMsg>,
    pub read: u64,
    pub total: Option<u64>,
    started: Instant,
}

impl Job {
    /// 启动后台计算。
    pub fn spawn(ctx: &egui::Context, source: Source, algorithms: Vec<Algorithm>) -> Self {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();

        std::thread::spawn(move || {
            run(&tx, &ctx, source, &algorithms);
            ctx.request_repaint();
        });

        Self {
            rx,
            read: 0,
            total: None,
            started: Instant::now(),
        }
    }

    /// 非阻塞取走当前所有消息，第二个返回值表示发送端是否已关闭。
    pub fn drain(&mut self) -> (Vec<WorkerMsg>, bool) {
        let mut messages = Vec::new();
        loop {
            match self.rx.try_recv() {
                Ok(message) => messages.push(message),
                Err(mpsc::TryRecvError::Empty) => return (messages, false),
                Err(mpsc::TryRecvError::Disconnected) => return (messages, true),
            }
        }
    }

    /// 已运行时长（毫秒）。
    #[must_use]
    pub fn elapsed_ms(&self) -> u128 {
        self.started.elapsed().as_millis()
    }

    /// 进度比例；总大小未知时返回 `None`。
    #[must_use]
    pub fn fraction(&self) -> Option<f32> {
        let total = self.total.filter(|total| *total > 0)?;
        Some((self.read as f32 / total as f32).clamp(0.0, 1.0))
    }
}

/// 线程主体：计算全部算法的摘要并回传。
fn run(tx: &Sender<WorkerMsg>, ctx: &egui::Context, source: Source, algorithms: &[Algorithm]) {
    let mut engines: Vec<Box<dyn HashEngine>> =
        algorithms.iter().map(|algo| create(*algo)).collect();

    let outcome = match source {
        Source::Text(text) => {
            for engine in engines.iter_mut() {
                engine.update(text.as_bytes());
            }
            let size = text.len() as u64;
            let _ = tx.send(WorkerMsg::Progress {
                read: size,
                total: Some(size),
            });
            Ok(())
        }
        Source::File(path) => hash_file(tx, ctx, &path, &mut engines),
    };

    if let Err(message) = outcome {
        let _ = tx.send(WorkerMsg::Failed(message));
        return;
    }

    let results = algorithms
        .iter()
        .zip(engines)
        .map(|(algorithm, engine)| HashResult {
            algorithm: *algorithm,
            hex: hex::encode(engine.finish()),
        })
        .collect();

    let _ = tx.send(WorkerMsg::Finished(results));
}

/// 流式读取文件并回调进度。
fn hash_file(
    tx: &Sender<WorkerMsg>,
    ctx: &egui::Context,
    path: &Path,
    engines: &mut [Box<dyn HashEngine>],
) -> Result<(), String> {
    let total = std::fs::metadata(path).ok().map(|meta| meta.len());
    let mut reader = source::open(path, DEFAULT_BUFFER_SIZE).map_err(|err| err.to_string())?;

    // 进度消息做节流：百分比变化或每 4 MiB 才发一次，避免刷爆 channel。
    let mut last_percent: i64 = -1;
    let mut last_sent: u64 = 0;

    source::hash_reader_with_progress(reader.as_mut(), engines, DEFAULT_BUFFER_SIZE, |read| {
        let percent = match total {
            Some(total) if total > 0 => (read as f64 / total as f64 * 100.0) as i64,
            _ => -1,
        };

        let due = percent != last_percent || read - last_sent >= 4 * 1024 * 1024;
        if due {
            last_percent = percent;
            last_sent = read;
            let _ = tx.send(WorkerMsg::Progress { read, total });
            ctx.request_repaint();
        }
    })
    .map_err(|err| err.to_string())?;

    let _ = tx.send(WorkerMsg::Progress {
        read: total.unwrap_or(0),
        total,
    });

    Ok(())
}
