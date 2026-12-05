// hyacine-ai —— Hyacine Rename AI 侧车（hrp-ai/1 协议）
//
// 职责（D-09/D-11）：AI 全部复杂逻辑在此（Rust），Aine 侧只做行 JSON 薄壳。
// 运行时：直接依赖 umber-ffi crate（进程内静态链接，不走 C ABI DLL——
// 那是给非 Rust 宿主的；Rust 宿主按 Umber 文档 §6.3 直依赖）。
//
// 协议：stdin 每行一个请求；每请求恰好一行 final 终结；失败保留已产出 delta。
//   请求: {"id":1,"op":"generate","target":"rules|script","nl":"...",
//          "context":{...},"demo":true,
//          "deployment_config":{...},"credential_ref":"...","credential_secret":"...",
//          "catalog_path":"..."}
//   过程: {"id":1,"ev":"delta","t":"..."}
//   终结: {"id":1,"ev":"final","payload":{...}} 或 {"id":1,"ev":"final","error":"...","partial":"..."}
//
// 验收纪律（Umber §9）：未配置且未开 demo → NOT_CONFIGURED（不静默假数据）；
// 恰好一个终结事件；失败/取消时保留已产出内容。

use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::os::raw::c_char;

use umber_ffi::{
    runtime_init, runtime_load_catalog, runtime_set_credential, runtime_set_deployment,
    runtime_set_demo, runtime_shutdown, runtime_status, runtime_stream_cancel,
    runtime_stream_close, runtime_stream_next, runtime_stream_open, runtime_string_free,
    CUmerEvent, UmerStream,
};

const ABI_OK: i32 = 0;
const ABI_EVENT: i32 = 1;
const ABI_WOULD_BLOCK: i32 = 2;
const ERR_NOT_CONFIGURED: i32 = -5;

// ---- 提示词模板（按 target）----

fn system_prompt(target: &str) -> String {
    if target == "rules" {
        return "你是 Windows 批量重命名工具 Hyacine Rename 的规则生成器。\
用户给出自然语言意图与样例文件名，你输出一个 JSON 数组，每项是一条重命名规则。\
每条规则形如 {\"kind\":\"...\",\"enabled\":true,\"scope\":{\"stem\":true,\"ext\":false},\"body\":{...}}。\
kind 可选：replace/case/insert/remove/trim/number/extension/sanitise/template/move_into/csv_map。\
body 字段：replace={find,with,regex,case_sensitive,all}；case={style:lower|upper|title|sentence|camel|pascal|snake|kebab}；\
insert={text,at:prefix|suffix|index|before|after,index,marker,all}；remove={what:chars|word|range|digits|duplicates,...}；\
trim={whitespace,collapse_spaces,chars}；number={start,step,pad,at:prefix|suffix,reset_per_folder,sort}；\
extension={mode:set|fill|lower|upper|remove,ext}；sanitise={illegal,collapse_spaces,transliterate,trim_dots_spaces,replacement}；\
template={template}（token：%name% %ext% %counter% %counter:N% %n:a..b% %parent% %size% %hash:crc32% %mtime:Y-m-d%）；\
move_into={template}（子目录模板，禁止绝对路径与 ..）。\
这可能是多轮迭代：若提供了本轮对话历史与预览结果，请结合全部历史输出【完整】的新规则组 JSON（整组替换，不是增量）。\
只输出 JSON 数组本身，不要解释，不要代码围栏。".to_string()
    }
    if target == "jscript" {
        return "你是 Windows 批量重命名工具 Hyacine Rename 的 JavaScript 脚本生成器。\
输出一个完整的 JavaScript 函数定义：function rename(ctx){...}，\
ctx 字段：name（完整文件名，含扩展名）/ ext（不含点的扩展名）/ dir（所在目录）/ index（从 1 开始的计数）。\
必须 return 新的完整文件名字符串；返回原文件名表示不改名。\
脚本在独立沙箱里同步执行：可用 String / Number / Math / RegExp / Array / JSON 等标准内置，禁止 DOM、window、fetch、XMLHttpRequest、require、import、Promise/async（超 5 秒会被中断）。\
只输出 function rename(ctx){...} 这一份代码，不要其他顶层语句，不要解释，不要代码围栏。".to_string()
    }
    // 未知目标按规则组处理（Aine 脚本已移除）
    system_prompt("rules")
}

