use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;

use crate::db::Database;
use crate::invoke_router::CommandFn;

// Logging helper
macro_rules! log_debug {
    ($($arg:tt)*) => {
        println!("[COLLECTIONS DEBUG] {}", format!($($arg)*));
    };
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

pub struct Collections;

impl Collections {
    pub fn create(conn: &Connection, name: &str) -> Result<Collection> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO collections (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, name, now],
        )?;

        Ok(Collection {
            id,
            name: name.to_string(),
            created_at: now,
        })
    }

    pub fn update(conn: &Connection, id: &str, name: &str) -> Result<()> {
        conn.execute("UPDATE collections SET name = ?1 WHERE id = ?2", params![name, id])?;
        Ok(())
    }

    pub fn delete(conn: &Connection, id: &str) -> Result<()> {
        conn.execute("DELETE FROM collections WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn find_by_id(conn: &Connection, id: &str) -> Result<Option<Collection>> {
        let mut stmt = conn.prepare("SELECT id, name, created_at FROM collections WHERE id = ?1")?;
        let mut rows = stmt.query(params![id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Collection {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn find_all(conn: &Connection, page: u32, limit: u32) -> Result<Vec<Collection>> {
        let offset = (page - 1) * limit;
        let mut stmt = conn.prepare(
            "SELECT id, name, created_at FROM collections ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
        )?;
        let rows = stmt.query_map(params![limit as i64, offset as i64], |row| {
            Ok(Collection {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn find_by_query(conn: &Connection, query: &str, page: u32, limit: u32) -> Result<Vec<Collection>> {
        let offset = (page - 1) * limit;
        let like_query = format!("%{}%", query);
        let mut stmt = conn.prepare(
            "SELECT id, name, created_at FROM collections
             WHERE name LIKE ?1
             ORDER BY created_at DESC
             LIMIT ?2 OFFSET ?3",
        )?;
        let rows = stmt.query_map(params![like_query, limit as i64, offset as i64], |row| {
            Ok(Collection {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn export(conn: &Connection, id: &str) -> Result<String> {
        let collection = Self::find_by_id(conn, id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        let data = serde_json::json!({ "collection": collection });
        Ok(serde_json::to_string_pretty(&data).unwrap())
    }

    pub fn import(conn: &Connection, file_content: &str) -> Result<Collection> {
        let value: serde_json::Value = serde_json::from_str(file_content).unwrap();
        let name = value["collection"]["name"].as_str().unwrap_or("Sem nome");
        Self::create(conn, name)
    }
}

// === ROTAS TAURI ===

pub fn find_all_cmd(args: Value, db: &Database) -> Result<Value, String> {
    log_debug!("find_all_cmd called with args: {:?}", args);
    let page = args.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as u32;
    log_debug!("find_all: page={}, limit={}", page, limit);
    
    let result = Collections::find_all(&db.conn(), page, limit).map_err(|e| {
        log_debug!("find_all error: {}", e);
        e.to_string()
    })?;
    log_debug!("find_all success: found {} collections", result.len());
    Ok(serde_json::to_value(result).unwrap())
}

pub fn create_cmd(args: Value, db: &Database) -> Result<Value, String> {
    log_debug!("create_cmd called with args: {:?}", args);
    
    let name = args.get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            log_debug!("create_cmd error: Name is required");
            "Name is required".to_string()
        })?
        .to_string();
    
    if name.trim().is_empty() {
        log_debug!("create_cmd error: Collection name cannot be empty");
        return Err("Collection name cannot be empty".to_string());
    }
    
    log_debug!("create_cmd: creating collection with name: '{}'", name);
    
    let result = Collections::create(&db.conn(), &name).map_err(|e| {
        log_debug!("create_cmd database error: {}", e);
        e.to_string()
    })?;
    
    log_debug!("create_cmd success: created collection with id: {}", result.id);
    Ok(serde_json::to_value(result).unwrap())
}

pub fn delete_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    Collections::delete(&db.conn(), &id).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "deleted": id }))
}

pub fn update_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "ID is required".to_string())?
        .to_string();
    
    let name = args.get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Name is required".to_string())?
        .to_string();
    
    if name.trim().is_empty() {
        return Err("Collection name cannot be empty".to_string());
    }
    
    Collections::update(&db.conn(), &id, &name).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "updated": id }))
}

pub fn find_by_id_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let result = Collections::find_by_id(&db.conn(), &id)
        .map_err(|e| e.to_string())?
        .ok_or("Coleção não encontrada".to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn find_by_query_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let page = args.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as u32;
    let result = Collections::find_by_query(&db.conn(), &query, page, limit).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn export_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let export = Collections::export(&db.conn(), &id).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(export).unwrap())
}

pub fn import_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let file_content = args.get("fileContent").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let collection = Collections::import(&db.conn(), &file_content).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(collection).unwrap())
}

/// Registra as rotas deste módulo
pub fn register(map: &mut HashMap<&'static str, CommandFn>) {
    map.insert("collections/find_all", find_all_cmd);
    map.insert("collections/create", create_cmd);
    map.insert("collections/delete", delete_cmd);
    map.insert("collections/update", update_cmd);
    map.insert("collections/find_by_id", find_by_id_cmd);
    map.insert("collections/find_by_query", find_by_query_cmd);
    map.insert("collections/export", export_cmd);
    map.insert("collections/import", import_cmd);
}
