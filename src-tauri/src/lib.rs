mod commands;
mod errors;
mod models;
mod native_capture;
mod openai;
mod storage;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    use tauri_plugin_global_shortcut::ShortcutState;

                    if event.state() == ShortcutState::Pressed {
                        commands::handle_global_shortcut(app, &shortcut.to_string(), None);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let state = storage::AppState::initialize(app.handle())?;
            app.manage(state);
            let _ = commands::register_hotkeys(app.handle());

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(true);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::toolbar_show,
            commands::capture_start,
            commands::capture_permission_status,
            commands::capture_permission_request,
            commands::capture_displays,
            commands::capture_windows,
            commands::capture_native_fullscreen,
            commands::capture_native_rect,
            commands::capture_native_window,
            commands::capture_session_start,
            commands::capture_session_cancel,
            commands::capture_session_commit_area,
            commands::capture_session_commit_window,
            commands::capture_list,
            commands::capture_update_annotations,
            commands::capture_delete,
            commands::capture_preview,
            commands::capture_export,
            commands::action_list,
            commands::action_upsert,
            commands::action_delete,
            commands::action_run,
            commands::ai_optimize,
            commands::settings_get,
            commands::settings_set,
            commands::openai_key_set,
            commands::openai_key_status,
            commands::open_system_preferences,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
