#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::process::Command;

#[tauri::command]
fn launch_game(exe_path: String, args: Vec<String>) -> Result<String, String> {
    let path = Path::new(&exe_path);
    if !path.exists() {
        return Err(format!("Executable not found: {}", exe_path));
    }

    let work_dir = path.parent().unwrap_or_else(|| Path::new("."));

    Command::new(path)
        .args(&args)
        .current_dir(work_dir)
        .spawn()
        .map_err(|e| format!("Failed to start game: {}", e))?;

    Ok("Launched".into())
}

#[tauri::command]
fn download_and_extract_game(
    zip_url: String,
    game_id: String,
    relative_exe: String,
) -> Result<String, String> {
    let base_dir = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("C:\\CrateGames"));
    let install_dir = base_dir.join("CrateLauncher").join("Games").join(&game_id);
    fs::create_dir_all(&install_dir).map_err(|e| format!("Failed to create install dir: {}", e))?;

    let response = reqwest::blocking::get(&zip_url)
        .map_err(|e| format!("Download failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server returned HTTP {}", response.status()));
    }

    let bytes = response
        .bytes()
        .map_err(|e| format!("Failed reading archive bytes: {}", e))?;

    let reader = Cursor::new(bytes);
    let mut archive =
        zip::ZipArchive::new(reader).map_err(|e| format!("Invalid ZIP archive: {}", e))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("ZIP entry error: {}", e))?;
        let outpath = match file.enclosed_name() {
            Some(path) => install_dir.join(path),
            None => continue,
        };

        if file.is_dir() {
            fs::create_dir_all(&outpath).map_err(|e| format!("Mkdir error: {}", e))?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("Parent dir error: {}", e))?;
            }
            let mut outfile =
                File::create(&outpath).map_err(|e| format!("File create error: {}", e))?;
            io::copy(&mut file, &mut outfile).map_err(|e| format!("Extract error: {}", e))?;
        }
    }

    let final_exe = install_dir.join(&relative_exe);
    Ok(final_exe.to_string_lossy().to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            launch_game,
            download_and_extract_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
