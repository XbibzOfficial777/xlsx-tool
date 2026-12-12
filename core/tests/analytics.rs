use xlsxrefine_core::{
    analytics::{db, reporter},
    providers::{Config, TokenUsage},
};
#[test]
fn sqlite_receipt_and_export() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("usage.db");
    let db = db::open(&path).unwrap();
    let usage = TokenUsage {
        prompt: 75,
        cached: 25,
        completion: 10,
        total: 110,
        ..Default::default()
    };
    let amt = db::record(
        &db,
        "test",
        &Config::default(),
        &usage,
        "chat",
        20,
        &dir.path().join("prices.xlsx"),
    )
    .unwrap()
    .unwrap();
    assert!((amt - 0.0002425).abs() < 1e-10);
    drop(db);
    let db = db::open(&path).unwrap();
    let r = reporter::report(&db, "today", Some("openai_codex"), 16000.).unwrap();
    assert_eq!(r["cache_hit_percent"], 25.);
    assert_eq!(r["totals"]["total_tokens"], 110.);
    let csv = dir.path().join("ledger.csv");
    reporter::export(&r, &csv).unwrap();
    assert!(std::fs::read_to_string(csv)
        .unwrap()
        .contains("prices.xlsx"));
}

#[test]
fn stores_provider_costs_and_distinguishes_unknown_prices() {
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let db = db::open(&dir.path().join("costs.db")).unwrap();
    let cases = [
        (
            "claude",
            "claude-sonnet-4-6",
            json!({"input_tokens":10,"cache_creation_input_tokens":8,"cache_read_input_tokens":20,"output_tokens":4}),
            38 + 4,
            Some(0.000126),
        ),
        (
            "agnes",
            "agnes-3.0-flash",
            json!({"prompt_tokens":40,"completion_tokens":8,"prompt_tokens_details":{"cached_tokens":10}}),
            48,
            None,
        ),
        (
            "openrouter",
            "openai/gpt-4.1",
            json!({"prompt_tokens":10,"completion_tokens":2,"cost":0.001234}),
            12,
            Some(0.001234),
        ),
    ];
    for (provider, model, raw, total, expected) in cases {
        let cfg = Config {
            provider: provider.into(),
            model: model.into(),
            ..Config::default()
        };
        let u = TokenUsage::parse(&raw, provider == "claude");
        let actual = db::record(
            &db,
            "pricing",
            &cfg,
            &u,
            "chat",
            4,
            &dir.path().join("data.xlsx"),
        )
        .unwrap();
        match (actual, expected) {
            (Some(a), Some(b)) => assert!((a - b).abs() < 1e-12),
            (a, b) => assert_eq!(a, b),
        }
        let r = reporter::report(&db, "all", Some(cfg.provider_id().unwrap()), 16000.0).unwrap();
        assert_eq!(r["history"][0]["total_tokens"], total);
        if expected.is_none() {
            assert_eq!(r["totals"]["unpriced_requests"], 1.0)
        }
    }
}
