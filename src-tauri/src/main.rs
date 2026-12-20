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
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(App {
                dir: app.path().app_local_data_dir()?,
                scanner: Mutex::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![words, scan, choose])
        .run(tauri::generate_context!())
        .expect("Could not start Kindle Vocab");
}
