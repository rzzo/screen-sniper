use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::Context;
use chrono::Utc;
use tauri::{AppHandle, Manager};

use crate::{
    errors::{AppError, AppResult},
    models::{Action, AppSettingsPatch, CaptureRecord, LocalDb},
};

pub struct AppState {
    db: Mutex<LocalDb>,
    db_path: PathBuf,
    captures_dir: PathBuf,
}

impl AppState {
    pub fn initialize(app: &AppHandle) -> AppResult<Self> {
        let app_data_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| AppError::Operation(format!("app_data_dir resolution failed: {error}")))?;

        let captures_dir = app_data_dir.join("captures");
        let db_path = app_data_dir.join("db.json");

        fs::create_dir_all(&captures_dir)
            .with_context(|| format!("failed to create captures dir: {}", captures_dir.display()))?;

        let mut db = load_db(&db_path)?;
        if db.settings.save_dir.trim().is_empty() {
            db.settings.save_dir = captures_dir.to_string_lossy().to_string();
        }

        save_db(&db_path, &db)?;

        Ok(Self {
            db: Mutex::new(db),
            db_path,
            captures_dir,
        })
    }

    pub fn read_db(&self) -> AppResult<LocalDb> {
        let lock = self
            .db
            .lock()
            .map_err(|_| AppError::Operation("failed to lock local db".to_string()))?;

        Ok(lock.clone())
    }

    pub fn mutate_db<R>(&self, mutator: impl FnOnce(&mut LocalDb) -> AppResult<R>) -> AppResult<R> {
        let mut lock = self
            .db
            .lock()
            .map_err(|_| AppError::Operation("failed to lock local db".to_string()))?;

        let result = mutator(&mut lock)?;
        save_db(&self.db_path, &lock)?;
        Ok(result)
    }

    pub fn captures_dir(&self) -> &Path {
        &self.captures_dir
    }

    pub fn current_save_dir(&self) -> AppResult<PathBuf> {
        let lock = self
            .db
            .lock()
            .map_err(|_| AppError::Operation("failed to lock local db".to_string()))?;

        Ok(PathBuf::from(&lock.settings.save_dir))
    }

    pub fn update_settings(&self, patch: AppSettingsPatch) -> AppResult<crate::models::AppSettings> {
        self.mutate_db(|db| {
            if let Some(hotkeys) = patch.hotkeys {
                db.settings.hotkeys = hotkeys;
            }

            if let Some(save_dir) = patch.save_dir {
                db.settings.save_dir = save_dir;
            }

            if let Some(file_format) = patch.file_format {
                db.settings.file_format = file_format;
            }

            if let Some(launch_at_login) = patch.launch_at_login {
                db.settings.launch_at_login = launch_at_login;
            }

            if let Some(ai_enabled) = patch.ai_enabled {
                db.settings.ai_enabled = ai_enabled;
            }

            if let Some(onboarding_completed) = patch.onboarding_completed {
                db.settings.onboarding_completed = onboarding_completed;
            }

            if let Some(toolbar_position) = patch.toolbar_position {
                db.settings.toolbar_position = Some(toolbar_position);
            }

            if let Some(last_monitor_id) = patch.last_monitor_id {
                db.settings.last_monitor_id = Some(last_monitor_id);
            }

            Ok(db.settings.clone())
        })
    }

    pub fn upsert_action(&self, action_input: crate::models::ActionInput) -> AppResult<Action> {
        self.mutate_db(|db| {
            if let Some(existing) = db.actions.iter_mut().find(|action| action.id == action_input.id) {
                existing.name = action_input.name;
                existing.template = action_input.template;
                existing.enabled = action_input.enabled;
                return Ok(existing.clone());
            }

            let new_action = Action {
                id: action_input.id,
                name: action_input.name,
                template: action_input.template,
                enabled: action_input.enabled,
                created_at: Utc::now(),
            };

            db.actions.insert(0, new_action.clone());
            Ok(new_action)
        })
    }

    pub fn delete_action(&self, action_id: &str) -> AppResult<()> {
        self.mutate_db(|db| {
            let before = db.actions.len();
            db.actions.retain(|action| action.id != action_id);
            if db.actions.len() == before {
                return Err(AppError::NotFound(format!("action {action_id}")));
            }
            Ok(())
        })
    }

    pub fn delete_capture(&self, capture_id: &str) -> AppResult<()> {
        self.mutate_db(|db| {
            let capture = db
                .captures
                .iter()
                .find(|capture| capture.id == capture_id)
                .cloned()
                .ok_or_else(|| AppError::NotFound(format!("capture {capture_id}")))?;

            db.captures.retain(|record| record.id != capture_id);

            let _ = fs::remove_file(capture.file_path);
            if let Some(thumb) = capture.thumb_path {
                let _ = fs::remove_file(thumb);
            }

            Ok(())
        })
    }

    pub fn insert_capture(&self, capture: CaptureRecord) -> AppResult<()> {
        self.mutate_db(|db| {
            db.captures.insert(0, capture);
            Ok(())
        })
    }
}

fn load_db(path: &Path) -> AppResult<LocalDb> {
    if !path.exists() {
        return Ok(LocalDb::default());
    }

    let body = fs::read_to_string(path)
        .with_context(|| format!("failed to read db file: {}", path.display()))?;
    let db: LocalDb = serde_json::from_str(&body)
        .with_context(|| format!("invalid db json: {}", path.display()))?;

    Ok(db)
}

fn save_db(path: &Path, db: &LocalDb) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create db parent dir: {}", parent.display()))?;
    }

    let body = serde_json::to_string_pretty(db).context("failed to serialize local db")?;
    fs::write(path, body).with_context(|| format!("failed to write db file: {}", path.display()))?;
    Ok(())
}
