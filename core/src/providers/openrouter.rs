use super::*;
pub fn request(c: &reqwest::Client, cfg: &Config) -> reqwest::RequestBuilder {
    c.post("https://openrouter.ai/api/v1/chat/completions")
        .header(
            "HTTP-Referer",
            "https://github.com/XbibzOfficial777/xlsx-tool",
        )
        .header("X-Title", "XlsxRefine-AI")
        .bearer_auth(&cfg.api_key)
}
pub async fn models(db: &rusqlite::Connection, key: &str) -> Result<Value> {
    let client = reqwest::Client::new();
    let mut req = client.get("https://openrouter.ai/api/v1/models");
    if !key.is_empty() {
        req = req.bearer_auth(key)
    }
    let data: Value = req
        .send()
        .await
        .map_err(invalid)?
        .error_for_status()
        .map_err(invalid)?
        .json()
        .await
        .map_err(invalid)?;
    let models = data["data"]
        .as_array()
        .ok_or_else(|| invalid("Missing model list"))?;
    let tx = db.unchecked_transaction().map_err(invalid)?;
    for m in models {
        let price = |k: &str| {
            string(&m["pricing"][k])
                .parse::<f64>()
                .ok()
                .filter(|n| *n >= 0.)
                .map(|n| n * 1e6)
        };
        if let (Some(input), Some(output)) = (price("prompt"), price("completion")) {
            tx.execute("INSERT OR REPLACE INTO model_pricing_cache VALUES ('openrouter',?1,?2,?3,?4,datetime('now'),?5)",rusqlite::params![string(&m["id"]),input,price("input_cache_read").unwrap_or(input),output,m["context_length"].as_i64()]).map_err(invalid)?;
        }
    }
    tx.commit().map_err(invalid)?;
    Ok(data["data"].clone())
}
