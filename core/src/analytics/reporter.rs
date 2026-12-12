use crate::error::{invalid, Result};
use rusqlite::{params, types::ValueRef, Connection};
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, path::Path};
pub fn report(db: &Connection, period: &str, provider: Option<&str>, rate: f64) -> Result<Value> {
    let predicate = match period {
        "today" => "date(timestamp_utc)=date('now')",
        "7d" => "timestamp_utc>=datetime('now','-7 days')",
        "30d" => "timestamp_utc>=datetime('now','-30 days')",
        "all" => "1",
        _ => return Err(invalid("Unknown period")),
    };
    let sql=format!("SELECT *,date(timestamp_utc) AS daily,strftime('%Y-W%W',timestamp_utc) AS weekly,strftime('%Y-%m',timestamp_utc) AS monthly FROM usage_ledger WHERE {predicate} AND (?1 IS NULL OR provider=?1) ORDER BY timestamp_utc DESC,rowid DESC");
    let mut stmt = db.prepare(&sql).map_err(invalid)?;
    let names = stmt
        .column_names()
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut rows = stmt.query(params![provider]).map_err(invalid)?;
    let mut history = vec![];
    let mut groups = BTreeMap::new();
    let mut total = Map::new();
    let mut rates = BTreeMap::new();
    while let Some(row) = rows.next().map_err(invalid)? {
        let mut entry = Map::new();
        for (i, name) in names.iter().enumerate() {
            let v = match row.get_ref(i).map_err(invalid)? {
                ValueRef::Text(v) => json!(String::from_utf8_lossy(v)),
                ValueRef::Integer(i) => json!(i),
                ValueRef::Real(f) => json!(f),
                _ => Value::Null,
            };
            entry.insert(name.clone(), v);
        }
        let provider = entry["provider"].as_str().unwrap_or_default();
        let model = entry["model_id"].as_str().unwrap_or_default();
        let key = (provider.to_owned(), model.to_owned());
        let price = match rates.entry(key) {
            std::collections::btree_map::Entry::Occupied(e) => *e.get(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let cfg = crate::providers::Config {
                    provider: provider.into(),
                    model: model.into(),
                    ..Default::default()
                };
                *e.insert(super::pricing::rates(db, &cfg)?)
            }
        };
        let savings =
            price.map(|(input, cached, _)| (input - cached) * num(&entry, "cached_tokens") / 1e6);
        entry.insert("estimated_cache_savings_usd".into(), json!(savings));
        for key in [
            "provider",
            "model_id",
            "daily",
            "weekly",
            "monthly",
            "workbook_name",
            "session_id",
        ] {
            let values = groups.entry(key).or_insert_with(BTreeMap::new);
            let sum = values
                .entry(entry[key].as_str().unwrap_or("").to_owned())
                .or_insert_with(Map::new);
            aggregate(sum, &entry);
        }
        aggregate(&mut total, &entry);
        history.push(entry);
    }
    let prompt = num(&total, "prompt_tokens");
    let cache = num(&total, "cached_tokens");
    let tokens = num(&total, "total_tokens");
    let rows = num(&total, "rows_processed");
    let cost = num(&total, "estimated_cost_usd");
    Ok(
        json!({"totals":total,"cost_idr":cost*rate,"cache_hit_percent":100.*cache/(prompt+cache).max(1.),"tokens_per_1000_rows":tokens/rows.max(1.)*1000.,"groups":groups,"history":history}),
    )
}
fn num(m: &Map<String, Value>, key: &str) -> f64 {
    m.get(key).and_then(Value::as_f64).unwrap_or(0.)
}
fn aggregate(sum: &mut Map<String, Value>, row: &Map<String, Value>) {
    for k in [
        "prompt_tokens",
        "cached_tokens",
        "completion_tokens",
        "reasoning_tokens",
        "total_tokens",
        "rows_processed",
        "latency_ms",
        "cache_write_tokens",
        "estimated_cost_usd",
        "estimated_cache_savings_usd",
    ] {
        sum.insert(k.into(), json!(num(sum, k) + num(row, k)));
    }
    if row["estimated_cost_usd"].is_null() {
        sum.insert(
            "unpriced_requests".into(),
            json!(num(sum, "unpriced_requests") + 1.),
        );
    }
}
pub fn export(report: &Value, path: &Path) -> Result<()> {
    let rows = report["history"]
        .as_array()
        .ok_or_else(|| invalid("Invalid report"))?;
    if path.extension().is_some_and(|s| s == "json") {
        std::fs::write(path, serde_json::to_vec_pretty(rows)?)?
    } else {
        let mut csv = csv::Writer::from_path(path).map_err(invalid)?;
        let cols = [
            "id",
            "timestamp_utc",
            "session_id",
            "platform",
            "provider",
            "model_id",
            "stage",
            "prompt_tokens",
            "cached_tokens",
            "completion_tokens",
            "reasoning_tokens",
            "total_tokens",
            "estimated_cost_usd",
            "latency_ms",
            "workbook_name",
            "rows_processed",
            "cache_write_tokens",
        ];
        csv.write_record(cols).map_err(invalid)?;
        for row in rows {
            csv.write_record(cols.map(|k| match &row[k] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                v => v.to_string(),
            }))
            .map_err(invalid)?
        }
        csv.flush()?;
    }
    Ok(())
}
