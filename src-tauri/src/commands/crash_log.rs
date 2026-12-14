use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::crash_log;
use crate::error::{AppError, AppResult};

/// Records an error caught in the interface.
#[tauri::command]
pub async fn log_ui_error(message: String) {
    if let Some(log) = crash_log::get() {
        log.write("ui", &message);
    }
}

/// Whether the previous run ended with a crash; true only once.
#[tauri::command]
pub async fn take_crash_notice() -> bool {
    crash_log::get().is_some_and(|log| log.take_crashed())
}

/// Shows the log file in the system's file manager.
#[tauri::command]
pub async fn reveal_log(app: AppHandle) -> AppResult<()> {
    let log = crash_log::get()
        .ok_or_else(|| AppError::InvalidInput("the log folder is not available".into()))?;
    app.opener()
        .reveal_item_in_dir(log.path())
        .map_err(|e| AppError::Io(std::io::Error::other(e)))
}
