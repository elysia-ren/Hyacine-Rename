// main.rs —— 入口：WebView 前端宿主（wry/tao）+ Aine(D16) 引擎单进程直连
// HYACINE_UI_SELFTEST=1 时跑脚本化端到端（引擎 + AI 协议），不开窗口。
// release = Windows GUI 子系统（无命令行窗口）；debug 保留控制台便于自检输出
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod engine;
mod jscript;
mod selftest;
mod state;

use crate::state::{EngineEvent, HostState};
use std::sync::mpsc;
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

// 应用窗口/任务栏图标（来自品牌图 hyacine.png）
fn app_icon() -> Option<tao::window::Icon> {
    let bytes = include_bytes!("../../assets/icons/hyacine.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = (img.width(), img.height());
    Some(tao::window::Icon::from_rgba(img.into_raw(), w, h).ok()?)
}

fn main() {
    if std::env::var("HYACINE_UI_SELFTEST").is_ok() {
        let pass = selftest::run();
        println!("SELFTEST: {}", if pass { "PASS" } else { "FAIL" });
        std::process::exit(if pass { 0 } else { 1 });
    }

    let event_loop = tao::event_loop::EventLoopBuilder::<EngineEvent>::with_user_event().build();
    let proxy: EventLoopProxy<EngineEvent> = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("Hyacine Rename")
        .with_inner_size(tao::dpi::LogicalSize::new(1180.0, 760.0))
        .with_window_icon(app_icon())
        // 窗口底色 = 皮肤底色：WebView2 合成面销毁瞬间露出的就是这层，
        // 不设则闪默认白（全屏时表现为整屏黑里一块白）
        .with_background_color((246, 243, 247, 255))
        .build(&event_loop)
        .expect("窗口创建失败");

    let state = std::sync::Arc::new(std::sync::Mutex::new(HostState::new()));

    let html = include_str!("../webui/index.html").to_string();
    // WebView2 用户数据目录：必须可写——默认会落在 exe 旁，装进 Program Files 即闪退
    let web_data = state::data_dir().join("WebView2");
    let _ = std::fs::create_dir_all(&web_data);
    let mut web_context = wry::WebContext::new(Some(web_data));

    let ipc_proxy = proxy.clone();
    let ipc_state = std::sync::Arc::clone(&state);
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        // WebView2 合成层底色：页面自身背景之外，销毁/重绘瞬间露出的是这层
        .with_background_color((246, 243, 247, 255))
        .with_html(html)
        .with_ipc_handler(move |req| {
            // JS → Rust：工作线程执行命令，结果经 proxy 回事件循环（主线程 evaluate_script）
            let msg = req.body().clone();
            let proxy = ipc_proxy.clone();
            let st = std::sync::Arc::clone(&ipc_state);
            std::thread::spawn(move || {
                // 引擎 panic 不再静默：catch_unwind 转为页面错误事件
                let result =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| state::dispatch(&st, &msg)));
                match result {
                    Ok(Some(ev)) => {
                        let _ = proxy.send_event(ev);
                    }
                    Ok(None) => {}
                    Err(p) => {
                        let text = p
                            .downcast_ref::<String>()
                            .map(String::as_str)
                            .or_else(|| p.downcast_ref::<&str>().copied())
                            .unwrap_or("引擎内部错误")
                            .to_string();
                        let js = serde_json::to_string(&format!("引擎异常：{}", text))
                            .unwrap_or_else(|_| "\"引擎异常\"".into());
                        let _ = proxy.send_event(EngineEvent::Eval(format!(
                            "window.__engineEvent && window.__engineEvent({{event:\"error\",message:{}}})",
                            js
                        )));
                    }
                }
            });
        })
        .build(&window)
        .expect("WebView 创建失败（需 WebView2 运行时）");

    // 环境变量预置（截图/演示驱动用）：预填路径自动加载 + 初始打开 AI 面板
    if let (Ok(root), Ok(_)) = (
        std::env::var("HYACINE_UI_ROOT"),
        std::env::var("HYACINE_UI_AUTODEMO"),
    ) {
        let st = std::sync::Arc::clone(&state);
        let p = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(600));
            let root_json = if root.starts_with('[') { root.clone() } else { serde_json::to_string(&root).unwrap() };
            if let Some(ev) = state::dispatch(&st, &format!("{{\"cmd\":\"load\",\"root\":{}}}", root_json)) {
                // 自动加载响应转储（诊断用：HYACINE_UI_DUMP=1）
                if std::env::var("HYACINE_UI_DUMP").is_ok() {
                    if let EngineEvent::Eval(resp) = &ev {
                        let dump = std::path::PathBuf::from(std::env::var("TEMP").unwrap_or_else(|_| ".".into()))
                            .join("hyacine_dump.json");
                        let _ = std::fs::write(&dump, resp);
                    }
                }
                let _ = p.send_event(ev);
            }
        });
    }
    if std::env::var("HYACINE_UI_OPEN_AI").is_ok() {
        let _ = webview.evaluate_script("window.__uiToggleAi && window.__uiToggleAi(true)");
    }
    if std::env::var("HYACINE_UI_OPEN_SETTINGS").is_ok() {
        let _ = webview.evaluate_script(
            "setTimeout(()=>{window.__uiOpenSettings&&window.__uiOpenSettings();window.__settingsQueried||(window.__settingsQueried=true,window.ipc&&window.ipc.postMessage(JSON.stringify({cmd:'settings_get'})));},700)",
        );
    }

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // 顶栏 × / 任务栏关闭 / Alt+F4 → 退出（tao 需显式响应 CloseRequested）
            // 先隐藏窗口再退出：隐藏后不再重绘，销毁 WebView2 时不会闪白
            tao::event::Event::WindowEvent {
                event: tao::event::WindowEvent::CloseRequested,
                ..
            } => {
                window.set_visible(false);
                *control_flow = ControlFlow::Exit;
            }
            tao::event::Event::UserEvent(EngineEvent::Eval(script)) => {
                if let Err(e) = webview.evaluate_script(&script) {
                    eprintln!("evaluate_script 失败: {}", e);
                }
            }
            _ => {}
        }
    });
}
