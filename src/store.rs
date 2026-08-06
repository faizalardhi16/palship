//! Store — SQLite persistence for builds, stages, and logs.

use std::path::Path;
use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BuildSummary {
    pub id: i64,
    pub pipeline: String,
    pub trigger: String,
    pub status: String, // queued | running | success | failed | cancelled
    pub started: String,
    pub finished: Option<String>,
    pub duration_ms: Option<i64>,
    pub stages_total: usize,
    pub stages_passed: usize,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub stage_statuses: Vec<(String, String)>, // (stage name, status) for pipeline view
}

#[derive(Debug, Clone, Serialize)]
pub struct StageRecord {
    pub id: i64,
    pub build_id: i64,
    pub name: String,
    pub status: String,
    pub started: Option<String>,
    pub finished: Option<String>,
    pub duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogLine {
    pub stage_id: i64,
    pub stream: String, // stdout | stderr | info
    pub line: String,
    pub ts: String,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(dir: &Path) -> anyhow::Result<Self> {
        let data_dir = dir.join(".palship");
        std::fs::create_dir_all(&data_dir)?;
        let conn = Connection::open(data_dir.join("palship.db"))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS builds (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                pipeline TEXT NOT NULL,
                trigger TEXT NOT NULL,
                status TEXT NOT NULL,
                started TEXT NOT NULL,
                finished TEXT,
                duration_ms INTEGER
            );
            CREATE TABLE IF NOT EXISTS stages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                build_id INTEGER NOT NULL,
                name TEXT NOT NULL,
                status TEXT NOT NULL,
                started TEXT,
                finished TEXT,
                duration_ms INTEGER
            );
            CREATE TABLE IF NOT EXISTS logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                stage_id INTEGER NOT NULL,
                stream TEXT NOT NULL,
                line TEXT NOT NULL,
                ts TEXT NOT NULL
            );",
        )?;
        // v0.2.0 migration: branch column (ignore if already exists)
        let _ = conn.execute("ALTER TABLE builds ADD COLUMN branch TEXT", []);
        Ok(Store { conn })
    }

    pub fn create_build(&mut self, pipeline: &str, trigger: &str) -> anyhow::Result<i64> {
        self.create_build_with_branch(pipeline, trigger, None)
    }

    pub fn create_build_with_branch(&mut self, pipeline: &str, trigger: &str, branch: Option<&str>) -> anyhow::Result<i64> {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        self.conn.execute(
            "INSERT INTO builds (pipeline, trigger, status, started, branch) VALUES (?1, ?2, 'queued', ?3, ?4)",
            params![pipeline, trigger, now, branch],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn set_build_status(&mut self, build_id: i64, status: &str) -> anyhow::Result<()> {
        let finished = if status == "success" || status == "failed" || status == "cancelled" {
            Some(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string())
        } else {
            None
        };
        let duration = if finished.is_some() {
            let start: String = self.conn.query_row(
                "SELECT started FROM builds WHERE id = ?1", params![build_id],
                |r| r.get(0),
            )?;
            let start_dt = chrono::NaiveDateTime::parse_from_str(&start, "%Y-%m-%d %H:%M:%S").ok();
            start_dt.map(|s| {
                let end = chrono::Local::now().naive_local();
                (end - s).num_milliseconds()
            })
        } else {
            None
        };
        self.conn.execute(
            "UPDATE builds SET status = ?1, finished = ?2, duration_ms = ?3 WHERE id = ?4",
            params![status, finished, duration, build_id],
        )?;
        Ok(())
    }

    pub fn create_stage(&mut self, build_id: i64, name: &str) -> anyhow::Result<i64> {
        self.conn.execute(
            "INSERT INTO stages (build_id, name, status) VALUES (?1, ?2, 'queued')",
            params![build_id, name],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn set_stage_status(&mut self, stage_id: i64, status: &str) -> anyhow::Result<()> {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        match status {
            "running" => {
                self.conn.execute(
                    "UPDATE stages SET status = 'running', started = ?1 WHERE id = ?2",
                    params![now, stage_id],
                )?;
            }
            s => {
                self.conn.execute(
                    "UPDATE stages SET status = ?1, finished = ?2 WHERE id = ?3",
                    params![s, now, stage_id],
                )?;
                let start: Option<String> = self.conn.query_row(
                    "SELECT started FROM stages WHERE id = ?1", params![stage_id],
                    |r| r.get(0),
                ).ok();
                if let Some(st) = start {
                    if let Ok(sd) = chrono::NaiveDateTime::parse_from_str(&st, "%Y-%m-%d %H:%M:%S") {
                        let end = chrono::Local::now().naive_local();
                        let dur = (end - sd).num_milliseconds();
                        self.conn.execute(
                            "UPDATE stages SET duration_ms = ?1 WHERE id = ?2",
                            params![dur, stage_id],
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn add_log(&mut self, stage_id: i64, stream: &str, line: &str) -> anyhow::Result<()> {
        let ts = chrono::Local::now().format("%H:%M:%S").to_string();
        self.conn.execute(
            "INSERT INTO logs (stage_id, stream, line, ts) VALUES (?1, ?2, ?3, ?4)",
            params![stage_id, stream, line, ts],
        )?;
        Ok(())
    }

    /// Get (pipeline, trigger, branch) metadata for a build.
    pub fn build_meta(&self, build_id: i64) -> anyhow::Result<(String, String, Option<String>)> {
        Ok(self.conn.query_row(
            "SELECT pipeline, trigger, branch FROM builds WHERE id = ?1",
            params![build_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?)
    }

    pub fn list_builds(&self, limit: i64) -> anyhow::Result<Vec<BuildSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, pipeline, trigger, status, started, finished, duration_ms, branch FROM builds ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |r| {
            Ok(BuildSummary {
                id: r.get(0)?,
                pipeline: r.get(1)?,
                trigger: r.get(2)?,
                status: r.get(3)?,
                started: r.get(4)?,
                finished: r.get(5)?,
                duration_ms: r.get(6)?,
                branch: r.get(7)?,
                stages_total: 0,
                stages_passed: 0,
                stage_statuses: Vec::new(),
            })
        })?;
        let mut builds: Vec<BuildSummary> = Vec::new();
        for row in rows {
            let mut b = row?;
            b.stages_total = self.stages_total(b.id)?;
            b.stages_passed = self.stages_passed(b.id)?;
            b.stage_statuses = self.stage_statuses(b.id)?;
            builds.push(b);
        }
        Ok(builds)
    }

    pub fn stages_total(&self, build_id: i64) -> anyhow::Result<usize> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM stages WHERE build_id = ?1", params![build_id],
            |r| r.get(0),
        )?)
    }

    pub fn stages_passed(&self, build_id: i64) -> anyhow::Result<usize> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM stages WHERE build_id = ?1 AND status = 'success'",
            params![build_id],
            |r| r.get(0),
        )?)
    }

    /// Stage statuses (name + status) for a build — used for the
    /// Jenkins-style horizontal pipeline view on the dashboard.
    pub fn stage_statuses(&self, build_id: i64) -> anyhow::Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT name, status FROM stages WHERE build_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![build_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn list_stages(&self, build_id: i64) -> anyhow::Result<Vec<StageRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, build_id, name, status, started, finished, duration_ms FROM stages WHERE build_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![build_id], |r| {
            Ok(StageRecord {
                id: r.get(0)?,
                build_id: r.get(1)?,
                name: r.get(2)?,
                status: r.get(3)?,
                started: r.get(4)?,
                finished: r.get(5)?,
                duration_ms: r.get(6)?,
            })
        })?;
        let mut stages = Vec::new();
        for row in rows {
            stages.push(row?);
        }
        Ok(stages)
    }

    pub fn list_logs(&self, stage_id: i64) -> anyhow::Result<Vec<LogLine>> {
        let mut stmt = self.conn.prepare(
            "SELECT stage_id, stream, line, ts FROM logs WHERE stage_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![stage_id], |r| {
            Ok(LogLine {
                stage_id: r.get(0)?,
                stream: r.get(1)?,
                line: r.get(2)?,
                ts: r.get(3)?,
            })
        })?;
        let mut logs = Vec::new();
        for row in rows {
            logs.push(row?);
        }
        Ok(logs)
    }
}
