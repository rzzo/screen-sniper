use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    sync::{Mutex, OnceLock},
    time::Duration,
};

use anyhow::Context;
use base64::Engine;
use chrono::Utc;
use image::ImageFormat;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Position, Size, State,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use crate::{
    errors::{AppError, AppResult},
    models::{
        Action, ActionInput, ActionRunResult, AIOptimizeInput, AIOptimizeOutput, AnnotationDoc,
        AppSettings, AppSettingsPatch, CapturePage, CapturePermissionRequestResult,
        CapturePermissionStatus, CaptureRect, CaptureRecord, CaptureResult, CaptureSessionStartResult,
        DisplayInfo, ExportOptions, ExportResult, WindowCandidate,
    },
    native_capture, openai,
    storage::AppState,
};

const PRE_CAPTURE_HIDE_DELAY_MS: u64 = 120;

#[derive(Debug, Clone)]
struct WindowFrame {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[derive(Debug, Clone)]
struct CaptureSessionRuntime {
    id: String,
    mode: String,
    overlays: Vec<String>,
    previous_main_frame: Option<WindowFrame>,
    anchor_display_id: Option<u32>,
}

fn capture_sessions() -> &'static Mutex<HashMap<String, CaptureSessionRuntime>> {
    static STORE: OnceLock<Mutex<HashMap<String, CaptureSessionRuntime>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn set_capture_session_content_protection(app: &AppHandle, overlays: &[String], protected: bool) {
    if let Some(main_window) = app.get_webview_window("main") {
        let _ = main_window.set_content_protected(protected);
    }

    for label in overlays {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.set_content_protected(protected);
        }
    }
}

#[tauri::command]
pub fn toolbar_show(app: AppHandle) -> Result<(), String> {
    toolbar_show_impl(&app).map_err(|error| error.to_string())
}

fn toolbar_show_impl(app: &AppHandle) -> AppResult<()> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| AppError::NotFound("main window".to_string()))?;

    window
        .show()
        .map_err(|error| AppError::Operation(format!("failed to show window: {error}")))?;
    window
        .set_focus()
        .map_err(|error| AppError::Operation(format!("failed to focus window: {error}")))?;

    Ok(())
}

#[tauri::command]
pub fn capture_start(
    app: AppHandle,
    state: State<AppState>,
    mode: String,
) -> Result<CaptureResult, String> {
    capture_start_impl(&app, &state, &mode).map_err(|error| error.to_string())
}

fn capture_start_impl(_app: &AppHandle, state: &State<AppState>, mode: &str) -> AppResult<CaptureResult> {
    match mode {
        "fullscreen" => capture_native_fullscreen_impl(state, None),
        "area" | "window" => Err(AppError::InvalidInput(format!(
            "interactive {mode} capture must use capture_session_start"
        ))),
        other => Err(AppError::InvalidInput(format!("invalid capture mode: {other}"))),
    }
}

#[tauri::command]
pub fn capture_permission_status() -> Result<CapturePermissionStatus, String> {
    Ok(native_capture::permission_status())
}

#[tauri::command]
pub fn capture_permission_request() -> Result<CapturePermissionRequestResult, String> {
    Ok(native_capture::permission_request())
}