fn user_prompt(nl: &str, context: &Value) -> String {
    let mut s = String::from("意图：");
    s.push_str(nl);
    if let Some(samples) = context.get("sample").and_then(|v| v.as_array()) {
        s.push_str("\n样例文件名：");
        for (i, v) in samples.iter().enumerate() {
            if i > 0 {
                s.push_str("、");
            }
            s.push_str(&v.to_string().replace('"', ""));
        }
    }
    if let Some(exts) = context.get("exts").and_then(|v| v.as_array()) {
        s.push_str("\n涉及的扩展名：");
        for (i, v) in exts.iter().enumerate() {
            if i > 0 {
                s.push_str("、");
            }
            s.push_str(&v.to_string().replace('"', ""));
        }
    }
    s
}

// 多轮迭代：渲染本轮完整对话历史（短期上下文；轮结束即弃，不做长期存储）
fn round_prompt(round: &Value) -> String {
    let hist = match round.get("history").and_then(|h| h.as_array()) {
        Some(h) if !h.is_empty() => h,
        _ => return String::new(),
    };
    let mut s = String::from("\n\n【本轮对话历史（短期上下文，按序）】");
    for t in hist {
        let kind = t.get("kind").and_then(|v| v.as_str()).unwrap_or("");
        let text = t.get("text").and_then(|v| v.as_str()).unwrap_or("");
        match kind {
            "ask" => {
                s.push_str("\n用户最初需求：");
                s.push_str(text);
            }
            "reply" => {
                s.push_str("\n（AI 曾生成过规则组）");
            }
            "feedback" => {
                s.push_str("\n用户反馈：");
                if text.is_empty() {
                    s.push_str("（未填写补充说明，按预览结果自行判断如何调整）");
                } else {
                    s.push_str(text);
                }
                if let Some(prev) = t.get("preview").and_then(|p| p.as_array()) {
                    s.push_str("\n当前预览（前几行，from → to [状态]）：");
                    for r in prev.iter().take(8) {
                        let from = r.get("from").and_then(|v| v.as_str()).unwrap_or("");
                        let to = r.get("to").and_then(|v| v.as_str()).unwrap_or("");
                        let st = r.get("status").and_then(|v| v.as_str()).unwrap_or("");
                        s.push_str(&format!("\n  {} → {} [{}]", from, to, st));
                    }
                }
            }
            _ => {}
        }
    }
    s.push_str("\n请结合全部历史与预览结果，输出完整的新结果（整组替换此前生成）。");
    s
}

// ---- 事件处理 ----

// FFI 字符串统一 NUL 结尾传递（vendor umber-ffi 按CStr读取并校验 len 一致）
fn cbuf(s: &str) -> (Vec<u8>, usize) {
    let mut v = Vec::with_capacity(s.len() + 1);
    v.extend_from_slice(s.as_bytes());
    v.push(0);
    let len = v.len() - 1;
    (v, len)
}

fn emit(id: u64, ev: &str, t: &str) {
    let line = json!({"id": id, "ev": ev, "t": t});
    let _ = writeln!(std::io::stdout(), "{}", line);
    let _ = std::io::stdout().flush();
}

