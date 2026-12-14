//! 中文字体加载。
//!
//! egui 内置字体只覆盖拉丁字符，中文会渲染成方块，因此启动时从系统字体目录
//! 找一个中文字体，作为「后备字体」追加到比例字体与等宽字体的末尾：
//! 拉丁字符仍用 egui 自带字体，中文自动回落到系统字体。

use std::sync::Arc;

use eframe::egui;

/// 字体在 egui 字体表中的键名。
const FONT_KEY: &str = "cjk-fallback";

/// 按优先级尝试的系统字体路径。
fn candidates() -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();

    // Windows：优先微软雅黑，其次黑体 / 等线 / 宋体
    if let Ok(windir) = std::env::var("WINDIR") {
        for name in [
            "msyh.ttc",
            "msyh.ttf",
            "simhei.ttf",
            "Deng.ttf",
            "simsun.ttc",
        ] {
            paths.push(format!("{windir}/Fonts/{name}"));
        }
    }

    // Linux 常见中文字体
    paths.extend(
        [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/truetype/arphic/uming.ttc",
        ]
        .map(str::to_owned),
    );

    // macOS
    paths.extend(["/System/Library/Fonts/PingFang.ttc"].map(str::to_owned));

    paths
}

/// 安装中文字体，返回实际使用的字体路径。
///
/// 找不到任何中文字体时返回 `None`，界面仍可运行（只是中文显示为方块）。
pub fn install(ctx: &egui::Context) -> Option<String> {
    for path in candidates() {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };

        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            FONT_KEY.to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );

        // 追加到末尾作为后备，避免覆盖 egui 自带的拉丁字形。
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push(FONT_KEY.to_owned());
        }

        ctx.set_fonts(fonts);
        return Some(path);
    }

    None
}
