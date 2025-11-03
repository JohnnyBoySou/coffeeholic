// src-tauri/src/invoke_router.rs
use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;
use tauri::{State, command};

use crate::db::Database;

pub type CommandFn = fn(Value, &Database) -> Result<Value, String>;

static ROUTES: OnceLock<HashMap<&'static str, CommandFn>> = OnceLock::new();

/// Registra todas as rotas disponíveis do sistema
fn register_routes() -> &'static HashMap<&'static str, CommandFn> {
    ROUTES.get_or_init(|| {
        let mut map: HashMap<&'static str, CommandFn> = HashMap::new();

        // Importa as rotas dos módulos
        crate::features::collections::register(&mut map);
        crate::features::requests::register(&mut map);
        crate::features::environments::register(&mut map);

        map
    })
}

/// Comando Tauri único que despacha para os módulos internos
#[command]
pub fn invoke_router(
    route: String,
    args: Value,
    db: State<'_, Database>,
) -> Result<Value, String> {
    println!("[INVOKE_ROUTER] Received route: '{}', args: {:?}", route, args);
    
    let routes = register_routes();

    if let Some(func) = routes.get(route.as_str()) {
        println!("[INVOKE_ROUTER] Route found, calling handler");
        let db_ref = db.inner();
        match func(args, db_ref) {
            Ok(result) => {
                println!("[INVOKE_ROUTER] Route '{}' executed successfully", route);
                Ok(result)
            }
            Err(e) => {
                println!("[INVOKE_ROUTER] Route '{}' failed with error: {}", route, e);
                Err(e)
            }
        }
    } else {
        println!("[INVOKE_ROUTER] Route '{}' not found in registered routes", route);
        Err(format!("Rota não encontrada: {}", route))
    }
}
