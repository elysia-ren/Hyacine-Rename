// ai.rs —— AI 侧车客户端（hrp-ai/1 行 JSON）：路径解析、请求构造、终结行解析、规则转换
// 与 Aine 侧 ai_bridge.aine 同协议；复杂易错环节放 Rust（§8.5 原则）。
use crate::engine::{__Map, __Val, HrRule};
use serde_json::{json, Value};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub fn sidecar_path() -> Option<String> {
    if let Ok(p) = std::env::var("HYACINE_AI_SIDECAR") {
        if std::path::Path::new(&p).exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let cand = dir.join("ai").join("hyacine-ai.exe");
            if cand.exists() {
                return Some(cand.to_string_lossy().into_owned());
            }
            let dev = dir
                .join("..")
                .join("ai-sidecar")
                .join("target")
                .join("release")
                .join("hyacine-ai.exe");
            if dev.exists() {
                return Some(dev.to_string_lossy().into_owned());
            }
        }
    }
    let rel = std::path::Path::new("../ai-sidecar/target/release/hyacine-ai.exe");
    if rel.exists() {
        return Some(rel.to_string_lossy().into_owned());
    }
    let rel2 = std::path::Path::new("ai-sidecar/target/release/hyacine-ai.exe");
    if rel2.exists() {
        return Some(rel2.to_string_lossy().into_owned());
    }
    None
}

// 生成规则组：spawn 侧车 → stdin 请求 → stdout 取恰好一个 final
// target: "rules"（生成规则组）或 "jscript"（生成 JS 脚本，转为 jscript 类型规则返回）
// cfg: 设置对象（endpoint_url/model_id/protocol/api_key/demo）——真实部署时组装
// deployment_config（Umber 格式：id/protocol/endpoint_url/model_id/credential_ref）与凭据
// spawn 侧车 → 写请求 → 等待退出 → 解析恰好一个 final 行（ev/错误约定见 hrp-ai/1）
fn spawn_final(exe: &str, req: Value) -> Result<Value, String> {
    use std::io::Read;
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    // 超时上限：侧车卡死时不能把 dispatch 线程永久占住
    const TIMEOUT: Duration = Duration::from_secs(30);

    let text_req = req.to_string();
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW：生成时不弹命令行窗
        .spawn()
        .map_err(|e| format!("侧车启动失败: {}", e))?;

    // 写入请求后立即关闭 stdin（侧车读到 EOF 才会收尾）
    if let Some(mut sin) = child.stdin.take() {
        sin.write_all(text_req.as_bytes())
            .map_err(|e| format!("请求写入失败: {}", e))?;
    }

    // 另行线程读 stdout，避免管道写满导致子进程阻塞
    let mut out_pipe = child.stdout.take().ok_or("侧车 stdout 不可用")?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = out_pipe.read_to_end(&mut buf);
        buf
    });

    let deadline = Instant::now() + TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("侧车 {} 秒无响应，已终止", TIMEOUT.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(format!("等待侧车失败: {}", e)),
        }
    }
    let stdout_buf = reader.join().unwrap_or_default();
    let text = String::from_utf8_lossy(&stdout_buf);
    let final_line = text.lines().filter(|l| !l.trim().is_empty()).last().unwrap_or("");
    if final_line.is_empty() {
        return Err("侧车无输出".into());
    }
    let obj: Value = serde_json::from_str(final_line).map_err(|e| format!("终结行非法: {}", e))?;
    if obj.get("ev").and_then(|v| v.as_str()) != Some("final") {
        return Err("侧车未交付终结事件".into());
    }
    if let Some(err) = obj.get("error").and_then(|v| v.as_str()) {
        let hint = obj.get("hint").and_then(|v| v.as_str()).unwrap_or("");
        return Err(if hint.is_empty() {
            err.to_string()
        } else {
            format!("{}（{}）", err, hint)
        });
    }
    Ok(obj)
}

// 请求装配公共段：目录路径 / 演示模式 / 部署+凭据（Umber 格式）
fn attach_deployment(req: &mut Value, cfg: Option<&Value>, catalog_path: Option<&str>, demo_force: bool) -> Result<(), String> {
    if let Some(o) = req.as_object_mut() {
        if let Some(cp) = catalog_path {
            if !cp.is_empty() {
                o.insert("catalog_path".into(), json!(cp));
            }
        }
        let demo = cfg.and_then(|c| c.get("demo")).and_then(|v| v.as_bool()).unwrap_or(false);
        let endpoint = cfg.and_then(|c| c.get("endpoint_url")).and_then(|v| v.as_str()).unwrap_or("");
        let model = cfg.and_then(|c| c.get("model_id")).and_then(|v| v.as_str()).unwrap_or("");
        let key = cfg.and_then(|c| c.get("api_key")).and_then(|v| v.as_str()).unwrap_or("");
        let protocol = cfg.and_then(|c| c.get("protocol")).and_then(|v| v.as_str()).unwrap_or("openai_chat");
        if demo || demo_force {
            o.insert("demo".into(), json!(true));
        } else if !endpoint.is_empty() && !model.is_empty() && !key.is_empty() {
            let dep = json!({
                "id": "dep-1",
                "protocol": protocol,
                "endpoint_url": endpoint,
                "model_id": model,
                "credential_ref": "default/api_key",
            });
            o.insert("deployment_config".into(), dep);
            o.insert("credential_ref".into(), json!("default/api_key"));
            o.insert("credential_secret".into(), json!(key));
        } else {
            return Err("未配置部署且未开演示模式：请在设置填写部署地址/模型/Key，或开启演示".into());
        }
    }
    Ok(())
}

