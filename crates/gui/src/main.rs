//! shell-analyzer GUI（gpui + gpui-component 0.5）。
//! 设计规范参考 ui-ux-pro-max-skill（dev\reference\ui-ux-pro-max-skill）：
//! 风格 Dark Mode (OLED) + Cybersecurity Platform / Developer Tool 色板（data/styles.csv、colors.csv 第 80/81 行），
//! 语义 token 对齐 shadcn 风格（background/foreground/primary/accent/muted/border/destructive）。

// 发布版使用 Windows 子系统，双击启动不会弹出控制台窗口；
// 调试版保留控制台，便于 `cargo run` 查看 panic 与日志。
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod assets;
mod presets;

use gpui::{
    prelude::*, px, rgb, size, App, Application, Bounds, TitlebarOptions, WindowBounds,
    WindowOptions,
};
use gpui_component::{theme::Theme, ThemeMode};

use app::AnalyzerApp;
use assets::Assets;

/// 无控制台时把启动失败原因写入临时目录，避免双击启动失败后无迹可查
fn write_startup_error(message: &str) {
    use std::io::Write;

    let path = std::env::temp_dir().join("shell-analyzer-gui-startup.log");
    let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    else {
        return;
    };
    let _ = writeln!(file, "{message}");
}

/// 应用 ui-ux-pro-max 设计 token：深色安全工具配色（OLED 深底 + 运行绿主色 + 信息蓝辅助）
fn apply_design_tokens(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let theme = Theme::global_mut(cx);
    let c = &mut theme.colors;
    // background / foreground —— OLED 深底（styles.csv: dark-mode-oled）
    c.background = rgb(0x0b0e14).into();
    c.foreground = rgb(0xe6e9f0).into();
    // 面板与边框 —— colors.csv #81 Developer Tool / IDE
    c.secondary = rgb(0x141922).into();
    c.secondary_foreground = rgb(0xc9cfdd).into();
    c.secondary_hover = rgb(0x1b2336).into();
    c.secondary_active = rgb(0x1e2936).into();
    c.border = rgb(0x262c3a).into();
    c.input = rgb(0x262c3a).into();
    // muted
    c.muted = rgb(0x1a202c).into();
    c.muted_foreground = rgb(0x8b93a7).into();
    // primary —— 运行绿（colors.csv #81 accent #22C55E；查杀/注入主操作）
    c.primary = rgb(0x22c55e).into();
    c.primary_hover = rgb(0x1e9d4e).into();
    c.primary_active = rgb(0x17924a).into();
    c.primary_foreground = rgb(0x05210f).into();
    // accent —— 信息蓝（页签选中/连接态/焦点环）
    c.accent = rgb(0x3b82f6).into();
    c.accent_foreground = rgb(0x0b1220).into();
    c.ring = rgb(0x3b82f6).into();
    c.selection = rgb(0x3b82f6).into();
    // 语义状态色：按钮底色用深一档，正文级提示用 *_light（保证深底对比度 ≥ 4.5:1）
    c.danger = rgb(0xdc2626).into();
    c.danger_hover = rgb(0xb91c1c).into();
    c.danger_active = rgb(0x991b1b).into();
    c.danger_foreground = rgb(0xffffff).into();
    c.warning = rgb(0xd97706).into();
    c.warning_hover = rgb(0xb45309).into();
    c.warning_active = rgb(0x92400e).into();
    c.warning_foreground = rgb(0x1c1407).into();
    c.success = rgb(0x16a34a).into();
    c.success_hover = rgb(0x15803d).into();
    c.success_active = rgb(0x166534).into();
    c.success_foreground = rgb(0xf0fdf4).into();
    c.info = rgb(0x0284c7).into();
    c.info_hover = rgb(0x0369a1).into();
    c.info_active = rgb(0x075985).into();
    c.info_foreground = rgb(0xf0f9ff).into();
    c.red_light = rgb(0xf87171).into();
    c.green_light = rgb(0x4ade80).into();
    c.yellow_light = rgb(0xfbbf24).into();
    c.blue_light = rgb(0x60a5fa).into();
    // 标题栏 / 侧栏 / 页签：与面板同一色阶，靠 1px 边框分层
    c.title_bar = rgb(0x141922).into();
    c.title_bar_border = rgb(0x262c3a).into();
    c.sidebar = rgb(0x0f131b).into();
    c.sidebar_foreground = rgb(0xe6e9f0).into();
    c.sidebar_border = rgb(0x262c3a).into();
    c.sidebar_accent = rgb(0x1b2336).into();
    c.tab_bar = rgb(0x0b0e14).into();
    c.tab_bar_segmented = rgb(0x141922).into();
    c.tab = gpui::transparent_black();
    c.tab_active = rgb(0x2b3548).into();
    c.tab_active_foreground = rgb(0xe6e9f0).into();
    c.tab_foreground = rgb(0x8b93a7).into();
    // 列表选中 / 悬停：选中行用蓝色底 + 左侧强调条，不只靠颜色区分
    c.list = rgb(0x0b0e14).into();
    c.list_active = rgb(0x1b3b66).into();
    c.list_active_border = rgb(0x3b82f6).into();
    c.list_hover = rgb(0x141922).into();
    c.list_head = rgb(0x141922).into();
    // 弹层与表格
    c.popover = rgb(0x141922).into();
    c.popover_foreground = rgb(0xe6e9f0).into();
    c.table_head = rgb(0x141922).into();
    c.table_head_foreground = rgb(0x8b93a7).into();
    c.group_box = rgb(0x141922).into();
    c.group_box_foreground = rgb(0xe6e9f0).into();
    // 字体：系统 UI + Consolas 等宽
    theme.mono_font_family = "Consolas".into();
    theme.mono_font_size = px(12.);
    theme.font_size = px(13.);
    theme.radius = px(4.);
}

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        gpui_component::init(cx);
        apply_design_tokens(cx);
        let bounds = Bounds::centered(None, size(px(1240.), px(800.)), cx);
        match cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("shell-analyzer-rs — Java 内存马查杀".into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                window_min_size: Some(size(px(960.), px(600.))),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| AnalyzerApp::new(window, cx));
                let view: gpui::AnyView = view.into();
                cx.new(|cx| gpui_component::Root::new(view, window, cx))
            },
        ) {
            Ok(_window) => cx.activate(true),
            Err(err) => {
                let message = format!("打开窗口失败: {err}");
                eprintln!("{message}");
                write_startup_error(&message);
                cx.quit();
            }
        }
    });
}
