// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, State};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

mod ai_client;
mod file_watcher;
mod plugin_runtime;

use ai_client::AIClient;

#[derive(Debug, Serialize, Deserialize)]
struct AIRequest {
    method: String,
    message: String,
    context: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AIResponse {
    response: String,
    model: String,
}

// Application state
struct AppState {
    ai_client: Arc<Mutex<AIClient>>,
}

#[tauri::command]
async fn ai_chat(
    request: AIRequest,
    state: State<'_, AppState>,
) -> Result<AIResponse, String> {
    let client = state.ai_client.lock().await;
    
    match client.chat(&request.message, request.context.as_deref()).await {
        Ok(response) => Ok(AIResponse {
            response,
            model: "gpt-4".to_string(),
        }),
        Err(e) => Err(format!("AI error: {}", e)),
    }
}

#[tauri::command]
async fn ai_complete(
    prefix: String,
    suffix: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let client = state.ai_client.lock().await;
    
    match client.complete(&prefix, &suffix).await {
        Ok(completion) => Ok(completion),
        Err(e) => Err(format!("Completion error: {}", e)),
    }
}

#[tauri::command]
async fn read_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read file: {}", e))
}

#[tauri::command]
async fn write_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content)
        .map_err(|e| format!("Failed to write file: {}", e))
}

#[tauri::command]
async fn list_directory(path: String) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(&path)
        .map_err(|e| format!("Failed to read directory: {}", e))?;
    
    let files: Vec<String> = entries
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                e.file_name().to_str().map(|s| s.to_string())
            })
        })
        .collect();
    
    Ok(files)
}

fn main() {
    env_logger::init();
    
    tauri::Builder::default()
        .setup(|app| {
            // Initialize AI client connection to BlondE server
            let ai_client = AIClient::new("localhost", 9669);
            
            app.manage(AppState {
                ai_client: Arc::new(Mutex::new(ai_client)),
            });
            
            // Set window title
            let window = app.get_window("main").unwrap();
            window.set_title("BlondE Lite").unwrap();
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ai_chat,
            ai_complete,
            read_file,
            write_file,
            list_directory,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
