pub mod agnes_ai;
pub mod claude_code;
pub mod openai_codex;
pub mod openrouter;
use crate::error::{invalid, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub provider: String,
    pub model: String,
    pub api_key: String,
    pub auth_mode: String,
    pub agnes_base_url: String,
    pub max_steps: usize,
    pub max_tokens: u64,
    pub max_cost_usd: Option<f64>,
    pub usd_idr_rate: f64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            provider: "codex".into(),
            model: "gpt-4.1".into(),
            api_key: String::new(),
            auth_mode: "api_key".into(),
            agnes_base_url: "https://apihub.agnes-ai.com/v1".into(),
            max_steps: 12,
            max_tokens: 32000,
            max_cost_usd: None,
            usd_idr_rate: 16000.,
        }
    }
}
impl Config {
    pub fn provider_id(&self) -> Result<&'static str> {
        match self.provider.as_str() {
            "codex" | "openai_codex" => Ok("openai_codex"),
            "claude" | "claude_code" => Ok("claude_code"),
            "agnes" | "agnes_ai" => Ok("agnes_ai"),
            "openrouter" => Ok("openrouter"),
            _ => Err(invalid("Unknown provider")),
        }
    }
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt: u64,
    pub cached: u64,
    pub cache_write: u64,
    pub completion: u64,
    pub reasoning: u64,
    pub total: u64,
    pub cost: Option<f64>,
}
fn count(v: &Value, k: &str) -> u64 {
    v[k].as_u64().unwrap_or(0)
}
impl TokenUsage {
    pub fn parse(v: &Value, anthropic: bool) -> Self {
        let cached = if anthropic {
            count(v, "cache_read_input_tokens")
        } else {
            count(&v["prompt_tokens_details"], "cached_tokens")
                .max(count(&v["input_tokens_details"], "cached_tokens"))
                .max(count(v, "cached_input_tokens"))
        };
        let cache_write = count(v, "cache_creation_input_tokens");
        let input = if anthropic {
            count(v, "input_tokens") + cached + cache_write
        } else {
            count(v, "prompt_tokens").max(count(v, "input_tokens"))
        };
        let completion = count(v, "completion_tokens").max(count(v, "output_tokens"));
        Self {
            prompt: input.saturating_sub(cached),
            cached,
            cache_write,
            completion,
            reasoning: count(&v["completion_tokens_details"], "reasoning_tokens")
                .max(count(&v["output_tokens_details"], "reasoning_tokens")),
            total: v["total_tokens"].as_u64().unwrap_or(input + completion),
            cost: v["cost"].as_f64(),
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}
#[derive(Default, Debug)]
pub struct Reply {
    pub text: String,
    pub calls: Vec<ToolCall>,
    pub usage: TokenUsage,
}
#[async_trait::async_trait]
pub trait LlmProvider {
    async fn turn(
        &self,
        messages: &[Value],
        tools: &Value,
        limit: u64,
        status: &(dyn for<'s> Fn(&'s str) + Send + Sync),
    ) -> Result<Reply>;
}
pub struct Adapter {
    pub config: Config,
    pub client: reqwest::Client,
}
impl Adapter {
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            config,
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .map_err(invalid)?,
        })
    }
}
#[async_trait::async_trait]
impl LlmProvider for Adapter {
    async fn turn(
        &self,
        messages: &[Value],
        tools: &Value,
        limit: u64,
        status: &(dyn for<'s> Fn(&'s str) + Send + Sync),
    ) -> Result<Reply> {
        let cfg = &self.config;
        let id = cfg.provider_id()?;
        if cfg.auth_mode.ends_with("_cli") {
            return openai_codex::local(cfg, messages, tools).await;
        }
        let (request, body, mode) = if id == "claude_code" {
            (
                claude_code::request(&self.client, cfg),
                claude_code::body(cfg, messages, tools, limit),
                "claude",
            )
        } else if id == "openai_codex" && cfg.auth_mode == "responses" {
            (
                self.client
                    .post("https://api.openai.com/v1/responses")
                    .bearer_auth(&cfg.api_key),
                openai_codex::responses(cfg, messages, tools, limit),
                "responses",
            )
        } else {
            let mut b = json!({"model":cfg.model,"messages":messages,"tools":tools,"tool_choice":"auto","stream":true,"stream_options":{"include_usage":true}});
            let req = match id {
                "openrouter" => {
                    b["usage"] = json!({"include":true});
                    openrouter::request(&self.client, cfg)
                }
                "agnes_ai" => agnes_ai::request(&self.client, cfg),
                _ => self
                    .client
                    .post("https://api.openai.com/v1/chat/completions")
                    .bearer_auth(&cfg.api_key),
            };
            b[if id == "openai_codex" {
                "max_completion_tokens"
            } else {
                "max_tokens"
            }] = json!(limit);
            (req, b, "chat")
        };
        let mut resp = request
            .json(&body)
            .send()
            .await
            .map_err(invalid)?
            .error_for_status()
            .map_err(invalid)?;
        let mut stream = Stream::default();
        let mut bytes = vec![];
        while let Some(chunk) = resp.chunk().await.map_err(invalid)? {
            bytes.extend(chunk);
            while let Some(i) = bytes.iter().position(|b| *b == b'\n') {
                let line = bytes.drain(..=i).collect::<Vec<_>>();
                stream.line(mode, &line, status)?;
            }
        }
        if !bytes.is_empty() {
            stream.line(mode, &bytes, status)?
        }
        stream.finish()
    }
}
#[derive(Default)]
struct Stream {
    reply: Reply,
    calls: BTreeMap<u64, ToolCall>,
    usage: Value,
    done: bool,
    anthropic: bool,
}
fn string(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
impl Stream {
    fn line(
        &mut self,
        mode: &str,
        line: &[u8],
        status: &(dyn for<'s> Fn(&'s str) + Send + Sync),
    ) -> Result<()> {
        let line = std::str::from_utf8(line).map_err(invalid)?.trim();
        let Some(data) = line.strip_prefix("data:") else {
            return Ok(());
        };
        let data = data.trim();
        if data == "[DONE]" {
            self.done = true;
            return Ok(());
        }
        let v: Value = serde_json::from_str(data)?;
        if !v["error"].is_null() || v["type"] == "error" {
            return Err(invalid("Provider reported a stream error"));
        }
        let mut content = "";
        match mode {
            "claude" => {
                self.anthropic = true;
                match string(&v["type"]) {
                    "message_start" => self.usage = v["message"]["usage"].clone(),
                    "message_delta" => {
                        if let Some(u) = v["usage"].as_object() {
                            for (k, n) in u {
                                self.usage[k] = n.clone()
                            }
                        }
                    }
                    "content_block_start" if v["content_block"]["type"] == "tool_use" => {
                        let b = &v["content_block"];
                        self.calls.insert(
                            count(&v, "index"),
                            ToolCall {
                                id: string(&b["id"]).into(),
                                name: string(&b["name"]).into(),
                                arguments: String::new(),
                            },
                        );
                    }
                    "content_block_delta" => {
                        let d = &v["delta"];
                        content = string(&d["text"]);
                        if let Some(c) = self.calls.get_mut(&count(&v, "index")) {
                            c.arguments.push_str(string(&d["partial_json"]));
                        }
                    }
                    "content_block_stop" => {
                        if let Some(call) = self.calls.get_mut(&count(&v, "index")) {
                            if call.arguments.is_empty() {
                                call.arguments = "{}".into();
                            }
                        }
                    }
                    "message_stop" => self.done = true,
                    _ => {}
                }
            }
            "responses" => match string(&v["type"]) {
                "response.output_text.delta" => content = string(&v["delta"]),
                "response.output_item.done" if v["item"]["type"] == "function_call" => {
                    let i = &v["item"];
                    self.calls.insert(
                        count(&v, "output_index"),
                        ToolCall {
                            id: string(&i["call_id"]).into(),
                            name: string(&i["name"]).into(),
                            arguments: string(&i["arguments"]).into(),
                        },
                    );
                }
                "response.completed" => {
                    self.done = true;
                    self.usage = v["response"]["usage"].clone();
                }
                _ => {}
            },
            _ => {
                if v["usage"].is_object() {
                    self.usage = v["usage"].clone()
                }
                let d = &v["choices"][0]["delta"];
                content = string(&d["content"]);
                if let Some(calls) = d["tool_calls"].as_array() {
                    for t in calls {
                        let c = self.calls.entry(count(t, "index")).or_default();
                        c.id.push_str(string(&t["id"]));
                        c.name.push_str(string(&t["function"]["name"]));
                        c.arguments.push_str(string(&t["function"]["arguments"]));
                    }
                }
            }
        }
        if !content.is_empty() {
            status(content);
            self.reply.text.push_str(content)
        }
        Ok(())
    }
    fn finish(mut self) -> Result<Reply> {
        if !self.done || !self.usage.is_object() {
            return Err(invalid("Incomplete provider stream or missing usage"));
        }
        self.reply.calls = self.calls.into_values().collect();
        self.reply.usage = TokenUsage::parse(&self.usage, self.anthropic);
        Ok(self.reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_stream_reassembles_tool_arguments_and_usage() {
        for id in ["codex", "agnes", "openrouter"] {
            let config = Config {
                provider: id.into(),
                ..Default::default()
            };
            assert!(config.provider_id().is_ok());
            let mut stream = Stream::default();
            for frame in [
                json!({"choices":[{"delta":{"tool_calls":[{"index":0,"id":"x","function":{"name":"inspect_workbook_profile","arguments":"{"}}]}}]}),
                json!({"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"}"}}]}}]}),
                json!({"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":5,"prompt_tokens_details":{"cached_tokens":3},"completion_tokens_details":{"reasoning_tokens":2},"cost":0.02}}),
            ] {
                stream
                    .line("chat", format!("data: {frame}").as_bytes(), &|_| ())
                    .unwrap();
            }
            stream.line("chat", b"data: [DONE]", &|_| ()).unwrap();
            let reply = stream.finish().unwrap();
            assert_eq!(reply.calls[0].arguments, "{}");
            assert_eq!(reply.usage.total, 17);
            assert_eq!(reply.usage.prompt, 9);
            assert_eq!(reply.usage.reasoning, 2);
            assert_eq!(reply.usage.cost, Some(0.02));
        }
    }
    #[test]
    fn anthropic_cache_and_tool_roundtrip() {
        let tools = crate::agent::tools::schemas();
        let msgs = [
            json!({"role":"system","content":"inspect"}),
            json!({"role":"assistant","tool_calls":[{"id":"a","function":{"name":"read_sheet_slice","arguments":"{}"}}]}),
            json!({"role":"tool","tool_call_id":"a","content":"[]"}),
        ];
        let b = claude_code::body(&Config::default(), &msgs, &tools, 100);
        assert_eq!(b["tools"][5]["cache_control"]["type"], "ephemeral");
        assert_eq!(b["messages"][1]["content"][0]["tool_use_id"], "a");
        let resp = openai_codex::responses(&Config::default(), &msgs, &tools, 100);
        assert_eq!(resp["input"][2]["type"], "function_call_output");
        let mut s = Stream::default();
        for frame in [
            json!({"type":"message_start","message":{"usage":{"input_tokens":10,"cache_read_input_tokens":20,"cache_creation_input_tokens":5}}}),
            json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","name":"inspect_workbook_profile","id":"abc"}}),
            json!({"type":"content_block_delta","index":1,"delta":{"partial_json":"{}"}}),
            json!({"type":"message_delta","usage":{"output_tokens":2}}),
            json!({"type":"message_stop"}),
        ] {
            s.line("claude", format!("data: {frame}").as_bytes(), &|_| ())
                .unwrap();
        }
        let out = s.finish().unwrap();
        assert_eq!(out.calls[0].name, "inspect_workbook_profile");
        assert_eq!(out.usage.total, 37);
    }
}
