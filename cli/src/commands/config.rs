use clap::Subcommand;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Write, path::PathBuf};
use xlsxrefine_core::{
    error::{invalid, Result},
    providers::Config,
};
#[derive(Subcommand)]
pub enum Action {
    Set {
        #[arg(long)]
        provider: String,
        #[arg(long)]
        api_key: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        auth_mode: Option<String>,
        #[arg(long)]
        usd_idr_rate: Option<f64>,
        #[arg(long)]
        max_tokens: Option<u64>,
        #[arg(long)]
        max_cost_usd: Option<f64>,
    },
}
#[derive(Default, Serialize, Deserialize)]
struct Settings {
    active: String,
    providers: BTreeMap<String, Config>,
}
pub fn dir() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| invalid("HOME unavailable"))?;
    Ok(PathBuf::from(home).join(".config/xlsxrefine"))
}
fn load() -> Result<Settings> {
    let p = dir()?.join("config.toml");
    match std::fs::read_to_string(&p) {
        Ok(s) => toml::from_str(&s).map_err(invalid),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(e.into()),
    }
}
fn defaults(provider: &str) -> Result<Config> {
    let mut c = Config {
        provider: provider.into(),
        ..Default::default()
    };
    c.model = match c.provider_id()? {
        "openai_codex" => "gpt-4.1",
        "claude_code" => "claude-sonnet-4-6",
        "agnes_ai" => "agnes-3.0-flash",
        _ => "openai/gpt-4.1",
    }
    .into();
    Ok(c)
}
pub fn resolve(model: crate::Model) -> Result<Config> {
    let mut s = load()?;
    let provider = model.provider.unwrap_or_else(|| {
        if s.active.is_empty() {
            "codex".into()
        } else {
            s.active
        }
    });
    let default = defaults(&provider)?;
    let mut c = s
        .providers
        .remove(default.provider_id()?)
        .unwrap_or(default);
    if let Some(m) = model.model {
        c.model = m
    }
    let env = match c.provider_id()? {
        "claude_code" => "ANTHROPIC_API_KEY",
        "agnes_ai" => "AGNES_API_KEY",
        "openrouter" => "OPENROUTER_API_KEY",
        _ => "OPENAI_API_KEY",
    };
    if let Ok(key) = std::env::var(env) {
        c.api_key = key
    }
    Ok(c)
}
pub fn set(action: Action) -> Result<()> {
    let Action::Set {
        provider,
        api_key,
        model,
        auth_mode,
        usd_idr_rate,
        max_tokens,
        max_cost_usd,
    } = action;
    let mut s = load()?;
    let d = defaults(&provider)?;
    let c = s.providers.entry(d.provider_id()?.into()).or_insert(d);
    if let Some(v) = api_key {
        c.api_key = v
    }
    if let Some(v) = model {
        c.model = v
    }
    if let Some(v) = auth_mode {
        if !matches!(
            (v.as_str(), c.provider_id()?),
            ("api_key", _)
                | ("codex_cli" | "responses", "openai_codex")
                | ("claude_cli", "claude_code")
        ) {
            return Err(invalid("Unsupported authentication mode"));
        }
        c.auth_mode = v
    }
    if let Some(v) = usd_idr_rate {
        if !v.is_finite() || v <= 0. {
            return Err(invalid("Expected positive USD/IDR rate"));
        }
        c.usd_idr_rate = v
    }
    if let Some(v) = max_tokens {
        c.max_tokens = v
    }
    if let Some(v) = max_cost_usd {
        c.max_cost_usd = Some(v)
    }
    s.active = provider;
    let d = dir()?;
    std::fs::create_dir_all(&d)?;
    let mut f = tempfile::NamedTempFile::new_in(&d)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    f.write_all(toml::to_string_pretty(&s).map_err(invalid)?.as_bytes())?;
    f.as_file().sync_all()?;
    f.persist(d.join("config.toml")).map_err(invalid)?;
    println!("Saved provider settings.");
    Ok(())
}
