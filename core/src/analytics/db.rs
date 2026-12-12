use crate::{
    error::{invalid, Result},
    providers::{Config, TokenUsage},
};
use rusqlite::{params, Connection};
use std::path::Path;
pub fn open(path: &Path) -> Result<Connection> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?
    }
    let db = Connection::open(path).map_err(invalid)?;
    db.busy_timeout(std::time::Duration::from_secs(10))
        .map_err(invalid)?;
    db.execute_batch("PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS usage_ledger(id TEXT PRIMARY KEY,timestamp_utc TEXT NOT NULL,session_id TEXT NOT NULL,platform TEXT NOT NULL,provider TEXT NOT NULL,model_id TEXT NOT NULL,stage TEXT NOT NULL,prompt_tokens INTEGER NOT NULL,cached_tokens INTEGER NOT NULL,completion_tokens INTEGER NOT NULL,reasoning_tokens INTEGER NOT NULL,total_tokens INTEGER NOT NULL,estimated_cost_usd REAL,latency_ms INTEGER NOT NULL,workbook_name TEXT,rows_processed INTEGER DEFAULT 0,cache_write_tokens INTEGER DEFAULT 0);
CREATE INDEX IF NOT EXISTS usage_time ON usage_ledger(timestamp_utc);
CREATE TABLE IF NOT EXISTS model_pricing_cache(provider TEXT NOT NULL,model_id TEXT NOT NULL,input_usd_per_1m REAL NOT NULL,cached_input_usd_per_1m REAL NOT NULL,output_usd_per_1m REAL NOT NULL,updated_at_utc TEXT NOT NULL,context_length INTEGER,PRIMARY KEY(provider,model_id));").map_err(invalid)?;
    Ok(db)
}
pub fn record(
    db: &Connection,
    session: &str,
    cfg: &Config,
    u: &TokenUsage,
    stage: &str,
    latency: u64,
    file: &Path,
) -> Result<Option<f64>> {
    let cost = super::pricing::cost(db, cfg, u)?;
    let platform = match std::env::consts::OS {
        "android" => "android-apk",
        "macos" => "cli-macos",
        _ => "cli-linux",
    };
    db.execute("INSERT INTO usage_ledger VALUES(?1,datetime('now'),?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,0,?15)",params![uuid::Uuid::new_v4().to_string(),session,platform,cfg.provider_id()?,cfg.model,stage,u.prompt,u.cached,u.completion,u.reasoning,u.total,cost,latency,file.file_name().and_then(|s|s.to_str()),u.cache_write]).map_err(invalid)?;
    Ok(cost)
}
