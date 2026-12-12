use super::*;
pub fn request(c: &reqwest::Client, cfg: &Config) -> reqwest::RequestBuilder {
    c.post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", &cfg.api_key)
        .header("anthropic-version", "2023-06-01")
        .header("anthropic-beta", "prompt-caching-2024-07-31")
}
pub fn body(cfg: &Config, messages: &[Value], tools: &Value, limit: u64) -> Value {
    let mut conversation = vec![];
    let mut system = vec![];
    for m in messages {
        let mut blocks = vec![];
        let mut role = string(&m["role"]);
        match role {
            "system" => {
                system.push(
                    json!({"type":"text","text":m["content"],"cache_control":{"type":"ephemeral"}}),
                );
                continue;
            }
            "tool" => {
                role = "user";
                blocks.push(json!({"type":"tool_result","tool_use_id":m["tool_call_id"],"content":m["content"]}));
            }
            _ => {
                if !string(&m["content"]).is_empty() {
                    blocks.push(json!({"type":"text","text":m["content"]}))
                }
                if let Some(ts) = m["tool_calls"].as_array() {
                    for t in ts {
                        blocks.push(json!({"type":"tool_use","id":t["id"],"name":t["function"]["name"],"input":serde_json::from_str::<Value>(string(&t["function"]["arguments"])).unwrap_or(Value::Null)}));
                    }
                }
            }
        }
        conversation.push(json!({"role":role,"content":blocks}));
    }
    let mut ts: Vec<_> = tools
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| {
            let f = &t["function"];
            json!({"name":f["name"],"description":f["description"],"input_schema":f["parameters"]})
        })
        .collect();
    if let Some(last) = ts.last_mut() {
        last["cache_control"] = json!({"type":"ephemeral"})
    }
    json!({"model":cfg.model,"system":system,"messages":conversation,"tools":ts,"tool_choice":{"type":"auto"},"max_tokens":limit,"stream":true})
}
