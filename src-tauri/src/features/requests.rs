use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;

use crate::db::Database;
use crate::invoke_router::CommandFn;

#[derive(Serialize, Deserialize, Clone)]
pub struct Request {
    pub id: String,
    pub name: String,
    pub collection_id: String,
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_favorite: bool,
    pub is_active: bool,
}

pub struct Requests;

impl Requests {
    // === CRUD ===
    pub fn create(
        conn: &Connection,
        name: &str,
        collection_id: &str,
        url: &str,
        method: &str,
        headers: &HashMap<String, String>,
        body: &str,
    ) -> Result<Request> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let headers_json = serde_json::to_string(headers)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;

        conn.execute(
            "INSERT INTO requests (id, name, collection_id, url, method, headers, body, created_at, updated_at, is_favorite, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![id, name, collection_id, url, method, headers_json, body, now, now, 0, 1],
        )?;

        Ok(Request {
            id,
            name: name.to_string(),
            collection_id: collection_id.to_string(),
            url: url.to_string(),
            method: method.to_string(),
            headers: headers.clone(),
            body: body.to_string(),
            created_at: now.clone(),
            updated_at: now,
            is_favorite: false,
            is_active: true,
        })
    }

    pub fn update(
        conn: &Connection,
        id: &str,
        name: &str,
        url: &str,
        method: &str,
        headers: &HashMap<String, String>,
        body: &str,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let headers_json = serde_json::to_string(headers)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;

        conn.execute(
            "UPDATE requests SET name = ?1, url = ?2, method = ?3, headers = ?4, body = ?5, updated_at = ?6 WHERE id = ?7",
            params![name, url, method, headers_json, body, now, id],
        )?;
        Ok(())
    }

    pub fn delete(conn: &Connection, id: &str) -> Result<()> {
        conn.execute("DELETE FROM requests WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn find_by_id(conn: &Connection, id: &str) -> Result<Option<Request>> {
        let mut stmt = conn.prepare(
            "SELECT id, name, collection_id, url, method, headers, body, created_at, updated_at, is_favorite, is_active
             FROM requests WHERE id = ?1"
        )?;
        let mut rows = stmt.query(params![id])?;

        if let Some(row) = rows.next()? {
            let headers_json: String = row.get(5)?;
            let headers: HashMap<String, String> = serde_json::from_str(&headers_json).unwrap_or_default();

            Ok(Some(Request {
                id: row.get(0)?,
                name: row.get(1)?,
                collection_id: row.get(2)?,
                url: row.get(3)?,
                method: row.get(4)?,
                headers,
                body: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
                is_favorite: row.get::<_, i32>(9)? != 0,
                is_active: row.get::<_, i32>(10)? != 0,
            }))
        } else {
            Ok(None)
        }
    }

    // === PAGINAÇÃO E BUSCA ===
    pub fn find_all(conn: &Connection, page: u32, limit: u32) -> Result<Vec<Request>> {
        let offset = (page - 1) * limit;
        let mut stmt = conn.prepare(
            "SELECT id, name, collection_id, url, method, headers, body, created_at, updated_at, is_favorite, is_active
             FROM requests ORDER BY created_at DESC LIMIT ?1 OFFSET ?2"
        )?;
        let rows = stmt.query_map(params![limit as i64, offset as i64], |row| {
            let headers_json: String = row.get(5)?;
            let headers: HashMap<String, String> = serde_json::from_str(&headers_json).unwrap_or_default();

            Ok(Request {
                id: row.get(0)?,
                name: row.get(1)?,
                collection_id: row.get(2)?,
                url: row.get(3)?,
                method: row.get(4)?,
                headers,
                body: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
                is_favorite: row.get::<_, i32>(9)? != 0,
                is_active: row.get::<_, i32>(10)? != 0,
            })
        })?;
        rows.collect()
    }

    pub fn find_by_query(conn: &Connection, query: &str, page: u32, limit: u32) -> Result<Vec<Request>> {
        let offset = (page - 1) * limit;
        let like_query = format!("%{}%", query);
        let mut stmt = conn.prepare(
            "SELECT id, name, collection_id, url, method, headers, body, created_at, updated_at, is_favorite, is_active
             FROM requests
             WHERE name LIKE ?1 OR url LIKE ?1
             ORDER BY created_at DESC
             LIMIT ?2 OFFSET ?3"
        )?;
        let rows = stmt.query_map(params![like_query, limit as i64, offset as i64], |row| {
            let headers_json: String = row.get(5)?;
            let headers: HashMap<String, String> = serde_json::from_str(&headers_json).unwrap_or_default();

            Ok(Request {
                id: row.get(0)?,
                name: row.get(1)?,
                collection_id: row.get(2)?,
                url: row.get(3)?,
                method: row.get(4)?,
                headers,
                body: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
                is_favorite: row.get::<_, i32>(9)? != 0,
                is_active: row.get::<_, i32>(10)? != 0,
            })
        })?;
        rows.collect()
    }

    pub fn find_by_collection_id(conn: &Connection, collection_id: &str, page: u32, limit: u32) -> Result<Vec<Request>> {
        let offset = (page - 1) * limit;
        let mut stmt = conn.prepare(
            "SELECT id, name, collection_id, url, method, headers, body, created_at, updated_at, is_favorite, is_active
             FROM requests
             WHERE collection_id = ?1
             ORDER BY created_at DESC
             LIMIT ?2 OFFSET ?3"
        )?;
        let rows = stmt.query_map(params![collection_id, limit as i64, offset as i64], |row| {
            let headers_json: String = row.get(5)?;
            let headers: HashMap<String, String> = serde_json::from_str(&headers_json).unwrap_or_default();

            Ok(Request {
                id: row.get(0)?,
                name: row.get(1)?,
                collection_id: row.get(2)?,
                url: row.get(3)?,
                method: row.get(4)?,
                headers,
                body: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
                is_favorite: row.get::<_, i32>(9)? != 0,
                is_active: row.get::<_, i32>(10)? != 0,
            })
        })?;
        rows.collect()
    }
}

