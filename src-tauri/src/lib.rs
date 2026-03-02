mod config;

use crate::config::{load_config};
use gouqi::{Credentials, Jira, Session};
use reqwest::blocking::Client;
use std::sync::Mutex;
use tauri::Manager;

struct AppState {
    config: Mutex<Vec<String>>,
}

fn get_jira_session(config: &config::Config) -> gouqi::Result<Session> {
    let client = Client::builder()
        .danger_accept_invalid_certs(true)
        .build()?;

    let jira = Jira::from_client(
        config.jira_host.to_string(),
        Credentials::Basic(
            config.credentials.login.to_string(),
            config.credentials.password.to_string(),
        ),
        client,
    )?;

    jira.session()
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    let _ = load_config();

    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn load_data() -> String {
    let config = load_config().unwrap();
    let session = get_jira_session(&config).unwrap();

    println!("{}", session.name);
    format!("{}", session.name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_page_load(|window, _payload| {
            println!("Страница загружена и окно показано");
        })
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(
            tauri_plugin_log::Builder::new()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Webview,
                ))
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
                window.close_devtools();
            }
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, load_data])
        .manage(AppState {
            config: Mutex::new(Vec::new()),
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