pub fn generate(
    exe: &str,
    prompt: &str,
    samples: &[String],
    target: &str,
    cfg: Option<&Value>,
    catalog_path: Option<&str>,
    round: Option<&Value>,
) -> Result<Vec<HrRule>, String> {
    let mut ctx = String::from("{");
    if !samples.is_empty() {
        ctx.push_str("\"sample\":[");
        for (i, s) in samples.iter().enumerate() {
            if i > 0 {
                ctx.push(',');
            }
            ctx.push_str(&serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()));
        }
        ctx.push(']');
    }
    ctx.push('}');
    let mut req = json!({
        "id": 1,
        "op": "generate",
        "target": target,
        "nl": prompt,
        "context": serde_json::from_str::<Value>(&ctx).unwrap_or(Value::Object(Default::default())),
    });
    attach_deployment(&mut req, cfg, catalog_path, false)?;
    if let Some(o) = req.as_object_mut() {
        if let Some(r) = round {
            o.insert("round".into(), r.clone());
        }
    }
    let obj = spawn_final(exe, req)?;
    let mut rules = Vec::new();
    let payload = obj.get("payload").cloned().unwrap_or(Value::Null);
    if target == "jscript" {
        // 脚本产物 → script/jscript 类型规则（参数键 source）
        let code = payload
            .get("code")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_default();
        if code.is_empty() {
            return Err("AI 未返回脚本源码".into());
        }
        let mut body = __Map::<__Val>::new();
        body.insert("source".to_string(), code.into());
        rules.push(HrRule {
            id: "ai-jscript".into(),
            kind: target.to_string(),
            enabled: true,
            scope_stem: true,
            scope_ext: false,
            protect: vec![],
            body,
        });
        return Ok(rules);
    }
    if let Some(arr) = payload.get("rules").and_then(|r| r.as_array()) {
        for (i, r) in arr.iter().enumerate() {
            let body_val = r
                .get("body")
                .cloned()
                .unwrap_or(Value::Object(Default::default()));
            let protect: Vec<String> = r
                .get("protect")
                .and_then(|p| p.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            rules.push(HrRule {
                id: r.get("id").and_then(|v| v.as_str()).map(String::from).unwrap_or(format!("ai{}", i)),
                kind: r.get("kind").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| "replace".into()),
                enabled: r.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true),
                scope_stem: r.get("scope").and_then(|s| s.get("stem")).and_then(|v| v.as_bool()).unwrap_or(true),
                scope_ext: r.get("scope").and_then(|s| s.get("ext")).and_then(|v| v.as_bool()).unwrap_or(false),
                protect,
                body: jval_to_map(&body_val),
            });
        }
    }
    if rules.is_empty() {
        let raw = payload.get("raw").and_then(|v| v.as_str()).unwrap_or("");
        return Err(if raw.is_empty() {
            "AI 未返回可用规则组".into()
        } else {
            format!("AI 未返回可用规则组（原始输出: {}）", raw)
        });
    }
    Ok(rules)
}


// JSON → 引擎动态值（null 跳过；对象=Map、数组=Vec、标量按 From）
pub(crate) fn jval_to_val(v: &Value) -> __Val {
    match v {
        Value::Bool(b) => (*b).into(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.into()
            } else {
                n.as_f64().unwrap_or(0.0).into()
            }
        }
        Value::String(s) => s.clone().into(),
        Value::Array(items) => __Val::V(items.iter().map(jval_to_val).collect()),
        Value::Object(_) => __Val::M(jval_to_map(v)),
        _ => __Val::N,
    }
}

fn jval_to_map(v: &Value) -> __Map<__Val> {
    let mut m = __Map::<__Val>::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            if val.is_null() {
                continue;
            }
            m.insert(k.clone(), jval_to_val(val));
        }
    }
    m
}

pub fn discover_models(exe: &str, cfg: Option<&Value>) -> Result<Value, String> {
    let mut req = json!({ "id": 1, "op": "discover" });
    let demo = cfg.and_then(|c| c.get("demo")).and_then(|v| v.as_bool()).unwrap_or(false);
    let endpoint = cfg.and_then(|c| c.get("endpoint_url")).and_then(|v| v.as_str()).unwrap_or("");
    let key = cfg.and_then(|c| c.get("api_key")).and_then(|v| v.as_str()).unwrap_or("");
    let protocol = cfg.and_then(|c| c.get("protocol")).and_then(|v| v.as_str()).unwrap_or("openai_chat");
    if demo {
        req["demo"] = json!(true);
    }
    req["endpoint_url"] = json!(endpoint);
    req["protocol"] = json!(protocol);
    req["api_key"] = json!(key);
    let obj = spawn_final(exe, req)?;
    Ok(obj.get("payload").cloned().unwrap_or(json!({})))
}