// === TAURI ROUTER COMMANDS ===

pub fn find_all_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let page = args.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as u32;
    let result = Requests::find_all(&db.conn(), page, limit).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn create_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let collection_id = args.get("collection_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let method = args.get("method").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let headers = args.get("headers").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let headers_map: HashMap<String, String> = headers.into_iter().map(|(k, v)| (k, v.as_str().unwrap_or("").to_string())).collect();
    let body = args.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string();

    let result = Requests::create(&db.conn(), &name, &collection_id, &url, &method, &headers_map, &body)
        .map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn delete_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    Requests::delete(&db.conn(), &id).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "deleted": id }))
}

pub fn update_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let method = args.get("method").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let headers = args.get("headers").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let headers_map: HashMap<String, String> = headers.into_iter().map(|(k, v)| (k, v.as_str().unwrap_or("").to_string())).collect();
    let body = args.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string();

    Requests::update(&db.conn(), &id, &name, &url, &method, &headers_map, &body)
        .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "updated": id }))
}

pub fn find_by_id_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let result = Requests::find_by_id(&db.conn(), &id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Request não encontrado".to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn find_by_query_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let page = args.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as u32;
    let result = Requests::find_by_query(&db.conn(), &query, page, limit).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn find_by_collection_id_cmd(args: Value, db: &Database) -> Result<Value, String> {
    let collection_id = args.get("collection_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let page = args.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as u32;
    let result = Requests::find_by_collection_id(&db.conn(), &collection_id, page, limit).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).unwrap())
}

pub fn send_cmd(_args: Value, _db: &Database) -> Result<Value, String> {
    println!("[REQUESTS] send_cmd called with args: {:?}", _args);
    
    let config = _args.get("config")
        .ok_or_else(|| "config is required".to_string())?;
    
    let url = config.get("url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "url is required".to_string())?;
    
    let method = config.get("method")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("GET")
        .to_uppercase();
    
    let headers = config.get("headers")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    
    let body = config.get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    
    println!("[REQUESTS] Sending {} request to: {}", method, url);
    
    // Criar cliente HTTP blocking
    let client = reqwest::blocking::Client::new();
    
    // Criar request base
    let mut request = match method.as_str() {
        "GET" => client.get(url),
        "POST" => client.post(url),
        "PUT" => client.put(url),
        "DELETE" => client.delete(url),
        "PATCH" => client.patch(url),
        _ => return Err(format!("Unsupported HTTP method: {}", method)),
    };
    
    // Adicionar headers
    for (key, value) in headers {
        if let Some(val_str) = value.as_str() {
            request = request.header(key, val_str);
        }
    }
    
    // Adicionar body se não for GET
    if method != "GET" && !body.is_empty() {
        request = request.body(body.to_string());
    }
    
    // Medir tempo de resposta
    let start_time = std::time::Instant::now();
    
    // Executar request (blocking)
    let response = request.send().map_err(|e| e.to_string())?;
    
    let elapsed = start_time.elapsed();
    let duration_ms = elapsed.as_secs_f64() * 1000.0;
    
    let status = response.status().as_u16();
    let resp_headers = response.headers();
    let mut headers_map: HashMap<String, String> = HashMap::new();
    
    for (key, value) in resp_headers.iter() {
        if let Ok(val_str) = value.to_str() {
            headers_map.insert(key.as_str().to_string(), val_str.to_string());
        }
    }
    
    let body_text = response.text().map_err(|e| e.to_string())?;
    
    println!("[REQUESTS] Response status: {}, body length: {}, duration: {:.2}ms", status, body_text.len(), duration_ms);
    
    Ok(serde_json::json!({
        "status": status,
        "headers": headers_map,
        "body": body_text,
        "duration_ms": duration_ms
    }))
}

/// Registra as rotas do módulo `requests`
pub fn register(map: &mut std::collections::HashMap<&'static str, CommandFn>) {
    map.insert("requests/find_all", find_all_cmd);
    map.insert("requests/create", create_cmd);
    map.insert("requests/delete", delete_cmd);
    map.insert("requests/update", update_cmd);
    map.insert("requests/find_by_id", find_by_id_cmd);
    map.insert("requests/find_by_query", find_by_query_cmd);
    map.insert("requests/find_by_collection_id", find_by_collection_id_cmd);
    map.insert("requests/send", send_cmd);
}
