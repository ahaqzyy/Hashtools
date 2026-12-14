//! 应用状态与主循环。
//!
//! egui 0.38 起 `eframe::App` 提供的是 `ui(&mut self, ui, frame)`：框架交给应用一个
//! 根 `Ui`，面板（`TopBottomPanel` / `CentralPanel`）都在这个 `Ui` 上挂载。

use std::path::PathBuf;

use eframe::egui;

use crate::fonts;
use crate::ui::{hash_panel, verify_panel};

/// 当前页签。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Hash,
    Verify,
}

/// 应用根状态。
pub struct HashToolsApp {
    tab: Tab,
    dark: bool,
    hash: hash_panel::HashState,
    verify: verify_panel::VerifyState,
    /// 实际加载到的中文字体路径，用于界面提示与排错。
    font_path: Option<String>,
}

impl HashToolsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let font_path = fonts::install(&cc.egui_ctx);
        cc.egui_ctx.set_visuals(egui::Visuals::light());

        Self {
            tab: Tab::Hash,
            dark: false,
            hash: hash_panel::HashState::default(),
            verify: verify_panel::VerifyState::default(),
            font_path,
        }
    }

    /// 处理拖入窗口的文件，按当前页签填入。
    fn accept_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Option<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .next()
        });

        let Some(path) = dropped else {
            return;
        };

        match self.tab {
            Tab::Hash => self.hash.set_file(path),
            Tab::Verify => self.verify.set_file(path),
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top-bar").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading("HashTools");
                ui.label(
                    egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                        .weak()
                        .small(),
                );

                ui.add_space(16.0);
                ui.selectable_value(&mut self.tab, Tab::Hash, "哈希计算");
                ui.selectable_value(&mut self.tab, Tab::Verify, "哈希校验");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.dark { "浅色" } else { "深色" };
                    if ui.button(label).clicked() {
                        self.dark = !self.dark;
                        ui.ctx().set_visuals(if self.dark {
                            egui::Visuals::dark()
                        } else {
                            egui::Visuals::light()
                        });
                    }

                    if self.font_path.is_none() {
                        ui.colored_label(ui.visuals().warn_fg_color, "未找到中文字体");
                    }
                });
            });
            ui.add_space(6.0);
        });
    }
}

impl eframe::App for HashToolsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        self.accept_dropped_files(&ctx);
        hash_panel::poll(&mut self.hash, &ctx);
        verify_panel::poll(&mut self.verify, &ctx);

        self.top_bar(ui);

        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Hash => hash_panel::show(ui, &mut self.hash, &ctx),
            Tab::Verify => verify_panel::show(ui, &mut self.verify, &ctx),
        });
    }
}
