#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

struct App {
    dir: PathBuf,
    scanner: Mutex<library::Scanner>,
}

#[tauri::command]
async fn words(app: State<'_, App>) -> Result<Vec<library::Word>, String> {
    library::list(&app.dir).map_err(|e| e.to_string())
}
#[tauri::command]
async fn scan(app: State<'_, App>) -> Result<(bool, Option<usize>), String> {
    let paths = library::detect();
    app.scanner
        .lock()
        .unwrap()
        .scan(&app.dir, paths)
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn choose(app: State<'_, App>) -> Result<Option<usize>, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("Kindle vocabulary", &["db"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    library::import(&app.dir, file.path())
        .map(Some)
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn settings(app: State<'_, App>) -> Result<(String, String), String> {
    library::definitions::settings(&app.dir)
}

#[tauri::command]
async fn save_settings(
    app: State<'_, App>,
    provider: String,
    model: String,
    key: String,
) -> Result<(), String> {
    let dir = app.dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        library::definitions::save(&dir, &provider, &model, &key)
    })
    .await
    .map_err(|_| "Could not save settings.")?
}

#[tauri::command]
async fn define(app: State<'_, App>) -> Result<usize, String> {
    let dir = app.dir.clone();
    tauri::async_runtime::spawn_blocking(move || library::definitions::define(&dir))
        .await
        .map_err(|_| "Could not generate definitions.")?
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(App {
                dir: app.path().app_local_data_dir()?,
                scanner: Mutex::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            words,
            scan,
            choose,
            settings,
            save_settings,
            define
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Kindle Vocab");
}
