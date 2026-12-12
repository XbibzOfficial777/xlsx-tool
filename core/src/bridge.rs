use crate::{
    agent::{runner, tools::Session},
    analytics::{db, reporter},
    excel::{inspect, profiler::load_xlsx},
    providers::{openrouter, Config},
};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum XlsxRefineError {
    #[error("{detail}")]
    Failure { detail: String },
}
impl<E: Into<crate::error::Error>> From<E> for XlsxRefineError {
    fn from(e: E) -> Self {
        Self::Failure {
            detail: e.into().to_string(),
        }
    }
}
type FfiResult<T> = Result<T, XlsxRefineError>;
static DATA: OnceLock<PathBuf> = OnceLock::new();
fn ledger() -> FfiResult<rusqlite::Connection> {
    let dir = DATA
        .get()
        .ok_or_else(|| crate::error::invalid("Initialize the app data directory first"))?;
    Ok(db::open(&dir.join("xlsxrefine_analytics.db"))?)
}
#[uniffi::export]
pub fn initialize_storage(directory: String) -> FfiResult<()> {
    let p = PathBuf::from(directory);
    std::fs::create_dir_all(&p)?;
    if DATA.get_or_init(|| p.clone()) != &p {
        return Err(crate::error::invalid("App storage already initialized").into());
    }
    ledger()?;
    Ok(())
}
#[uniffi::export(callback_interface)]
pub trait AgentProgressCallback: Send + Sync {
    fn on_event(&self, kind: String, payload: String);
    fn confirm(&self, details: String) -> bool;
}
#[uniffi::export]
pub fn inspect_workbook(path: String) -> FfiResult<String> {
    Ok(inspect(Path::new(&path))?.to_string())
}
#[uniffi::export]
pub fn read_sheet_slice(path: String, sheet: String, start: u32, end: u32) -> FfiResult<String> {
    let path = Path::new(&path);
    let mut session = Session {
        book: load_xlsx(path)?,
        size: std::fs::metadata(path)?.len(),
        pending: None,
    };
    Ok(session
        .query(
            "read_sheet_slice",
            &json!({"sheet":sheet,"start_row":start,"end_row":end}),
        )?
        .to_string())
}
#[uniffi::export]
pub fn run_agent_clean(
    path: String,
    output_path: String,
    instruction: String,
    provider_config_json: String,
    dry_run: bool,
    callback: Box<dyn AgentProgressCallback>,
) -> FfiResult<String> {
    let cfg: Config = serde_json::from_str(&provider_config_json)?;
    let options: Value = serde_json::from_str(&provider_config_json)?;
    let mut history: Vec<Value> =
        serde_json::from_value(options.get("history").cloned().unwrap_or(json!([])))?;
    let db = ledger()?;
    let mut result = tokio::runtime::Runtime::new()?.block_on(runner::run(
        &cfg,
        &db,
        Path::new(&path),
        Path::new(&output_path),
        &instruction,
        dry_run,
        &mut history,
        &|k, v| callback.on_event(k.to_owned(), v.to_string()),
        &|d| callback.confirm(d.to_string()),
    ))?;
    result["history"] = json!(history);
    Ok(result.to_string())
}
#[uniffi::export]
pub fn get_usage_report(period: String, provider_filter: Option<String>) -> FfiResult<String> {
    Ok(reporter::report(&ledger()?, &period, provider_filter.as_deref(), 1.)?.to_string())
}
#[uniffi::export]
pub fn sync_openrouter_models(api_key: String) -> FfiResult<String> {
    let db = ledger()?;
    Ok(tokio::runtime::Runtime::new()?
        .block_on(openrouter::models(&db, &api_key))?
        .to_string())
}
