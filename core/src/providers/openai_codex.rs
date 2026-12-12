use super::*;
pub fn responses(cfg: &Config, messages: &[Value], tools: &Value, limit: u64) -> Value {
    let mut input = vec![];
    for m in messages {
        if m["role"] == "tool" {
            input.push(json!({"type":"function_call_output","call_id":m["tool_call_id"],"output":m["content"]}));
            continue;
        }
        if !string(&m["content"]).is_empty() {
            input.push(json!({"role":m["role"],"content":m["content"]}));
        }
        if let Some(ts) = m["tool_calls"].as_array() {
            for t in ts {
                input.push(json!({"type":"function_call","name":t["function"]["name"],"arguments":t["function"]["arguments"],"call_id":t["id"]}));
            }
        }
    }
    let ts: Vec<_> = tools
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| {
            let mut f = t["function"].clone();
            f["type"] = json!("function");
            f
        })
        .collect();
    json!({"model":cfg.model,"input":input,"tools":ts,"tool_choice":"auto","stream":true,"max_output_tokens":limit})
}
pub async fn local(cfg: &Config, messages: &[Value], tools: &Value) -> Result<Reply> {
    if cfg!(target_os = "android") {
        return Err(invalid("Local CLI authentication requires desktop"));
    }
    use std::process::Stdio;
    use tokio::{io::AsyncWriteExt, process::Command};
    let claude = match (cfg.provider_id()?, cfg.auth_mode.as_str()) {
        ("openai_codex", "codex_cli") => false,
        ("claude_code", "claude_cli") => true,
        _ => return Err(invalid("Mismatched local provider")),
    };
    let mut cmd = Command::new(if claude { "claude" } else { "codex" });
    if claude {
        cmd.args([
            "-p",
            "--output-format",
            "json",
            "--tools",
            "",
            "--model",
            &cfg.model,
        ]);
    } else {
        cmd.args([
            "exec",
            "--json",
            "--skip-git-repo-check",
            "--sandbox",
            "read-only",
            "--model",
            &cfg.model,
            "-",
        ]);
    }
    let dir = tempfile::tempdir()?;
    let mut child = cmd
        .current_dir(dir.path())
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let prompt=json!({"instructions":"Respond only with JSON containing text (string) and calls (array of {id,name,arguments}, arguments is a JSON-encoded string). Request only the supplied workbook tools.","tools":tools,"messages":messages}).to_string();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(prompt.as_bytes())
        .await?;
    let out = tokio::time::timeout(
        std::time::Duration::from_secs(180),
        child.wait_with_output(),
    )
    .await
    .map_err(invalid)??;
    if !out.status.success() {
        return Err(invalid(format!(
            "Local provider exited with {}",
            out.status
        )));
    }
    let stdout = String::from_utf8(out.stdout).map_err(invalid)?;
    let (mut result, mut usage) = (String::new(), Value::Null);
    let mut cost = None;
    if claude {
        let v: Value = serde_json::from_str(&stdout)?;
        result = string(&v["result"]).into();
        usage = v["usage"].clone();
        cost = v["total_cost_usd"].as_f64()
    } else {
        for line in stdout.lines() {
            let v: Value = serde_json::from_str(line)?;
            if v["item"]["type"] == "agent_message" {
                result = string(&v["item"]["text"]).into()
            }
            if v["usage"].is_object() {
                usage = v["usage"].clone()
            }
        }
    }
    if usage.is_null() {
        return Err(invalid("Local CLI returned no usage"));
    }
    let v: Value = serde_json::from_str(result.trim())?;
    let mut u = TokenUsage::parse(&usage, claude);
    u.cost = cost;
    Ok(Reply {
        text: string(&v["text"]).into(),
        calls: serde_json::from_value(v["calls"].clone())?,
        usage: u,
    })
}
