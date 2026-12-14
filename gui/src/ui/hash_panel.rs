//! 「哈希计算」页签。

use std::path::PathBuf;

use eframe::egui;
use hashtools::config::Config;
use hashtools::hasher::Algorithm;

use crate::ui::{SourceKind, human_size};
use crate::worker::{self, HashResult, Job, WorkerMsg};

/// 页签状态。
pub struct HashState {
    pub kind: SourceKind,
    pub file_path: String,
    pub text: String,
    /// 与 `Algorithm::ALL` 一一对应的勾选状态。
    pub selected: Vec<bool>,
    pub results: Vec<HashResult>,
    pub error: Option<String>,
    pub job: Option<Job>,
    pub last_elapsed_ms: Option<u128>,
}

impl Default for HashState {
    fn default() -> Self {
        let default_algorithm = Config::default().default_algorithm;
        let mut selected = vec![false; Algorithm::ALL.len()];
        if let Some(index) = Algorithm::ALL.iter().position(|a| *a == default_algorithm) {
            selected[index] = true;
        }

        Self {
            kind: SourceKind::File,
            file_path: String::new(),
            text: String::new(),
            selected,
            results: Vec::new(),
            error: None,
            job: None,
            last_elapsed_ms: None,
        }
    }
}

impl HashState {
    /// 接收拖入窗口的文件。
    pub fn set_file(&mut self, path: PathBuf) {
        self.kind = SourceKind::File;
        self.file_path = path.display().to_string();
    }

    fn chosen_algorithms(&self) -> Vec<Algorithm> {
        Algorithm::ALL
            .iter()
            .zip(&self.selected)
            .filter(|(_, checked)| **checked)
            .map(|(algorithm, _)| *algorithm)
            .collect()
    }
}

/// 每帧处理后台消息。
pub fn poll(state: &mut HashState, _ctx: &egui::Context) {
    let Some(mut job) = state.job.take() else {
        return;
    };

    let (messages, closed) = job.drain();
    let mut finished = false;

    for message in messages {
        match message {
            WorkerMsg::Progress { read, total } => {
                job.read = read;
                job.total = total;
            }
            WorkerMsg::Finished(results) => {
                state.last_elapsed_ms = Some(job.elapsed_ms());
                state.results = results;
                finished = true;
            }
            WorkerMsg::Failed(error) => {
                state.error = Some(error);
                finished = true;
            }
        }
    }

    if finished {
        return;
    }

    if closed {
        state.error = Some("计算线程意外退出".to_owned());
        return;
    }

    state.job = Some(job);
}

/// 绘制页签内容。
pub fn show(ui: &mut egui::Ui, state: &mut HashState, ctx: &egui::Context) {
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        ui.label("数据源：");
        ui.selectable_value(&mut state.kind, SourceKind::File, "文件");
        ui.selectable_value(&mut state.kind, SourceKind::Text, "文本");
    });

    ui.add_space(4.0);

    match state.kind {
        SourceKind::File => {
            ui.horizontal(|ui| {
                ui.label("文件：");
                ui.add(
                    egui::TextEdit::singleline(&mut state.file_path)
                        .desired_width(520.0)
                        .hint_text("选择文件，或直接把文件拖入窗口"),
                );
                if ui.button("浏览…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title("选择要计算哈希的文件")
                        .pick_file()
                {
                    state.set_file(path);
                }
            });

            if !state.file_path.trim().is_empty() {
                match std::fs::metadata(state.file_path.trim()) {
                    Ok(meta) if meta.is_file() => {
                        ui.label(egui::RichText::new(human_size(meta.len())).weak());
                    }
                    Ok(_) => {
                        ui.colored_label(ui.visuals().error_fg_color, "该路径不是文件");
                    }
                    Err(_) => {
                        ui.colored_label(ui.visuals().error_fg_color, "文件不存在或无法访问");
                    }
                }
            }
        }
        SourceKind::Text => {
            ui.add(
                egui::TextEdit::multiline(&mut state.text)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY)
                    .hint_text("在此粘贴或输入要计算哈希的文本"),
            );
            ui.label(
                egui::RichText::new(format!("{} 字节", state.text.len()))
                    .weak()
                    .small(),
            );
        }
    }

    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.label("算法：");
        if ui.small_button("全选").clicked() {
            state
                .selected
                .iter_mut()
                .for_each(|checked| *checked = true);
        }
        if ui.small_button("仅默认").clicked() {
            let default_algorithm = Config::default().default_algorithm;
            for (index, algorithm) in Algorithm::ALL.iter().enumerate() {
                state.selected[index] = *algorithm == default_algorithm;
            }
        }
    });

    ui.horizontal_wrapped(|ui| {
        for (index, algorithm) in Algorithm::ALL.iter().enumerate() {
            let mut label = algorithm.name().to_owned();
            if algorithm.is_guomi() {
                label.push_str("（国密）");
            }
            ui.checkbox(&mut state.selected[index], label);
        }
    });

    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let running = state.job.is_some();
        if ui
            .add_enabled(!running, egui::Button::new("开始计算"))
            .clicked()
        {
            start(state, ctx);
        }

        if let Some(job) = &state.job {
            match job.fraction() {
                Some(fraction) => {
                    ui.add(
                        egui::ProgressBar::new(fraction)
                            .desired_width(220.0)
                            .show_percentage(),
                    );
                }
                None => {
                    ui.spinner();
                }
            }

            let total = job.total.map_or_else(|| "?".to_owned(), human_size);
            ui.label(egui::RichText::new(format!("{} / {}", human_size(job.read), total)).weak());
        } else if let Some(elapsed) = state.last_elapsed_ms {
            ui.label(egui::RichText::new(format!("耗时 {elapsed} ms")).weak());
        }
    });

    if let Some(error) = &state.error {
        ui.add_space(6.0);
        ui.colored_label(ui.visuals().error_fg_color, error);
    }

    if state.results.is_empty() {
        return;
    }

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.strong("结果");
        if ui.small_button("复制全部").clicked() {
            let joined = state
                .results
                .iter()
                .map(|result| format!("{}: {}", result.algorithm.name(), result.hex))
                .collect::<Vec<_>>()
                .join("\n");
            ctx.copy_text(joined);
        }
    });

    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for result in &state.results {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [72.0, 18.0],
                        egui::Label::new(egui::RichText::new(result.algorithm.name()).strong()),
                    );
                    if ui.small_button("复制").clicked() {
                        ctx.copy_text(result.hex.clone());
                    }
                    ui.add(
                        egui::Label::new(egui::RichText::new(&result.hex).monospace().size(13.0))
                            .wrap(),
                    );
                });
                ui.add_space(2.0);
            }
        });
}

/// 收集输入并启动后台计算。
fn start(state: &mut HashState, ctx: &egui::Context) {
    state.error = None;
    state.results.clear();
    state.last_elapsed_ms = None;

    let algorithms = state.chosen_algorithms();
    if algorithms.is_empty() {
        state.error = Some("请至少选择一个算法".to_owned());
        return;
    }

    let source = match state.kind {
        SourceKind::File => {
            let path = state.file_path.trim();
            if path.is_empty() {
                state.error = Some("请先选择文件".to_owned());
                return;
            }
            worker::Source::File(PathBuf::from(path))
        }
        SourceKind::Text => {
            if state.text.is_empty() {
                state.error = Some("请输入要计算的文本".to_owned());
                return;
            }
            worker::Source::Text(state.text.clone())
        }
    };

    state.job = Some(Job::spawn(ctx, source, algorithms));
}
