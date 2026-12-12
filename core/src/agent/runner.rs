use super::tools::{schemas, Session};
use crate::{
    analytics::{db, pricing},
    error::{invalid, Result},
    excel,
    providers::{Adapter, Config, LlmProvider},
};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{path::Path, time::Instant};
pub type Event<'a> = dyn Fn(&str, Value) + Sync + Send + 'a;
#[allow(clippy::too_many_arguments)] // agent entry point mirrors CLI/Android call sites
pub async fn run(
    cfg: &Config,
    dbase: &Connection,
    input: &Path,
    output: &Path,
    instruction: &str,
    dry: bool,
    history: &mut Vec<Value>,
    events: &Event<'_>,
    confirm: &dyn Fn(&Value) -> bool,
) -> Result<Value> {
    let client = Adapter::new(cfg.clone())?;
    let book = excel::profiler::load_xlsx(input)?;
    let mut session = Session {
        book,
        pending: None,
        size: std::fs::metadata(input)?.len(),
    };
    if cfg.max_cost_usd.is_some() && pricing::rates(dbase, cfg)?.is_none() {
        return Err(invalid(
            "A cost budget requires known pricing for the selected model",
        ));
    }
    if history.is_empty() {
        history.push(json!({"role":"system","content":super::prompts::SYSTEM}))
    }
    history.push(json!({"role":"user","content":instruction}));
    let tools = schemas();
    let id = uuid::Uuid::new_v4().to_string();
    let mut tokens = 0;
    let mut cost = 0.;
    let mut unpriced = 0;
    let mut committed = false;
    let mut last_diff = Value::Null;
    let (mut prompt, mut cached, mut reasoning, mut completion, mut latency) = (0, 0, 0, 0, 0);
    for step in 0..cfg.max_steps {
        if tokens >= cfg.max_tokens || cfg.max_cost_usd.is_some_and(|v| cost >= v) {
            return Err(invalid("Session budget reached"));
        }
        events("Thinking", json!({"step":step+1}));
        let start = Instant::now();
        let reply = client
            .turn(history, &tools, (cfg.max_tokens - tokens).min(4096), &|v| {
                events("Text", json!(v))
            })
            .await?;
        let ms = start.elapsed().as_millis() as u64;
        let amount = db::record(
            dbase,
            &id,
            cfg,
            &reply.usage,
            if step == 0 {
                "profile_reasoning"
            } else if session.pending.is_some() {
                "plan_review"
            } else {
                "tool_loop"
            },
            ms,
            input,
        )?;
        cost += amount.unwrap_or(0.);
        unpriced += u32::from(amount.is_none());
        tokens += reply.usage.total;
        prompt += reply.usage.prompt;
        cached += reply.usage.cached;
        reasoning += reply.usage.reasoning;
        completion += reply.usage.completion;
        latency += ms;
        let receipt = json!({"session_id":id,"prompt":prompt,"cached":cached,"reasoning":reasoning,"completion":completion,"total":tokens,"latency_ms":latency,"cost_usd":cost,"cost_idr":cost*cfg.usd_idr_rate,"unpriced_requests":unpriced});
        events("Usage", receipt.clone());
        let mut msg = json!({"role":"assistant","content":reply.text});
        if !reply.calls.is_empty() {
            msg["tool_calls"]=json!(reply.calls.iter().map(|t|json!({"id":t.id,"type":"function","function":{"name":t.name,"arguments":t.arguments}})).collect::<Vec<_>>());
        }
        history.push(msg);
        if reply.calls.is_empty() {
            events("FinalSummary", json!(reply.text));
            return Ok(
                json!({"summary":reply.text,"committed":committed,"diff":last_diff,"receipt":receipt}),
            );
        }
        if tokens > cfg.max_tokens || cfg.max_cost_usd.is_some_and(|v| cost > v) {
            return Err(invalid("Provider usage exceeded session budget"));
        }
        for call in reply.calls {
            events("ToolCallStarted", json!(call.name));
            let response = (|| -> Result<Value> {
                let a = serde_json::from_str::<Value>(&call.arguments)?;
                if call.name == "commit_transform_plan" {
                    let p = session
                        .pending
                        .as_ref()
                        .ok_or_else(|| invalid("No preview available"))?;
                    if a["plan_id"] != p.id {
                        return Err(invalid("Stale plan identifier"));
                    }
                    let details =
                        json!({"plan":p.plan,"diff":p.diff,"receipt":receipt,"output":output});
                    if dry || !confirm(&details) {
                        session.pending = None;
                        return Ok(json!({"committed":false,"dry_run":dry,"decision":"finished"}));
                    }
                    excel::save(&p.book, input, output, true)?;
                    let p = session.pending.take().unwrap();
                    let rows = session
                        .book
                        .get_sheet_collection()
                        .iter()
                        .map(|s| {
                            let (h, e) = excel::profiler::bounds(s);
                            e.saturating_sub(h)
                        })
                        .sum::<u32>();
                    dbase.execute("UPDATE usage_ledger SET rows_processed=? WHERE rowid=(SELECT MAX(rowid) FROM usage_ledger WHERE session_id=?)",rusqlite::params![rows,id]).map_err(invalid)?;
                    session.book = p.book;
                    committed = true;
                    return Ok(json!({"committed":true,"output":output}));
                }
                let result = session.query(&call.name, &a)?;
                if call.name == "preview_transform_plan" {
                    last_diff = result["diff"].clone();
                    events(
                        "DiffReady",
                        json!({"plan":a,"diff":last_diff,"receipt":receipt}),
                    );
                }
                Ok(result)
            })();
            let result = match response {
                Ok(v) => v,
                Err(e) => json!({"error":e.to_string()}),
            };
            events(
                "ToolCallCompleted",
                json!({"tool":call.name,"error":result.get("error")}),
            );
            history
                .push(json!({"role":"tool","tool_call_id":call.id,"content":result.to_string()}));
        }
    }
    Err(invalid("Agent reached the configured step limit"))
}