fn handle_generate(id: u64, req: &Value) -> i32 {
    unsafe {
        let rt = runtime_init();
        if rt.is_null() {
            let line = json!({"id": id, "ev": "final", "error": "runtime_init 失败"});
            let _ = writeln!(std::io::stdout(), "{}", line);
            return 1;
        }
        // 部署 / 凭据 / 目录（可选；全空且显式 demo 时走内置假流）
        let demo = req.get("demo").and_then(|v| v.as_bool()).unwrap_or(false);
        let mut configured_deployment = false;
        if let Some(dc) = req.get("deployment_config") {
            let cfg = dc.to_string();
            let (cfg_b, cfg_len) = cbuf(&cfg);
            let rc = runtime_set_deployment(rt, cfg_b.as_ptr() as *const i8, cfg_len);
            configured_deployment = rc == ABI_OK;
        }
        if let (Some(cr), Some(sec)) = (
            req.get("credential_ref").and_then(|v| v.as_str()),
            req.get("credential_secret").and_then(|v| v.as_str()),
        ) {
            let (cr_b, _) = cbuf(cr);
            let (sec_b, _) = cbuf(sec);
            let _ = runtime_set_credential(rt, cr_b.as_ptr() as *const i8, sec_b.as_ptr() as *const i8);
        }
        if let Some(cp) = req.get("catalog_path").and_then(|v| v.as_str()) {
            let (cp_b, _) = cbuf(cp);
            let _ = runtime_load_catalog(rt, cp_b.as_ptr() as *const i8);
        }
        if demo {
            runtime_set_demo(rt, 1);
        }
        let target = req.get("target").and_then(|v| v.as_str()).unwrap_or("rules").to_string();
        let nl = req.get("nl").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let context = req.get("context").cloned().unwrap_or(json!({}));
        let model = req
            .get("deployment")
            .and_then(|v| v.as_str())
            .unwrap_or("dep-1")
            .to_string();
        let sys = system_prompt(&target);
        let round = req.get("round").cloned().unwrap_or(Value::Null);
        let mut usr = user_prompt(&nl, &context);
        usr.push_str(&round_prompt(&round));
        let _ = configured_deployment;
        let request = json!({
            "model": model,
            "messages": [
                {"role": "system", "content": [{"type": "text", "text": sys}]},
                {"role": "user", "content": [{"type": "text", "text": usr}]}
            ]
        })
        .to_string();

        let mut stream: *mut UmerStream = std::ptr::null_mut();
        let (req_b, req_len) = cbuf(&request);
        let rc = runtime_stream_open(rt, req_b.as_ptr() as *const i8, req_len, &mut stream);
        if rc == ERR_NOT_CONFIGURED {
            let line = json!({"id": id, "ev": "final", "error": "NOT_CONFIGURED",
                              "hint": "未配置部署/凭据：请在设置中注册部署并写入钥匙串凭据"});
            let _ = writeln!(std::io::stdout(), "{}", line);
            runtime_shutdown(rt);
            return 1;
        }
        if rc != ABI_OK {
            let line = json!({"id": id, "ev": "final", "error": "stream_open 失败"});
            let _ = writeln!(std::io::stdout(), "{}", line);
            runtime_shutdown(rt);
            return 1;
        }

        // 拉流：聚合 text_delta；终结合束
        let mut full_text = String::new();
        let mut terminal: Option<String> = None;
        let mut ev = CUmerEvent { sequence: 0, json: std::ptr::null_mut(), json_len: 0 };
        loop {
            let rc = runtime_stream_next(stream, 30000, &mut ev);
            if rc == ABI_WOULD_BLOCK {
                continue;
            }
            if rc != ABI_EVENT {
                break;
            }
            let slice = std::slice::from_raw_parts(ev.json as *const u8, ev.json_len);
            let text = String::from_utf8_lossy(slice).to_string();
            runtime_string_free(ev.json);
            let parsed: Value = match serde_json::from_str(&text) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let ev_type = parsed
                .get("event")
                .and_then(|e| e.get("type"))
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            match ev_type.as_str() {
                "text_delta" => {
                    let delta = parsed
                        .get("event")
                        .and_then(|e| e.get("delta"))
                        .and_then(|d| d.as_str())
                        .unwrap_or("")
                        .to_string();
                    if !delta.is_empty() {
                        emit(id, "delta", &delta);
                        full_text.push_str(&delta);
                    }
                }
                "completed" => {
                    // Completed 携带完整 response：以 text_content 拼接为权威文本
                    if let Some(resp) = parsed.get("event").and_then(|e| e.get("response")) {
                        if let Some(content) = resp.get("content").and_then(|c| c.as_array()) {
                            full_text.clear();
                            for block in content {
                                if block.get("type").and_then(|t| t.as_str()) == Some("text") {
                                    if let Some(t) = block.get("text").and_then(|t| t.as_str()) {
                                        full_text.push_str(t);
                                    }
                                }
                            }
                        }
                    }
                    terminal = Some("completed".into());
                    break;
                }
                "failed" => {
                    // 失败详情透出（canonical error 的人话在 event 里）
                    let detail = parsed
                        .get("event")
                        .map(|e| serde_json::to_string(e).unwrap_or_default())
                        .unwrap_or_default();
                    terminal = Some(format!("failed|{}", detail));
                    break;
                }
                "cancelled" => {
                    terminal = Some("cancelled".into());
                    break;
                }
                _ => {}
            }
        }
        runtime_stream_cancel(stream);
        runtime_stream_close(stream);
        runtime_shutdown(rt);

        if terminal.as_deref() != Some("completed") {
            // 失败/取消：保留已产出内容（Umber 纪律 §5.2）；failed|{json} → 人话
            let term = terminal.unwrap_or_else(|| "no_terminal".into());
            let err = match term.strip_prefix("failed|") {
                Some(detail) => {
                    // 透传厂商原始拒绝原因（message），便于用户/宿主定位
                    let parsed: Option<Value> = serde_json::from_str::<Value>(detail).ok();
                    let etype = parsed
                        .as_ref()
                        .and_then(|v| v.get("error").and_then(|e| e.get("type")).and_then(|t| t.as_str()).map(String::from))
                        .unwrap_or_default();
                    let emsg = parsed
                        .as_ref()
                        .and_then(|v| v.get("error").and_then(|e| e.get("message")).and_then(|t| t.as_str()).map(String::from))
                        .unwrap_or_default();
                    match etype.as_str() {
                        "empty_response" => "服务端返回了无法解析的空响应——多为协议与部署地址不匹配".to_string(),
                        _ if !emsg.is_empty() => emsg,
                        other if !other.is_empty() => format!("生成失败: {}", other),
                        _ => "生成失败".to_string(),
                    }
                }
                None => term,
            };
            let line = json!({"id": id, "ev": "final", "error": err, "partial": full_text});
            let _ = writeln!(std::io::stdout(), "{}", line);
            return 1;
        }

        // 产物整理：rules → 抽取 JSON 数组；script → 剥代码围栏
        let payload = if target == "rules" {
            let arr = extract_json_array(&full_text);
            json!({"rules": arr, "raw": full_text})
        } else {
            json!({"code": strip_fences(&full_text), "raw": full_text})
        };
        let line = json!({"id": id, "ev": "final", "payload": payload});
        let _ = writeln!(std::io::stdout(), "{}", line);
        0
    }
}