#[tauri::command]
pub fn capture_displays() -> Result<Vec<DisplayInfo>, String> {
    native_capture::displays().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn capture_windows() -> Result<Vec<WindowCandidate>, String> {
    let displays = native_capture::displays().map_err(|error| error.to_string())?;
    native_capture::windows(&displays).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn capture_native_fullscreen(
    state: State<AppState>,
    display_id: Option<u32>,
) -> Result<CaptureResult, String> {
    capture_native_fullscreen_impl(&state, display_id).map_err(|error| error.to_string())
}

fn capture_native_fullscreen_impl(
    state: &State<AppState>,
    display_id: Option<u32>,
) -> AppResult<CaptureResult> {
    let image = native_capture::capture_fullscreen(display_id)?;
    persist_capture_image(state, image)
}

#[tauri::command]
pub fn capture_native_rect(
    state: State<AppState>,
    display_id: u32,
    rect: CaptureRect,
) -> Result<CaptureResult, String> {
    capture_native_rect_impl(&state, display_id, &rect).map_err(|error| error.to_string())
}

fn capture_native_rect_impl(
    state: &State<AppState>,
    display_id: u32,
    rect: &CaptureRect,
) -> AppResult<CaptureResult> {
    let image = native_capture::capture_rect(display_id, rect)?;
    persist_capture_image(state, image)
}

#[tauri::command]
pub fn capture_native_window(state: State<AppState>, window_id: u32) -> Result<CaptureResult, String> {
    capture_native_window_impl(&state, window_id).map_err(|error| error.to_string())
}

fn capture_native_window_impl(state: &State<AppState>, window_id: u32) -> AppResult<CaptureResult> {
    let image = native_capture::capture_window(window_id)?;
    persist_capture_image(state, image)
}

#[tauri::command]
pub fn capture_session_start(
    app: AppHandle,
    _state: State<AppState>,
    mode: String,
) -> Result<CaptureSessionStartResult, String> {
    capture_session_start_impl(&app, &mode).map_err(|error| error.to_string())
}

fn capture_session_start_impl(app: &AppHandle, mode: &str) -> AppResult<CaptureSessionStartResult> {
    if mode != "area" && mode != "window" {
        return Err(AppError::InvalidInput(format!(
            "capture_session_start only supports area/window modes, got: {mode}"
        )));
    }

    let displays = native_capture::displays()?;
    if displays.is_empty() {
        return Err(AppError::Operation("no active displays available".to_string()));
    }

    let session_id = uuid::Uuid::new_v4().to_string();
    let main_window = app
        .get_webview_window("main")
        .ok_or_else(|| AppError::NotFound("main window".to_string()))?;

    let previous_main_frame = snapshot_window_frame(&main_window);
    let anchor_display_id = resolve_anchor_display_id(&main_window);

    morph_main_to_capture_pill(&main_window, anchor_display_id)?;

    let mut overlays = Vec::with_capacity(displays.len());
    for display in displays {
        let label = format!("capture-overlay-{session_id}-{}", display.id);

        if let Some(existing) = app.get_webview_window(&label) {
            let _ = existing.close();
        }

        let url = format!(
            "index.html?overlay=1&sessionId={session_id}&mode={mode}&displayId={}&displayScale={}",
            display.id, display.scale_factor
        );

        let builder = WebviewWindowBuilder::new(app, label.as_str(), WebviewUrl::App(url.into()))
            .title("Capture Overlay")
            .decorations(false)
            .shadow(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .closable(false)
            .visible_on_all_workspaces(true)
            .accept_first_mouse(true)
            .position(display.x, display.y)
            .inner_size(display.width, display.height);

        let _overlay = builder
            .build()
            .map_err(|error| AppError::Operation(format!("failed to create overlay window: {error}")))?;
        overlays.push(label);
    }

    let _ = main_window.set_always_on_top(true);
    let _ = main_window.set_focus();

    let runtime = CaptureSessionRuntime {
        id: session_id.clone(),
        mode: mode.to_string(),
        overlays: overlays.clone(),
        previous_main_frame,
        anchor_display_id,
    };

    capture_sessions()
        .lock()
        .map_err(|_| AppError::Operation("failed to lock capture sessions".to_string()))?
        .insert(session_id.clone(), runtime);
    set_capture_session_content_protection(app, &overlays, true);

    let _ = main_window.emit(
        "capture-session-started",
        serde_json::json!({
            "sessionId": session_id,
            "mode": mode,
        }),
    );

    Ok(CaptureSessionStartResult { session_id })
}

#[tauri::command]
pub fn capture_session_cancel(app: AppHandle, session_id: String) -> Result<(), String> {
    capture_session_cancel_impl(&app, &session_id).map_err(|error| error.to_string())
}

fn capture_session_cancel_impl(app: &AppHandle, session_id: &str) -> AppResult<()> {
    let runtime = capture_sessions()
        .lock()
        .map_err(|_| AppError::Operation("failed to lock capture sessions".to_string()))?
        .remove(session_id);

    if let Some(session) = runtime {
        for label in &session.overlays {
            if let Some(window) = app.get_webview_window(label) {
                let _ = window.close();
            }
        }

        if let Some(main_window) = app.get_webview_window("main") {
            restore_main_window(&main_window, session.previous_main_frame.as_ref())?;
            let _ = main_window.emit(
                "capture-session-cancelled",
                serde_json::json!({
                    "sessionId": session.id,
                    "mode": session.mode,
                }),
            );
        }
    }

    Ok(())
}

#[tauri::command]
pub fn capture_session_commit_area(
    app: AppHandle,
    state: State<AppState>,
    session_id: String,
    display_id: u32,
    rect: CaptureRect,
) -> Result<CaptureResult, String> {
    capture_session_commit_area_impl(&app, &state, &session_id, display_id, &rect)
        .map_err(|error| error.to_string())
}

fn capture_session_commit_area_impl(
    app: &AppHandle,
    state: &State<AppState>,
    session_id: &str,
    display_id: u32,
    rect: &CaptureRect,
) -> AppResult<CaptureResult> {
    let runtime = take_capture_session(session_id)?;
    finalize_capture_session_before_capture(app, &runtime)?;

    let capture = capture_native_rect_impl(state, display_id, rect);
    finalize_capture_session_after_capture(app, &runtime)?;
    capture
}

#[tauri::command]
pub fn capture_session_commit_window(
    app: AppHandle,
    state: State<AppState>,
    session_id: String,
    window_id: u32,
) -> Result<CaptureResult, String> {
    capture_session_commit_window_impl(&app, &state, &session_id, window_id)
        .map_err(|error| error.to_string())
}

fn capture_session_commit_window_impl(
    app: &AppHandle,
    state: &State<AppState>,
    session_id: &str,
    window_id: u32,
) -> AppResult<CaptureResult> {
    let runtime = take_capture_session(session_id)?;
    finalize_capture_session_before_capture(app, &runtime)?;

    let capture = capture_native_window_impl(state, window_id);
    finalize_capture_session_after_capture(app, &runtime)?;
    capture
}

#[tauri::command]
pub fn capture_list(
    state: State<AppState>,
    limit: Option<usize>,
    cursor: Option<String>,
) -> Result<CapturePage, String> {
    capture_list_impl(&state, limit, cursor).map_err(|error| error.to_string())
}

fn capture_list_impl(
    state: &State<AppState>,
    limit: Option<usize>,
    cursor: Option<String>,
) -> AppResult<CapturePage> {
    let db = state.read_db()?;
    let limit = limit.unwrap_or(30).clamp(1, 200);
    let offset = cursor
        .as_deref()
        .and_then(|text| text.parse::<usize>().ok())
        .unwrap_or(0);

    let mut captures = db.captures;
    captures.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let items = captures.iter().skip(offset).take(limit).cloned().collect::<Vec<_>>();
    let next_offset = offset + items.len();
    let next_cursor = if next_offset < captures.len() {
        Some(next_offset.to_string())
    } else {
        None
    };

    Ok(CapturePage { items, next_cursor })
}

#[tauri::command]
pub fn capture_update_annotations(
    state: State<AppState>,
    capture_id: String,
    doc: AnnotationDoc,
) -> Result<(), String> {
    state
        .mutate_db(|db| {
            let capture = db
                .captures
                .iter_mut()
                .find(|capture| capture.id == capture_id)
                .ok_or_else(|| AppError::NotFound(format!("capture {capture_id}")))?;

            capture.annotation = Some(doc);
            capture.updated_at = Utc::now();
            Ok(())
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn capture_delete(state: State<AppState>, capture_id: String) -> Result<(), String> {
    state
        .delete_capture(&capture_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn capture_preview(state: State<AppState>, capture_id: String) -> Result<String, String> {
    let db = state.read_db().map_err(|error| error.to_string())?;
    let capture = db
        .captures
        .iter()
        .find(|capture| capture.id == capture_id)
        .ok_or_else(|| AppError::NotFound(format!("capture {capture_id}")).to_string())?;

    let bytes = fs::read(&capture.file_path)
        .with_context(|| format!("failed to read capture file: {}", capture.file_path))
        .map_err(|error| AppError::Operation(error.to_string()).to_string())?;

    let mime = match Path::new(&capture.file_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        _ => "image/png",
    };

    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{encoded}"))
}

#[tauri::command]
pub fn capture_export(
    state: State<AppState>,
    capture_id: String,
    target: String,
    options: Option<ExportOptions>,
) -> Result<ExportResult, String> {
    capture_export_impl(&state, &capture_id, &target, options).map_err(|error| error.to_string())
}

fn capture_export_impl(
    state: &State<AppState>,
    capture_id: &str,
    target: &str,
    options: Option<ExportOptions>,
) -> AppResult<ExportResult> {
    let db = state.read_db()?;
    let capture = db
        .captures
        .iter()
        .find(|capture| capture.id == capture_id)
        .ok_or_else(|| AppError::NotFound(format!("capture {capture_id}")))?;

    let path = PathBuf::from(&capture.file_path);
    if !path.exists() {
        return Err(AppError::NotFound(format!(
            "capture file missing at {}",
            path.display()
        )));
    }

    match target {
        "clipboard" => {
            copy_image_to_clipboard(&path)?;
            Ok(ExportResult {
                target: target.to_string(),
                path: path.to_string_lossy().to_string(),
            })
        }
        "file" => {
            let destination = options
                .as_ref()
                .and_then(|opts| opts.destination.clone())
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    let name = path
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| format!("{capture_id}.png"));
                    state.captures_dir().join("exports").join(name)
                });

            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!(
                        "failed to create export destination parent dir: {}",
                        parent.display()
                    )
                })?;
            }

            fs::copy(&path, &destination).with_context(|| {
                format!(
                    "failed to copy capture for export: {} -> {}",
                    path.display(),
                    destination.display()
                )
            })?;

            Ok(ExportResult {
                target: target.to_string(),
                path: destination.to_string_lossy().to_string(),
            })
        }
        "share" => {
            let status = Command::new("open")
                .arg("-R")
                .arg(&path)
                .status()
                .context("failed to execute open -R")?;

            if !status.success() {
                return Err(AppError::Operation(
                    "failed to reveal capture in Finder for sharing".to_string(),
                ));
            }

            Ok(ExportResult {
                target: target.to_string(),
                path: path.to_string_lossy().to_string(),
            })
        }
        other => Err(AppError::InvalidInput(format!(
            "invalid export target: {other}"
        ))),
    }
}

#[tauri::command]
pub fn action_list(state: State<AppState>) -> Result<Vec<Action>, String> {
    let mut actions = state
        .read_db()
        .map_err(|error| error.to_string())?
        .actions;

    actions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(actions)
}

#[tauri::command]
pub fn action_upsert(state: State<AppState>, action: ActionInput) -> Result<Action, String> {
    state.upsert_action(action).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn action_delete(state: State<AppState>, action_id: String) -> Result<(), String> {
    state.delete_action(&action_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn action_run(
    state: State<'_, AppState>,
    action_id: String,
    capture_id: String,
) -> Result<ActionRunResult, String> {
    action_run_impl(&state, &action_id, &capture_id)
        .await
        .map_err(|error| error.to_string())
}

async fn action_run_impl(
    state: &State<'_, AppState>,
    action_id: &str,
    capture_id: &str,
) -> AppResult<ActionRunResult> {
    let db = state.read_db()?;

    let action = db
        .actions
        .iter()
        .find(|action| action.id == action_id)
        .ok_or_else(|| AppError::NotFound(format!("action {action_id}")))?;

    let capture = db
        .captures
        .iter()
        .find(|capture| capture.id == capture_id)
        .ok_or_else(|| AppError::NotFound(format!("capture {capture_id}")))?;

    let resolved_prompt = action
        .template
        .replace("{{image_path}}", &capture.file_path)
        .replace("{{capture_id}}", capture_id);

    let output = openai::run_ai(
        &AIOptimizeInput {
            mode: "prompt_optimize".to_string(),
            prompt: Some(resolved_prompt),
            capture_id: Some(capture_id.to_string()),
            model: None,
        },
        Some(&capture.file_path),
    )
    .await?;

    Ok(ActionRunResult {
        action_id: action_id.to_string(),
        output,
    })
}

#[tauri::command]
pub async fn ai_optimize(
    state: State<'_, AppState>,
    input: AIOptimizeInput,
) -> Result<AIOptimizeOutput, String> {
    ai_optimize_impl(&state, &input)
        .await
        .map_err(|error| error.to_string())
}

async fn ai_optimize_impl(state: &State<'_, AppState>, input: &AIOptimizeInput) -> AppResult<AIOptimizeOutput> {
    let capture_path = if let Some(capture_id) = &input.capture_id {
        state
            .read_db()?
            .captures
            .iter()
            .find(|capture| capture.id == *capture_id)
            .map(|capture| capture.file_path.clone())
    } else {
        None
    };

    let content = openai::run_ai(input, capture_path.as_deref()).await?;
    Ok(AIOptimizeOutput {
        mode: input.mode.clone(),
        content,
    })
}

#[tauri::command]
pub fn settings_get(state: State<AppState>) -> Result<AppSettings, String> {
    state
        .read_db()
        .map(|db| db.settings)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn settings_set(
    state: State<AppState>,
    patch: AppSettingsPatch,
) -> Result<AppSettings, String> {
    state.update_settings(patch).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn openai_key_set(api_key: String) -> Result<(), String> {
    openai::set_api_key(&api_key).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn openai_key_status() -> Result<serde_json::Value, String> {
    openai::api_key_status()
        .map(|configured| serde_json::json!({ "configured": configured }))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_system_preferences(section: String) -> Result<(), String> {
    let deep_link = match section.as_str() {
        "screen_recording" => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
        }
        "accessibility" => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
        other => {
            return Err(AppError::InvalidInput(format!(
                "unsupported system preferences section: {other}"
            ))
            .to_string());
        }
    };

    let status = Command::new("open")
        .arg(deep_link)
        .status()
        .map_err(|error| AppError::Operation(format!("failed to open settings deep link: {error}")).to_string())?;

    if !status.success() {
        return Err(
            AppError::Operation(format!("open command failed for section: {section}")).to_string()
        );
    }

    Ok(())
}

pub fn register_hotkeys(app: &AppHandle) -> AppResult<()> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;

    let db = app
        .state::<AppState>()
        .read_db()
        .map_err(|error| AppError::Operation(format!("failed reading hotkey settings: {error}")))?;

    let manager = app.global_shortcut();
    manager
        .register(db.settings.hotkeys.open_toolbar.as_str())
        .map_err(|error| AppError::Operation(format!("failed to register open toolbar hotkey: {error}")))?;

    manager
        .register(db.settings.hotkeys.area_capture.as_str())
        .map_err(|error| AppError::Operation(format!("failed to register area capture hotkey: {error}")))?;

    manager
        .register(db.settings.hotkeys.full_capture.as_str())
        .map_err(|error| AppError::Operation(format!("failed to register full capture hotkey: {error}")))?;

    Ok(())
}

pub fn handle_global_shortcut(app: &AppHandle, shortcut: &str, _window: Option<&WebviewWindow>) {
    if let Ok(db) = app.state::<AppState>().read_db() {
        if shortcut == db.settings.hotkeys.open_toolbar {
            let _ = toolbar_show_impl(app);
        } else if shortcut == db.settings.hotkeys.area_capture {
            let _ = capture_session_start_impl(app, "area");
        } else if shortcut == db.settings.hotkeys.full_capture {
            let _ = capture_native_fullscreen_impl(&app.state::<AppState>(), None);
        }
    }
}

fn persist_capture_image(state: &State<AppState>, image: image::DynamicImage) -> AppResult<CaptureResult> {
    let save_dir = resolve_save_dir(state)?;
    fs::create_dir_all(&save_dir)
        .with_context(|| format!("failed to ensure save dir: {}", save_dir.display()))?;

    let id = uuid::Uuid::new_v4().to_string();
    let format = state
        .read_db()?
        .settings
        .file_format
        .to_ascii_lowercase();

    let (extension, image_format) = match format.as_str() {
        "jpg" | "jpeg" => ("jpg", ImageFormat::Jpeg),
        "webp" => ("webp", ImageFormat::WebP),
        _ => ("png", ImageFormat::Png),
    };

    let file_path = save_dir.join(format!("{id}.{extension}"));

    match image_format {
        ImageFormat::Jpeg => image
            .to_rgb8()
            .save_with_format(&file_path, image_format)
            .with_context(|| format!("failed to save JPEG capture at {}", file_path.display()))?,
        _ => image
            .save_with_format(&file_path, image_format)
            .with_context(|| format!("failed to save capture at {}", file_path.display()))?,
    }

    let now = Utc::now();
    let record = CaptureRecord {
        id: id.clone(),
        file_path: file_path.to_string_lossy().to_string(),
        thumb_path: None,
        width: image.width(),
        height: image.height(),
        annotation: None,
        created_at: now,
        updated_at: now,
    };

    state.insert_capture(record.clone())?;

    Ok(CaptureResult {
        id,
        file_path: record.file_path,
        width: record.width,
        height: record.height,
        created_at: record.created_at,
    })
}

fn resolve_save_dir(state: &State<AppState>) -> AppResult<PathBuf> {
    let path = state.current_save_dir()?;
    if path.as_os_str().is_empty() {
        Ok(state.captures_dir().to_path_buf())
    } else {
        Ok(path)
    }
}

fn take_capture_session(session_id: &str) -> AppResult<CaptureSessionRuntime> {
    capture_sessions()
        .lock()
        .map_err(|_| AppError::Operation("failed to lock capture sessions".to_string()))?
        .remove(session_id)
        .ok_or_else(|| AppError::NotFound(format!("capture session {session_id}")))
}

fn finalize_capture_session_before_capture(app: &AppHandle, session: &CaptureSessionRuntime) -> AppResult<()> {
    for label in &session.overlays {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.hide();
        }
    }

    if let Some(main_window) = app.get_webview_window("main") {
        let _ = main_window.hide();
    }

    thread::sleep(Duration::from_millis(PRE_CAPTURE_HIDE_DELAY_MS));
    Ok(())
}

fn finalize_capture_session_after_capture(app: &AppHandle, session: &CaptureSessionRuntime) -> AppResult<()> {
    for label in &session.overlays {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.close();
        }
    }

    if let Some(main_window) = app.get_webview_window("main") {
        restore_main_window(&main_window, session.previous_main_frame.as_ref())?;
        let _ = main_window.emit(
            "capture-session-finished",
            serde_json::json!({
                "sessionId": session.id,
                "mode": session.mode,
                "anchorDisplayId": session.anchor_display_id,
            }),
        );
    }

    Ok(())
}

fn snapshot_window_frame(window: &WebviewWindow) -> Option<WindowFrame> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;

    Some(WindowFrame {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}

fn resolve_global_cursor_position(window: &WebviewWindow) -> Option<(f64, f64)> {
    if let Ok((x, y)) = native_capture::cursor_position() {
        return Some((x, y));
    }

    let cursor = window.cursor_position().ok()?;
    if let Ok(origin) = window.outer_position() {
        return Some((origin.x as f64 + cursor.x, origin.y as f64 + cursor.y));
    }

    Some((cursor.x, cursor.y))
}

fn resolve_anchor_display_id(window: &WebviewWindow) -> Option<u32> {
    let (cursor_x, cursor_y) = resolve_global_cursor_position(window)?;
    let displays = native_capture::displays().ok()?;
    displays
        .iter()
        .find(|display| {
            cursor_x >= display.x
                && cursor_x <= display.x + display.width
                && cursor_y >= display.y
                && cursor_y <= display.y + display.height
        })
        .map(|display| display.id)
}

fn resolve_target_monitor(window: &WebviewWindow, anchor_display_id: Option<u32>) -> AppResult<tauri::Monitor> {
    if let Some((cursor_x, cursor_y)) = resolve_global_cursor_position(window) {
        if let Some(monitor) = window
            .monitor_from_point(cursor_x, cursor_y)
            .map_err(|error| AppError::Operation(format!("failed to resolve monitor from cursor: {error}")))?
        {
            return Ok(monitor);
        }
    }

    if let Some(target_id) = anchor_display_id {
        let displays = native_capture::displays()?;
        if let Some(display) = displays.iter().find(|item| item.id == target_id) {
            let center_x = display.x + (display.width / 2.0);
            let center_y = display.y + (display.height / 2.0);
            if let Some(monitor) = window
                .monitor_from_point(center_x, center_y)
                .map_err(|error| AppError::Operation(format!("failed to resolve monitor from anchor display: {error}")))?
            {
                return Ok(monitor);
            }
        }
    }

    window
        .current_monitor()
        .map_err(|error| AppError::Operation(format!("failed to get current monitor: {error}")))?
        .or_else(|| window.primary_monitor().ok().flatten())
        .ok_or_else(|| AppError::Operation("no monitor available for toolbar positioning".to_string()))
}

fn morph_main_to_capture_pill(window: &WebviewWindow, anchor_display_id: Option<u32>) -> AppResult<()> {
    let monitor = resolve_target_monitor(window, anchor_display_id)?;

    let pill_width = 320_u32;
    let pill_height = 82_u32;
    let bottom_margin = 28_i32;

    let target_x = monitor.position().x + ((monitor.size().width as i32 - pill_width as i32) / 2);
    let target_y =
        monitor.position().y + monitor.size().height as i32 - pill_height as i32 - bottom_margin;

    window
        .set_min_size(Some(Size::Physical(PhysicalSize::new(280, 70))))
        .map_err(|error| AppError::Operation(format!("failed to set pill min size: {error}")))?;

    window
        .set_size(Size::Physical(PhysicalSize::new(pill_width, pill_height)))
        .map_err(|error| AppError::Operation(format!("failed to set pill size: {error}")))?;

    window
        .set_position(Position::Physical(PhysicalPosition::new(target_x, target_y)))
        .map_err(|error| AppError::Operation(format!("failed to set pill position: {error}")))?;

    window
        .set_always_on_top(true)
        .map_err(|error| AppError::Operation(format!("failed to keep toolbar always on top: {error}")))?;

    window
        .show()
        .map_err(|error| AppError::Operation(format!("failed to show toolbar pill: {error}")))?;

    Ok(())
}

fn restore_main_window(window: &WebviewWindow, frame: Option<&WindowFrame>) -> AppResult<()> {
    let _ = window.set_content_protected(false);

    window
        .set_min_size(Some(Size::Physical(PhysicalSize::new(920, 620))))
        .map_err(|error| AppError::Operation(format!("failed to restore min size: {error}")))?;

    if let Some(frame) = frame {
        window
            .set_size(Size::Physical(PhysicalSize::new(frame.width, frame.height)))
            .map_err(|error| AppError::Operation(format!("failed to restore window size: {error}")))?;
        window
            .set_position(Position::Physical(PhysicalPosition::new(frame.x, frame.y)))
            .map_err(|error| AppError::Operation(format!("failed to restore window position: {error}")))?;
    }

    window
        .show()
        .map_err(|error| AppError::Operation(format!("failed to show main window: {error}")))?;

    window
        .set_always_on_top(true)
        .map_err(|error| AppError::Operation(format!("failed to restore always-on-top: {error}")))?;

    let _ = window.set_focus();

    Ok(())
}

fn copy_image_to_clipboard(path: &Path) -> AppResult<()> {
    let script = format!(
        "set the clipboard to (read (POSIX file \"{}\") as TIFF picture)",
        path.to_string_lossy()
    );

    let status = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .status()
        .context("failed to run osascript clipboard command")?;

    if !status.success() {
        return Err(AppError::Operation(
            "failed to copy image to clipboard".to_string(),
        ));
    }

    Ok(())
}
