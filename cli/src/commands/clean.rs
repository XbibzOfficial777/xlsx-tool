use serde_json::Value;
use std::path::Path;
use xlsxrefine_core::{
    agent::runner,
    analytics::db,
    error::{invalid, Result},
    providers::Config,
};
pub async fn run(
    cfg: &Config,
    input: &Path,
    output: &Path,
    prompt: &str,
    yes: bool,
    dry: bool,
    history: &mut Vec<Value>,
) -> Result<bool> {
    if cfg.api_key.is_empty() && !cfg.auth_mode.ends_with("_cli") {
        return Err(invalid(format!(
            "Configure credentials for {}",
            cfg.provider
        )));
    }
    let db = db::open(&super::config::dir()?.join("xlsxrefine_analytics.db"))?;
    let result = runner::run(
        cfg,
        &db,
        input,
        output,
        prompt,
        dry,
        history,
        &|ev, v| match ev {
            "DiffReady" => crate::ui::diff_view::show(&v),
            "ToolCallStarted" => eprintln!("Tool · {v}"),
            "Usage" => eprintln!(
                "{} tokens · USD {} · {} unpriced requests",
                v["total"], v["cost_usd"], v["unpriced_requests"]
            ),
            _ => {}
        },
        &|_| {
            yes || dialoguer::Confirm::new()
                .with_prompt(format!("Save {}", output.display()))
                .default(false)
                .interact()
                .unwrap_or(false)
        },
    )
    .await?;
    println!(
        "{}\nReceipt {}",
        result["summary"].as_str().unwrap_or(""),
        serde_json::to_string_pretty(&result["receipt"])?
    );
    Ok(result["committed"] == true)
}