fn strip_fences(s: &str) -> String {
    let mut out = s.trim().to_string();
    if out.starts_with("```") {
        // 去掉首行围栏（含语言名）与尾部围栏
        if let Some(pos) = out.find('\n') {
            out = out[pos + 1..].to_string();
        }
        if out.ends_with("```") {
            out = out[..out.len() - 3].to_string();
        }
    }
    out.trim().to_string()
}

// 从文本中抽取首个 JSON 数组（剥代码围栏后扫描 [ ... ] 平衡）
fn extract_json_array(text: &str) -> Value {
    let cleaned = strip_fences(text);
    if let Some(start) = cleaned.find('[') {
        let bytes = cleaned.as_bytes();
        let mut depth = 0i32;
        let mut in_str = false;
        let mut esc = false;
        for (i, ch) in cleaned[start..].char_indices() {
            let abs = start + i;
            if esc {
                esc = false;
                continue;
            }
            match ch {
                '\\' => esc = true,
                '"' => in_str = !in_str,
                '[' if !in_str => depth += 1,
                ']' if !in_str => {
                    depth -= 1;
                    if depth == 0 {
                        let candidate = &cleaned[start..=abs];
                        if let Ok(v) = serde_json::from_str::<Value>(candidate) {
                            if v.is_array() {
                                return v;
                            }
                        }
                        break;
                    }
                }
                _ => {}
            }
        }
        let _ = bytes;
    }
    Value::Null
}






fn handle_status(id: u64) -> i32 {
    unsafe {
        let rt = runtime_init();
        if rt.is_null() {
            let line = json!({"id": id, "ev": "final", "error": "runtime_init 失败"});
            let _ = writeln!(std::io::stdout(), "{}", line);
            return 1;
        }
        let mut ev = CUmerEvent { sequence: 0, json: std::ptr::null_mut(), json_len: 0 };
        let rc = runtime_status(rt, &mut ev);
        if rc == ABI_EVENT {
            let slice = std::slice::from_raw_parts(ev.json as *const u8, ev.json_len);
            let text = String::from_utf8_lossy(slice).to_string();
            runtime_string_free(ev.json);
            let line = json!({"id": id, "ev": "final", "payload": {"status": text}});
            let _ = writeln!(std::io::stdout(), "{}", line);
            runtime_shutdown(rt);
            return 0;
        }
        runtime_shutdown(rt);
        let line = json!({"id": id, "ev": "final", "error": "status 不可用"});
        let _ = writeln!(std::io::stdout(), "{}", line);
        1
    }
}

fn main() {
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    while let Some(Ok(line)) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(std::io::stdout(), "{{\"ev\":\"final\",\"error\":\"请求 JSON 非法: {}\"}}", e);
                continue;
            }
        };
        let id = req.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let op = req.get("op").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let code = match op.as_str() {
            "generate" => handle_generate(id, &req),
            "status" => handle_status(id),
            _ => {
                let line = json!({"id": id, "ev": "final", "error": "未知 op"});
                let _ = writeln!(std::io::stdout(), "{}", line);
                2
            }
        };
        if code != 0 {
            // M4.5：单请求进程模型——出错即退出，由 Aine 侧按需重启
            std::process::exit(code);
        }
    }
}
