use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum MemoryError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("invalid input: {0}")]
    InvalidInput(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionRecord {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub rationale: String,
    pub source_refs: Vec<String>,
    pub created_at_ms: i64,
}

pub struct MemoryStore {
    conn: Connection,
}

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS decisions (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    title TEXT NOT NULL,
    rationale TEXT NOT NULL,
    source_refs_json TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_decisions_project_created
    ON decisions (project_id, created_at_ms DESC);

CREATE TABLE IF NOT EXISTS threads (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    agent_id TEXT NOT NULL,
    agent_session_id TEXT,
    status TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS thread_events (
    thread_id TEXT NOT NULL,
    seq INTEGER NOT NULL,
    payload_json TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (thread_id, seq),
    FOREIGN KEY (thread_id) REFERENCES threads (id) ON DELETE CASCADE
);

CREATE VIRTUAL TABLE IF NOT EXISTS decisions_fts USING fts5(
    decision_id UNINDEXED,
    project_id UNINDEXED,
    title,
    rationale
);
"#;

impl MemoryStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, MemoryError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.configure_and_migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, MemoryError> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.configure_and_migrate()?;
        Ok(store)
    }

    fn configure_and_migrate(&self) -> Result<(), MemoryError> {
        self.conn.execute_batch(
            "PRAGMA journal_mode = WAL;\n\
             PRAGMA foreign_keys = ON;\n\
             PRAGMA busy_timeout = 5000;",
        )?;
        self.conn.execute_batch(SCHEMA_SQL)?;
        Ok(())
    }

    pub fn journal_mode(&self) -> Result<String, MemoryError> {
        let mode: String = self
            .conn
            .query_row("PRAGMA journal_mode;", [], |row| row.get(0))?;
        Ok(mode)
    }

    pub fn save_decision(
        &self,
        project_id: &str,
        title: &str,
        rationale: &str,
        source_refs: &[String],
    ) -> Result<DecisionRecord, MemoryError> {
        if project_id.trim().is_empty() {
            return Err(MemoryError::InvalidInput("project_id must not be empty"));
        }
        if title.trim().is_empty() {
            return Err(MemoryError::InvalidInput("title must not be empty"));
        }

        let record = DecisionRecord {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_owned(),
            title: title.to_owned(),
            rationale: rationale.to_owned(),
            source_refs: source_refs.to_vec(),
            created_at_ms: now_ms(),
        };
        let source_refs_json = serde_json::to_string(&record.source_refs)?;

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO decisions (id, project_id, title, rationale, source_refs_json, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                record.id,
                record.project_id,
                record.title,
                record.rationale,
                source_refs_json,
                record.created_at_ms
            ],
        )?;
        tx.execute(
            "INSERT INTO decisions_fts (decision_id, project_id, title, rationale)
             VALUES (?1, ?2, ?3, ?4)",
            params![record.id, record.project_id, record.title, record.rationale],
        )?;
        tx.commit()?;

        Ok(record)
    }

    pub fn search_decisions(
        &self,
        project_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<DecisionRecord>, MemoryError> {
        if project_id.trim().is_empty() {
            return Err(MemoryError::InvalidInput("project_id must not be empty"));
        }
        let trimmed = query.trim();
        if trimmed.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }

        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT d.id, d.project_id, d.title, d.rationale, d.source_refs_json, d.created_at_ms
             FROM decisions_fts f
             JOIN decisions d ON d.id = f.decision_id
             WHERE f.project_id = ?1
               AND d.project_id = ?1
               AND decisions_fts MATCH ?2
             ORDER BY bm25(decisions_fts), d.created_at_ms DESC
             LIMIT ?3",
        )?;

        let rows = stmt.query_map(params![project_id, trimmed, limit_i64], |row| {
            let source_refs_json: String = row.get(4)?;
            let source_refs: Vec<String> = serde_json::from_str(&source_refs_json)
                .map_err(|err| rusqlite::Error::FromSqlConversionFailure(
                    4,
                    rusqlite::types::Type::Text,
                    Box::new(err),
                ))?;
            Ok(DecisionRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                rationale: row.get(3)?,
                source_refs,
                created_at_ms: row.get(5)?,
            })
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }
}

fn now_ms() -> i64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    i64::try_from(millis).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_db_path(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("kaio_memory_{label}_{}.db", Uuid::new_v4()))
    }

    fn cleanup_db_files(path: &Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }

    #[test]
    fn file_backed_store_uses_wal_and_supports_fts_search() {
        let path = unique_temp_db_path("wal_fts");
        let store = MemoryStore::open(&path).expect("open file-backed memory store");

        let mode = store.journal_mode().expect("read journal mode");
        assert_eq!(mode.to_lowercase(), "wal");

        let saved = store
            .save_decision(
                "project-alpha",
                "HTTP retry placement",
                "Retries belong in the HTTP client layer to prevent duplicate billing requests.",
                &["src/http/client.rs:42".to_owned()],
            )
            .expect("save decision");

        let hits = store
            .search_decisions("project-alpha", "retries billing", 10)
            .expect("search decisions");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, saved.id);
        assert_eq!(hits[0].source_refs, vec!["src/http/client.rs:42".to_owned()]);

        drop(store);
        cleanup_db_files(&path);
    }

    #[test]
    fn search_decisions_is_scoped_to_project() {
        let store = MemoryStore::open_in_memory().expect("open in-memory store");

        store
            .save_decision(
                "project-a",
                "Retry policy",
                "Use exponential backoff for idempotent GET requests.",
                &["src/net.rs:10".to_owned()],
            )
            .expect("save project-a decision");

        let project_a_hits = store
            .search_decisions("project-a", "backoff", 10)
            .expect("search project-a");
        assert_eq!(project_a_hits.len(), 1);

        let project_b_hits = store
            .search_decisions("project-b", "backoff", 10)
            .expect("search project-b");
        assert!(project_b_hits.is_empty());
    }
}
