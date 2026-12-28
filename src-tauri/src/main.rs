#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::*;
use tauri::utils::config::{AppDirectoriesOverride, AppDirectoryOverrides};
use tauri::{Emitter, Manager};

fn app_context() -> tauri::Context<tauri::Wry> {
    let mut context = tauri::generate_context!();
    // Set the native title before Tauri creates the first window.
    for window in &mut context.config_mut().app.windows {
        if window.label == "main" {
            window.title = format!("{} v{}", window.title, dahagorae_core::DISPLAY_VERSION);
        }
    }
    context
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "--admin-worker") {
        std::process::exit(win_adapter::admin::admin_worker(&args));
    }
    let mut context = app_context();
    if context.config().app.app_directories_override.is_none()
        && let Some(profile) = win_adapter::previous_webview_profile(&context.config().identifier)
    {
        context.config_mut().app.app_directories_override =
            Some(AppDirectoriesOverride::Directories(AppDirectoryOverrides {
                local_data: Some(profile),
                ..Default::default()
            }));
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .manage(Desktop::load())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.state::<Desktop>().protect_close()
            {
                api.prevent_close();
                let _ = window.emit("close-blocked", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            detect_pc,
            lookup_drivers,
            settings_view,
            preview_finish,
            list_backups,
            preview_restore,
            discard_preview,
            commit_finish,
            scan_apps,
            review_installations,
            run_queue,
            cancel_work,
            shipping_card,
            copy_card,
            open_driver,
            open_tool
        ])
        .run(context)
        .expect("다하고래 초기화 실패");
}

#[test]
fn native_title_includes_hotfix_without_changing_package_version() {
    let context = app_context();
    let config = context.config();
    assert_eq!(config.version.as_deref(), Some("0.3.1"));
    assert_eq!(context.package_info().version.to_string(), "0.3.1");
    let main = config
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .unwrap();
    assert_eq!(main.title, "다하고래 v0.3.1 HF4");
}
