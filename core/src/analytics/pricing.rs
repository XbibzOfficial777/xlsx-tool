use crate::{
    error::{invalid, Result},
    providers::{Config, TokenUsage},
};
use rusqlite::{Connection, OptionalExtension};
pub fn rates(db: &Connection, c: &Config) -> Result<Option<(f64, f64, f64)>> {
    let cached=db.query_row("SELECT input_usd_per_1m,cached_input_usd_per_1m,output_usd_per_1m FROM model_pricing_cache WHERE provider=? AND model_id=?",rusqlite::params![c.provider_id()?,c.model],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().map_err(invalid)?;
    Ok(cached.or(match (c.provider_id()?, c.model.as_str()) {
        ("openai_codex", "gpt-4.1") => Some((2., 0.5, 8.)),
        ("openai_codex", "o4-mini") => Some((1.1, 0.275, 4.4)),
        ("openai_codex", "codex-mini-latest") => Some((1.5, 0.375, 6.)),
        ("openai_codex", "gpt-5.3-codex") => Some((1.75, 0.175, 14.)),
        ("claude_code", "claude-sonnet-4-6") => Some((3., 0.3, 15.)),
        ("claude_code", "claude-opus-4-6") => Some((5., 0.5, 25.)),
        ("claude_code", "claude-haiku-4-5") => Some((1., 0.1, 5.)),
        _ => None,
    }))
}
pub fn cost(db: &Connection, c: &Config, u: &TokenUsage) -> Result<Option<f64>> {
    if u.cost.is_some() {
        return Ok(u.cost);
    }
    Ok(rates(db, c)?.map(|(i, h, o)| {
        (u.prompt as f64 * i
            + u.cache_write as f64 * i * 0.25
            + u.cached as f64 * h
            + u.completion as f64 * o)
            / 1e6
    }))
}
