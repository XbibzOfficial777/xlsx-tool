use serde_json::json;
use xlsxrefine_core::{
    agent::tools::schemas,
    providers::{agnes_ai, claude_code, openai_codex, openrouter, Config},
};

#[test]
fn serializes_native_tool_dialects_and_auth_headers() {
    let cfg = Config {
        api_key: "request-fixture".into(),
        ..Config::default()
    };
    let c = reqwest::Client::new();
    let messages = [
        json!({"role":"system","content":"Inspect the workbook."}),
        json!({"role":"user","content":"Show the header."}),
    ];
    let tools = schemas();
    let agnes = agnes_ai::request(&c, &cfg).build().unwrap();
    assert_eq!(agnes.url().host_str(), Some("apihub.agnes-ai.com"));
    assert_eq!(agnes.headers()["authorization"], "Bearer request-fixture");
    let router = openrouter::request(&c, &cfg).build().unwrap();
    assert_eq!(router.headers()["x-title"], "XlsxRefine-AI");
    assert_eq!(
        router.headers()["http-referer"],
        "https://github.com/XbibzOfficial777/xlsx-tool"
    );
    let body = claude_code::body(&cfg, &messages, &tools, 512);
    let anthropic = claude_code::request(&c, &cfg).json(&body).build().unwrap();
    assert_eq!(anthropic.headers()["x-api-key"], "request-fixture");
    assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral");
    assert_eq!(body["tools"][4]["input_schema"]["type"], "object");
    let responses = openai_codex::responses(&cfg, &messages, &tools, 512);
    assert_eq!(responses["tools"][4]["name"], "preview_transform_plan");
    assert_eq!(responses["input"][1]["content"], "Show the header.");
}
