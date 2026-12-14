// 告诉链接器把产物标记为 Windows GUI 子系统：双击时系统不再分配控制台窗口。
// 仅对 release 生效，debug 构建仍保留控制台，方便看日志与 panic 回溯。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! HashTools 图形界面入口（egui / eframe）。
//!
//! 与命令行版共用 `hashtools` 核心库：这里只负责界面与线程调度，
//! 哈希计算、流式读取、错误定义全部来自库层。

mod app;
mod fonts;
mod ui;
mod worker;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 760.0])
            .with_min_inner_size([780.0, 560.0])
            .with_title("网信取证工具 HashTools"),
        ..Default::default()
    };

    let result = eframe::run_native(
        "网信取证工具 HashTools",
        options,
        Box::new(|cc| Ok(Box::new(app::HashToolsApp::new(cc)))),
    );

    // 窗口化模式下没有控制台可打印，启动失败必须用弹窗告知，否则表现为「双击没反应」。
    if let Err(error) = &result {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("HashTools 启动失败")
            .set_description(format!("无法创建窗口：{error}"))
            .show();
    }

    result
}
