#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod features;
mod invoke_router;

use db::Database;
use tauri::{Manager, Builder};

fn main() {
    Builder::default()
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Agora usamos o método correto (Tauri 2.x)
            let db = Database::new_with_app(app.handle()).expect("Falha ao iniciar DB");
            app.manage(db);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            invoke_router::invoke_router // seu roteador dinâmico
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar o app");
}
