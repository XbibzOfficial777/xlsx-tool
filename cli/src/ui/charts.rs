use serde_json::Value;
pub fn show(v: &Value) {
    if let Some(g) = v.as_object() {
        let max = g
            .values()
            .filter_map(|v| v["total_tokens"].as_f64())
            .fold(1., f64::max);
        for (k, v) in g {
            let n = v["total_tokens"].as_f64().unwrap_or(0.);
            println!(
                "{k:24} {:32} {n:.0} tokens",
                "=".repeat((n / max * 32.).round() as usize)
            );
        }
    }
}
