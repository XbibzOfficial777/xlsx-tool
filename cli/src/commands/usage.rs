use std::path::PathBuf;
use xlsxrefine_core::{
    analytics::{db, reporter},
    error::Result,
    providers::Config,
};
pub fn show(
    period: &str,
    provider: Option<String>,
    csv: Option<PathBuf>,
    json: Option<PathBuf>,
) -> Result<()> {
    let cfg = super::config::resolve(crate::Model {
        provider: None,
        model: None,
    })?;
    let db = db::open(&super::config::dir()?.join("xlsxrefine_analytics.db"))?;
    let name = provider
        .map(|provider| {
            Config {
                provider,
                ..Default::default()
            }
            .provider_id()
        })
        .transpose()?;
    let report = reporter::report(&db, period, name, cfg.usd_idr_rate)?;
    let t = &report["totals"];
    println!("Usage · {period}\n{:.0} tokens · USD {:.6} · Rp {:.0}\nCache hit {:.1}% · {:.1} tokens/1,000 rows · {:.0} unpriced requests",t["total_tokens"].as_f64().unwrap_or(0.),t["estimated_cost_usd"].as_f64().unwrap_or(0.),report["cost_idr"],report["cache_hit_percent"],report["tokens_per_1000_rows"],t["unpriced_requests"].as_f64().unwrap_or(0.));
    println!(
        "Estimated cache savings on priced models · USD {:.6}",
        t["estimated_cache_savings_usd"].as_f64().unwrap_or(0.0)
    );
    for group in ["provider", "model_id"] {
        crate::ui::charts::show(&report["groups"][group]);
    }
    for path in csv.into_iter().chain(json) {
        reporter::export(&report, &path)?;
    }
    Ok(())
}
