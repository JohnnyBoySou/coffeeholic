use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;

use crate::db::Database;
use crate::invoke_router::CommandFn;

#[derive(Serialize, Deserialize, Clone)]
pub struct Environment {
    pub id: String,
    pub name: String,
    pub collection_id: String,
    pub variables: HashMap<String, String>,
    pub created_at: String,
}

pub struct Environments;

impl Environments {
    pub fn create(conn: &Connection, collection_id: &str, name: &str, variables: &HashMap<String, String>) -> Result<Environment> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let vars_json = serde_json::to_string(variables).unwrap();

        conn.execute(
            "INSERT INTO environments (id, collection_id, name, variables, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, collection_id, name, vars_json, now],
        )?;

        Ok(Environment {
            id,
            name: name.to_string(),
            collection_id: collection_id.to_string(),
            variables: variables.clone(),
            created_at: now,
        })
    }

    fn row_to_environment(row: &rusqlite::Row) -> Result<Environment> {
        let vars_json: String = row.get(3)?;
        let vars: HashMap<String, String> = serde_json::from_str(&vars_json).unwrap_or_default();
        Ok(Environment {
            id: row.get(0)?,
            collection_id: row.get(1)?,
            name: row.get(2)?,
            variables: vars,
            created_at: row.get(4)?,
        })
    }

    pub fn find_all(conn: &Connection, collection_id: Option<&str>) -> Result<Vec<Environment>> {
        let query = if let Some(_) = collection_id {
            "SELECT id, collection_id, name, variables, created_at FROM environments WHERE collection_id = ?1 ORDER BY created_at DESC"
        } else {
            "SELECT id, collection_id, name, variables, created_at FROM environments ORDER BY created_at DESC"
        };
        
        let mut stmt = conn.prepare(query)?;
        let rows = if let Some(cid) = collection_id {
            stmt.query_map(params![cid], Self::row_to_environment)?
        } else {
            stmt.query_map([], Self::row_to_environment)?
        };
        rows.collect()
    }

    pub fn delete(conn: &Connection, id: &str) -> Result<()> {
        conn.execute("DELETE FROM environments WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn update(conn: &Connection, id: &str, name: &str, variables: &HashMap<String, String>) -> Result<()> {
        let vars_json = serde_json::to_string(variables).unwrap();
        conn.execute(
            "UPDATE environments SET name = ?1, variables = ?2 WHERE id = ?3",
            params![name, vars_json, id],
        )?;
        Ok(())
    }

    pub fn find_by_id(conn: &Connection, id: &str) -> Result<Option<Environment>> {
        let mut stmt = conn.prepare("SELECT id, collection_id, name, variables, created_at FROM environments WHERE id = ?1")?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            let vars_json: String = row.get(3)?;
            let vars: HashMap<String, String> = serde_json::from_str(&vars_json).unwrap_or_default();
            Ok(Some(Environment {
                id: row.get(0)?,
                collection_id: row.get(1)?,
                name: row.get(2)?,
                variables: vars,
                created_at: row.get(4)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// Substitui todas as ocorrências de {{chave}} dentro de um texto
    pub fn interpolate(text: &str, vars: &HashMap<String, String>) -> String {
        let mut result = text.to_string();
        for (key, value) in vars {
            let pattern = format!("{{{{{}}}}}", key);
            result = result.replace(&pattern, value);
        }
        result
    }
}

/// === TAURI COMMANDS / INVOKE ROUTER ===

pub fn find_all_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let collection_id = args.get("collection_id").and_then(|v| v.as_str());
    let result = Environments::find_all(&db.conn(), collection_id).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn create_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let collection_id = args.get("collection_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let variables: HashMap<String, String> = serde_json::from_value(
        args.get("variables").cloned().unwrap_or(Value::Object(Default::default()))
    ).unwrap_or_default();

    let env = Environments::create(&db.conn(), &collection_id, &name, &variables).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(env).unwrap())
}

pub fn delete_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    Environments::delete(&db.conn(), &id).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "deleted": id }))
}

pub fn update_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let variables: HashMap<String, String> = serde_json::from_value(
        args.get("variables").cloned().unwrap_or(Value::Object(Default::default()))
    ).unwrap_or_default();
    Environments::update(&db.conn(), &id, &name, &variables).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "updated": id }))
}

pub fn find_by_id_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let result = Environments::find_by_id(&db.conn(), &id).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn interpolate_cmd(args: Value, _db: &Database) -> Result<Value, String> {
    let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let vars: HashMap<String, String> = serde_json::from_value(
        args.get("variables").cloned().unwrap_or(Value::Object(Default::default()))
    ).unwrap_or_default();
    let result = Environments::interpolate(&text, &vars);
    Ok(serde_json::to_value(result).unwrap())
}

pub fn register(map: &mut std::collections::HashMap<&'static str, CommandFn>) {
    map.insert("environments/find_all", find_all_cmd);
    map.insert("environments/create", create_cmd);
    map.insert("environments/delete", delete_cmd);
    map.insert("environments/update", update_cmd);
    map.insert("environments/find_by_id", find_by_id_cmd);
    map.insert("environments/interpolate", interpolate_cmd);
}
