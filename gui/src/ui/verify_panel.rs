//! 「哈希校验」页签。

use std::path::PathBuf;

use eframe::egui;
use hashtools::hasher::Algorithm;

use crate::ui::{SourceKind, human_size};
use crate::worker::{self, Job, WorkerMsg};

/// 校验结果。
pub struct Outcome {
    pub ok: bool,
    pub algorithm: Algorithm,
    pub expected: String,
    pub actual: String,
    pub elapsed_ms: u128,
}

/// 页签状态。
pub struct VerifyState {
    pub kind: SourceKind,
    pub file_path: String,
    pub text: String,
    pub expected: String,
    /// `None` 表示按哈希长度自动推断。
    pub algorithm: Option<Algorithm>,
    pub outcome: Option<Outcome>,
    pub error: Option<String>,
    pub job: Option<Job>,
}

impl Default for VerifyState {
    fn default() -> Self {
        Self {
            kind: SourceKind::File,
            file_path: String::new(),
            text: String::new(),
            expected: String::new(),
            algorithm: None,
            outcome: None,
            error: None,
            job: None,
        }
    }
}

impl VerifyState {
    /// 接收拖入窗口的文件。
    pub fn set_file(&mut self, path: PathBuf) {
        self.kind = SourceKind::File;
        self.file_path = path.display().to_string();
    }
}

/// 每帧处理后台消息。
pub fn poll(state: &mut VerifyState, _ctx: &egui::Context) {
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
                if let Some(result) = results.into_iter().next() {
                    let expected = state.expected.trim().to_ascii_lowercase();
                    let ok = result.hex.eq_ignore_ascii_case(&expected);
                    state.outcome = Some(Outcome {
                        ok,
                        algorithm: result.algorithm,
                        expected,
                        actual: result.hex,
                        elapsed_ms: job.elapsed_ms(),
                    });
                }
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
pub fn show(ui: &mut egui::Ui, state: &mut VerifyState, ctx: &egui::Context) {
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
                        .hint_text("选择待校验的文件，或直接把文件拖入窗口"),
                );
                if ui.button("浏览…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title("选择待校验的文件")
                        .pick_file()
                {
                    state.set_file(path);
                }
            });

            if !state.file_path.trim().is_empty()
                && let Ok(meta) = std::fs::metadata(state.file_path.trim())
            {
                ui.label(egui::RichText::new(human_size(meta.len())).weak());
            }
        }
        SourceKind::Text => {
            ui.add(
                egui::TextEdit::multiline(&mut state.text)
                    .desired_rows(5)
                    .desired_width(f32::INFINITY)
                    .hint_text("在此粘贴待校验的文本"),
            );
        }
    }

    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.label("期望哈希：");
        ui.add(
            egui::TextEdit::singleline(&mut state.expected)
                .desired_width(560.0)
                .font(egui::TextStyle::Monospace)
                .hint_text("粘贴十六进制哈希值，大小写不敏感"),
        );
    });

    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.label("算法：");
        let selected_text = match state.algorithm {
            Some(algorithm) => algorithm.name().to_owned(),
            None => "自动推断".to_owned(),
        };

        egui::ComboBox::from_id_salt("verify-algorithm")
            .selected_text(selected_text)
            .width(160.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.algorithm, None, "自动推断");
                for algorithm in Algorithm::ALL {
                    let label = if algorithm.is_guomi() {
                        format!("{}（国密）", algorithm.name())
                    } else {
                        algorithm.name().to_owned()
                    };
                    ui.selectable_value(&mut state.algorithm, Some(algorithm), label);
                }
            });

        if state.algorithm.is_none() {
            let hint = match Algorithm::from_digest_len(state.expected.trim().len() / 2) {
                Some(algorithm) => format!("按长度推断为 {}", algorithm.name()),
                None => "长度不足以推断，请手动选择".to_owned(),
            };
            ui.label(egui::RichText::new(hint).weak().small());
        }
    });

    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let running = state.job.is_some();
        if ui
            .add_enabled(!running, egui::Button::new("开始校验"))
            .clicked()
        {
            start(state, ctx);
        }
        if state.job.is_some() {
            ui.spinner();
            ui.label(egui::RichText::new("正在读取…").weak());
        }
    });

    if let Some(error) = &state.error {
        ui.add_space(6.0);
        ui.colored_label(ui.visuals().error_fg_color, error);
    }

    let Some(outcome) = &state.outcome else {
        return;
    };

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);

    if outcome.ok {
        ui.label(
            egui::RichText::new(format!("校验通过（{}）", outcome.algorithm))
                .size(16.0)
                .strong()
                .color(egui::Color32::from_rgb(0x2f, 0x9e, 0x44)),
        );
    } else {
        ui.label(
            egui::RichText::new(format!("校验失败（{}）", outcome.algorithm))
                .size(16.0)
                .strong()
                .color(ui.visuals().error_fg_color),
        );
    }

    ui.add_space(6.0);

    egui::Grid::new("verify-outcome")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(egui::RichText::new("期望").weak());
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&outcome.expected)
                        .monospace()
                        .size(13.0),
                )
                .wrap(),
            );
            ui.end_row();

            ui.label(egui::RichText::new("实际").weak());
            ui.add(
                egui::Label::new(egui::RichText::new(&outcome.actual).monospace().size(13.0))
                    .wrap(),
            );
            ui.end_row();

            ui.label(egui::RichText::new("耗时").weak());
            ui.label(format!("{} ms", outcome.elapsed_ms));
            ui.end_row();
        });
}

/// 收集输入并启动后台计算。
fn start(state: &mut VerifyState, ctx: &egui::Context) {
    state.error = None;
    state.outcome = None;

    let expected = state.expected.trim().to_ascii_lowercase();
    if expected.is_empty() || !expected.chars().all(|ch| ch.is_ascii_hexdigit()) {
        state.error = Some("期望哈希必须是十六进制字符串".to_owned());
        return;
    }

    let algorithm = match state.algorithm {
        Some(algorithm) => algorithm,
        None => match Algorithm::from_digest_len(expected.len() / 2) {
            Some(algorithm) => algorithm,
            None => {
                state.error = Some(format!(
                    "无法根据 {} 位哈希推断算法，请手动选择",
                    expected.len()
                ));
                return;
            }
        },
    };

    if expected.len() != algorithm.hex_len() {
        state.error = Some(format!(
            "{} 需要 {} 位十六进制字符，当前为 {} 位",
            algorithm.name(),
            algorithm.hex_len(),
            expected.len()
        ));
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
                state.error = Some("请输入待校验的文本".to_owned());
                return;
            }
            worker::Source::Text(state.text.clone())
        }
    };

    state.job = Some(Job::spawn(ctx, source, vec![algorithm]));
}
