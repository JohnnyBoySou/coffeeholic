use rusqlite::{Connection, Result, params};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};
use tauri::path::BaseDirectory;

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Cria o banco de dados usando o contexto do App (Tauri 2.x)
    pub fn new_with_app(app: &AppHandle) -> Result<Self> {
        // Resolve o caminho local da aplicação
        let app_data_dir = app
            .path()
            .resolve("insomnia.db", BaseDirectory::AppLocalData)
            .expect("Falha ao resolver caminho do banco");

        if let Some(parent) = app_data_dir.parent() {
            std::fs::create_dir_all(parent).ok();
        }

        let conn = Connection::open(app_data_dir)?;
        let db = Database {
            conn: Arc::new(Mutex::new(conn)),
        };

        db.init()?;
        Ok(db)
    }

    /// Inicializa as tabelas do banco
    fn init(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS collections (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS requests (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                collection_id TEXT NOT NULL,
                url TEXT NOT NULL,
                method TEXT NOT NULL,
                headers TEXT NOT NULL,
                body TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                is_active INTEGER NOT NULL DEFAULT 1,
                FOREIGN KEY (collection_id) REFERENCES collections(id)
            )",
            [],
        )?;

        // Check if environments table exists
        let table_exists: bool = conn
            .query_row(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='environments'",
                [],
                |_| Ok(true),
            )
            .unwrap_or(false);

        if table_exists {
            // Check if collection_id column exists
            let mut has_collection_id = false;
            let mut stmt = conn.prepare("PRAGMA table_info(environments)")?;
            let rows = stmt.query_map([], |row| {
                let name: String = row.get(1)?;
                Ok(name)
            })?;
            
            for row in rows {
                if let Ok(name) = row {
                    if name == "collection_id" {
                        has_collection_id = true;
                        break;
                    }
                }
            }

            if !has_collection_id {
                // Add collection_id column if it doesn't exist
                let _ = conn.execute(
                    "ALTER TABLE environments ADD COLUMN collection_id TEXT DEFAULT ''",
                    [],
                );
            }

            // Check if there's a UNIQUE constraint on name only by looking at the table definition
            let table_sql: String = conn
                .query_row(
                    "SELECT sql FROM sqlite_master WHERE type='table' AND name='environments'",
                    [],
                    |row| row.get(0),
                )
                .unwrap_or_default();

            // If the table SQL contains UNIQUE on name alone (not composite), we need to recreate
            if table_sql.contains("name TEXT NOT NULL UNIQUE") || 
               (table_sql.contains("UNIQUE(name)") && !table_sql.contains("UNIQUE(name, collection_id)")) {
                // Recreate table with correct constraint
                conn.execute("BEGIN TRANSACTION", [])?;
                
                // Disable foreign key checks temporarily
                conn.execute("PRAGMA foreign_keys = OFF", [])?;

                // Get a valid collection_id to use as default (use the first collection)
                let default_collection_id: Option<String> = conn
                    .query_row(
                        "SELECT id FROM collections LIMIT 1",
                        [],
                        |row| row.get(0),
                    )
                    .ok();

                // Create new table without foreign key first
                conn.execute(
                    "CREATE TABLE environments_new (
                        id TEXT PRIMARY KEY,
                        name TEXT NOT NULL,
                        collection_id TEXT NOT NULL,
                        variables TEXT NOT NULL,
                        created_at TEXT NOT NULL,
                        UNIQUE(name, collection_id)
                    )",
                    [],
                )?;

                // Copy data - fix invalid collection_ids
                if let Some(default_id) = &default_collection_id {
                    conn.execute(
                        "INSERT INTO environments_new (id, name, collection_id, variables, created_at)
                         SELECT id, name, 
                                CASE 
                                    WHEN collection_id IS NULL OR collection_id = '' THEN ?
                                    WHEN collection_id IN (SELECT id FROM collections) THEN collection_id
                                    ELSE ?
                                END,
                                variables, created_at 
                         FROM environments",
                        params![default_id, default_id],
                    )?;
                } else {
                    // No collections exist, can't migrate environments
                    // Will create empty table
                }

                // Drop old table
                conn.execute("DROP TABLE environments", [])?;

                // If we have collections, recreate with foreign key constraint
                if default_collection_id.is_some() {
                    // Create final table with FK constraint
                    conn.execute(
                        "CREATE TABLE environments_temp (
                            id TEXT PRIMARY KEY,
                            name TEXT NOT NULL,
                            collection_id TEXT NOT NULL,
                            variables TEXT NOT NULL,
                            created_at TEXT NOT NULL,
                            FOREIGN KEY (collection_id) REFERENCES collections(id),
                            UNIQUE(name, collection_id)
                        )",
                        [],
                    )?;
                    
                    // Copy data from intermediate table
                    conn.execute(
                        "INSERT INTO environments_temp (id, name, collection_id, variables, created_at)
                         SELECT id, name, collection_id, variables, created_at 
                         FROM environments_new",
                        [],
                    )?;
                    
                    // Drop intermediate table
                    conn.execute("DROP TABLE environments_new", [])?;
                    
                    // Rename to final name
                    conn.execute("ALTER TABLE environments_temp RENAME TO environments", [])?;
                } else {
                    // No collections, just rename the table without FK
                    conn.execute("ALTER TABLE environments_new RENAME TO environments", [])?;
                }

                // Re-enable foreign key checks
                conn.execute("PRAGMA foreign_keys = ON", [])?;

                conn.execute("COMMIT", [])?;
            } else {
                // Just ensure the composite unique index exists
                let _ = conn.execute(
                    "DROP INDEX IF EXISTS idx_environments_name",
                    [],
                );
                
                let _ = conn.execute(
                    "CREATE UNIQUE INDEX IF NOT EXISTS idx_environments_name_collection 
                     ON environments(name, collection_id)",
                    [],
                );
            }
        } else {
            // Create table with correct schema
            conn.execute(
                "CREATE TABLE environments (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    collection_id TEXT NOT NULL,
                    variables TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    FOREIGN KEY (collection_id) REFERENCES collections(id),
                    UNIQUE(name, collection_id)
                )",
                [],
            )?;
        }

        Ok(())
    }

    pub fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap()
    }
}
