use crate::{ActivityEvent, BlockProfile, Schedule, Session};
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use uuid::Uuid;

pub struct Store {
    connection: Connection,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        if let Some(parent) = path.as_ref().parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        let store = Self { connection };
        store.migrate()?;
        Ok(store)
    }

    pub fn in_memory() -> rusqlite::Result<Self> {
        let store = Self {
            connection: Connection::open_in_memory()?,
        };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> rusqlite::Result<()> {
        self.connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_meta(version INTEGER NOT NULL);
             INSERT INTO schema_meta(version) SELECT 1 WHERE NOT EXISTS(SELECT 1 FROM schema_meta);
             CREATE TABLE IF NOT EXISTS profiles(
               id TEXT PRIMARY KEY, owner_sid TEXT NOT NULL, payload TEXT NOT NULL, updated_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS schedules(
               id TEXT PRIMARY KEY, owner_sid TEXT NOT NULL, payload TEXT NOT NULL, updated_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS sessions(
               id TEXT PRIMARY KEY, owner_sid TEXT NOT NULL, starts_at TEXT NOT NULL,
               ends_at TEXT NOT NULL, payload TEXT NOT NULL, created_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS activity(
               id TEXT PRIMARY KEY, owner_sid TEXT NOT NULL, occurred_at TEXT NOT NULL, payload TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_sessions_owner_end ON sessions(owner_sid, ends_at);
             CREATE INDEX IF NOT EXISTS idx_activity_owner_time ON activity(owner_sid, occurred_at);"
        )?;
        Ok(())
    }

    pub fn save_profile(&self, owner_sid: &str, profile: &BlockProfile) -> rusqlite::Result<()> {
        let payload = serde_json::to_string(profile).expect("serializable profile");
        self.connection.execute(
            "INSERT INTO profiles(id, owner_sid, payload, updated_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET payload=excluded.payload, updated_at=excluded.updated_at",
            params![profile.id.to_string(), owner_sid, payload, profile.updated_at.to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn profiles(&self, owner_sid: &str) -> rusqlite::Result<Vec<BlockProfile>> {
        self.json_rows(
            "SELECT payload FROM profiles WHERE owner_sid=?1 ORDER BY updated_at DESC",
            owner_sid,
        )
    }

    pub fn save_schedule(&self, schedule: &Schedule) -> rusqlite::Result<()> {
        let payload = serde_json::to_string(schedule).expect("serializable schedule");
        self.connection.execute(
            "INSERT INTO schedules(id, owner_sid, payload, updated_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET payload=excluded.payload, updated_at=excluded.updated_at",
            params![schedule.id.to_string(), schedule.owner_sid, payload, schedule.updated_at.to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn delete_schedule(&self, owner_sid: &str, id: Uuid) -> rusqlite::Result<bool> {
        Ok(self.connection.execute(
            "DELETE FROM schedules WHERE owner_sid=?1 AND id=?2",
            params![owner_sid, id.to_string()],
        )? > 0)
    }

    pub fn schedules(&self, owner_sid: &str) -> rusqlite::Result<Vec<Schedule>> {
        self.json_rows(
            "SELECT payload FROM schedules WHERE owner_sid=?1 ORDER BY updated_at DESC",
            owner_sid,
        )
    }

    pub fn all_schedules(&self) -> rusqlite::Result<Vec<Schedule>> {
        let mut statement = self
            .connection
            .prepare("SELECT payload FROM schedules ORDER BY updated_at DESC")?;
        let rows = statement
            .query_map([], |row| {
                let json: String = row.get(0)?;
                serde_json::from_str(&json).map_err(to_sql_error)
            })?
            .collect::<rusqlite::Result<Vec<Schedule>>>()?;
        Ok(rows
            .into_iter()
            .filter(|schedule| schedule.enabled)
            .collect())
    }

    pub fn insert_session(&self, session: &Session) -> rusqlite::Result<()> {
        let payload = serde_json::to_string(session).expect("serializable session");
        self.connection.execute(
            "INSERT INTO sessions(id, owner_sid, starts_at, ends_at, payload, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                session.id.to_string(),
                session.owner_sid,
                session.starts_at.to_rfc3339(),
                session.ends_at.to_rfc3339(),
                payload,
                session.created_at.to_rfc3339()
            ],
        )?;
        Ok(())
    }

    pub fn sessions(&self, owner_sid: &str) -> rusqlite::Result<Vec<Session>> {
        self.json_rows(
            "SELECT payload FROM sessions WHERE owner_sid=?1 ORDER BY created_at DESC",
            owner_sid,
        )
    }

    pub fn all_sessions(&self) -> rusqlite::Result<Vec<Session>> {
        let mut statement = self
            .connection
            .prepare("SELECT payload FROM sessions ORDER BY created_at DESC")?;
        let rows = statement
            .query_map([], |row| {
                let json: String = row.get(0)?;
                serde_json::from_str(&json).map_err(to_sql_error)
            })?
            .collect();
        rows
    }

    pub fn record_activity(&self, event: &ActivityEvent) -> rusqlite::Result<()> {
        let payload = serde_json::to_string(event).expect("serializable event");
        self.connection.execute(
            "INSERT INTO activity(id, owner_sid, occurred_at, payload) VALUES(?1, ?2, ?3, ?4)",
            params![
                event.id.to_string(),
                event.owner_sid,
                event.occurred_at.to_rfc3339(),
                payload
            ],
        )?;
        self.connection.execute(
            "DELETE FROM activity WHERE occurred_at < ?1",
            params![(Utc::now() - Duration::days(30)).to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn activity(&self, owner_sid: &str) -> rusqlite::Result<Vec<ActivityEvent>> {
        self.json_rows(
            "SELECT payload FROM activity WHERE owner_sid=?1 ORDER BY occurred_at DESC LIMIT 500",
            owner_sid,
        )
    }

    pub fn profile(&self, owner_sid: &str, id: Uuid) -> rusqlite::Result<Option<BlockProfile>> {
        self.connection
            .query_row(
                "SELECT payload FROM profiles WHERE owner_sid=?1 AND id=?2",
                params![owner_sid, id.to_string()],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .map(|json| serde_json::from_str(&json).map_err(to_sql_error))
            .transpose()
    }

    fn json_rows<T: serde::de::DeserializeOwned>(
        &self,
        sql: &str,
        owner_sid: &str,
    ) -> rusqlite::Result<Vec<T>> {
        let mut statement = self.connection.prepare(sql)?;
        let rows = statement
            .query_map([owner_sid], |row| {
                let json: String = row.get(0)?;
                serde_json::from_str(&json).map_err(to_sql_error)
            })?
            .collect();
        rows
    }
}

fn to_sql_error(error: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
}
