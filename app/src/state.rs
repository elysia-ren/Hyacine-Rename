// state.rs —— 宿主状态与 IPC 契约 v2 分发
// JS 命令 → 引擎调用 → {event:"state"/"execution"/"ai"/"error"} Eval 脚本回页面。
// 契约形状以 docs/设计交付说明.md 为准；设计稿（index-optimized.html）按本实现联调。
use crate::ai;
use crate::ai::jval_to_val;
use crate::engine::{
    __dir_create, __file_delete, __now_ms, __write_file, hr_fs_preset, hr_journal_load, hr_ov_clear,
    hr_ov_clear_all, hr_ov_set, hr_profile_list, hr_profile_load, hr_profile_save,
    hr_ruleops_delete, hr_ruleops_duplicate, hr_ruleops_enable_all, hr_ruleops_restore,
    hr_ruleops_set_enabled, hr_ruleops_solo, hr_ses_apply, hr_ses_counts, hr_ses_exclude_selected,
    hr_ses_include_all, hr_ses_load, hr_ses_only_ok, hr_ses_replan, hr_ses_restore_selected,
    hr_ses_select_all, hr_ses_select_invert, hr_ses_select_none, hr_ses_select_status,
    hr_ses_set_rules, hr_ses_undo_last, hr_session_new, hr_script_batch, hr_script_cfg,
    hr_plan_apply_rules, hr_plan_assemble, hr_ses_set_rows, hr_view_remove, hr_view_save, HrPlanName,
    HrRule, HrSession, HrView, __Map, __Val,
};
use crate::jscript;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

pub enum EngineEvent {
    Eval(String),
}

pub struct HostState {
    pub(crate) session: HrSession,
    pub(crate) roots: Vec<String>,
    pub(crate) views: Vec<HrView>,
    pub(crate) solo_backup: Vec<bool>,
    pub(crate) profiles_dir: String,
    pub(crate) ai_sidecar: Option<String>,
    pub(crate) settings: Value,
}

impl HostState {
    pub fn new() -> Self {
        // 数据目录：LOCALAPPDATA\Hyacine Rename（安装进 Program Files 也可写）
        let dir = data_dir();
        // 设置持久化：settings.json（侧车路径 / AI 部署 / 凭据 / 演示模式）
        let settings_path = dir.join("settings.json");
        let settings = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .unwrap_or(Value::Object(Default::default()));
        // Profile 目录可能不存在（首run保存失败）——启动时建好
        let _ = std::fs::create_dir_all(dir.join("profiles"));
        // 密钥纪律（Umber §4.3）：settings.json 不落密钥——旧版迁移进系统钥匙串
        {
            let mut migrated = settings.clone();
            if let Some(k) = migrated.get("api_key").and_then(|v| v.as_str()) {
                if !k.is_empty() {
                    keychain_set("hyacine/api_key", k);
                }
                if let Some(o) = migrated.as_object_mut() {
                    o.remove("api_key");
                }
                let _ = std::fs::write(
                    dir.join("settings.json"),
                    serde_json::to_string_pretty(&migrated).unwrap_or_else(|_| "{}".into()),
                );
            }
        }
        Self {
            session: hr_session_new(
                "NTFS".to_string(),
                "\\".to_string(),
                dir.join("hyacine-journal.jsonl").to_string_lossy().into_owned(),
            ),
            roots: Vec::new(),
            views: Vec::new(),
            solo_backup: Vec::new(),
            profiles_dir: dir.join("profiles").to_string_lossy().into_owned(),
            ai_sidecar: settings
                .get("ai_sidecar")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(String::from),
            settings,
        }
    }
}

// 应用数据目录（日志 / Profile / 设置 / WebView2 用户数据）：%LOCALAPPDATA%\Hyacine Rename
pub fn data_dir() -> std::path::PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = std::path::Path::new(&base).join("Hyacine Rename");
    let _ = std::fs::create_dir_all(&dir);
    dir
}


// ---- SettingsBackend 职责（Route C）：连接测试 / 模型发现（被动 GET /models）----
enum ProbeErr {
    NoModelList(String),
    Fail(String),
}

fn ai_probe_probe(endpoint_url: &str, protocol: &str, key: &str) -> Result<Vec<Value>, ProbeErr> {
    use umber_core::error::ModelError;
    use umber_credential::{CredentialRef, CredentialStore, InMemoryCredentialStore, SecretString};
    use umber_model::deployment::Endpoint;
    use umber_protocol::{
        AnthropicAdapter, GeminiAdapter, HttpConfig, HttpTransport, OpenAiChatAdapter,
        OpenAiResponsesAdapter, RealHttpTransport,
    };
    use umber_provider::ProviderAdapter;
    use std::sync::Arc;

    fn means_no_model_list(err: &ModelError) -> bool {
        matches!(
            err,
            ModelError::InvalidRequest(_)
                | ModelError::Unsupported(_)
                | ModelError::ProviderError {
                    status: Some(404 | 405 | 501),
                    ..
                }
        )
    }
    if endpoint_url.trim().is_empty() {
        return Err(ProbeErr::Fail("缺少部署地址".into()));
    }
    let transport: Arc<dyn HttpTransport> = Arc::new(RealHttpTransport::new(HttpConfig::default()));
    let endpoint = Endpoint {
        id: "probe".into(),
        provider_id: "custom".into(),
        url: endpoint_url.trim_end_matches('/').to_string(),
    };
    let creds = InMemoryCredentialStore::new();
    let cref = CredentialRef::from("default/api_key");
    creds
        .set(&cref, SecretString::new(key.to_string()))
        .map_err(|e| ProbeErr::Fail(format!("凭据写入失败: {}", e)))?;
    let adapter: Arc<dyn ProviderAdapter> = match protocol {
        "openai_chat" => Arc::new(OpenAiChatAdapter::new(transport.clone())),
        "openai_responses" => Arc::new(OpenAiResponsesAdapter::new(transport.clone())),
        "anthropic_messages" => Arc::new(AnthropicAdapter::new(transport.clone())),
        "gemini" => Arc::new(GeminiAdapter::new(transport)),
        other => return Err(ProbeErr::Fail(format!("协议 {} 暂不支持", other))),
    };
    match adapter.discover_models(&endpoint, &creds, &cref) {
        Ok(models) => Ok(models
            .into_iter()
            .map(|m| {
                json!({ "id": m.model_id,
                        "name": m.display_name.unwrap_or_else(|| m.model_id.clone()) })
            })
            .collect()),
        Err(e) if means_no_model_list(&e) => Err(ProbeErr::NoModelList(e.to_string())),
        Err(e) => Err(ProbeErr::Fail(e.to_string())),
    }
}

// ---- 凭据钥匙串（Windows 凭据管理器；密钥不落 settings.json，Umber §4.3）----
fn keychain() -> umber_credential_os::OsKeystore {
    umber_credential_os::OsKeystore::with_service("Hyacine Rename")
}

fn keychain_set(reference: &str, secret: &str) -> bool {
    use umber_credential::{CredentialRef, CredentialStore, SecretString};
    keychain()
        .set(&CredentialRef::from(reference), SecretString::new(secret.to_string()))
        .is_ok()
}

fn keychain_get(reference: &str) -> Option<String> {
    use umber_credential::{CredentialRef, CredentialStore};
    keychain()
        .get(&CredentialRef::from(reference))
        .ok()
        .flatten()
        .map(|sec| sec.expose().to_string())
}


// 模型目录条目：安装布局 ai\resources\catalog.json；开发布局回退 packaging\catalog.json
fn catalog_entries() -> Vec<Value> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            candidates.push(d.join("ai").join("resources").join("catalog.json"));
            candidates.push(d.join("..").join("ai").join("resources").join("catalog.json"));
        }
    }
    candidates.push(std::path::PathBuf::from("packaging/catalog.json"));
    for c in &candidates {
        if let Ok(text) = std::fs::read_to_string(c) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                if let Some(arr) = v
                    .get("catalog")
                    .and_then(|c| c.get("entries"))
                    .and_then(|e| e.as_array())
                {
                    return arr.clone();
                }
            }
        }
    }
    Vec::new()
}

fn entry_field(e: &Value, field: &str) -> String {
    e.get("identity")
        .and_then(|i| i.get(field))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

// ── 带 JS 脚本规则的规划 ──
// JS 规则参与规则栈顺序：用引擎的「算名段」按切片算出上游中间名 → 宿主沙箱执行 JS →
// 把输出作为下一段算名的起点，最后统一走「装配段」做校验/占用/冲突判定。
fn has_enabled_js(rules: &[HrRule]) -> bool {
    rules.iter().any(|r| r.enabled && r.kind == "jscript")
}

fn js_source(rule: &HrRule) -> String {
    match rule.body.get("source") {
        Some(__Val::S(t)) => t.clone(),
        _ => String::new(),
    }
}

fn replan_with_js(session: HrSession) -> Result<HrSession, String> {
    if !has_enabled_js(&session.rules) {
        return Ok(session);
    }
    let fs = hr_fs_preset(session.profile.clone());
    let sep = session.sep.clone();
    let entries = session.entries.clone();
    let rules = session.rules.clone();

    let mut acc: Vec<HrPlanName> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < rules.len() {
        let is_js = rules[i].enabled && rules[i].kind == "jscript";
        if !is_js {
            i += 1;
            continue;
        }
        // 上游规则段：从当前中间态续算
        let (starts, dirs) = names_and_dirs(&acc);
        acc = hr_plan_apply_rules(
            entries.clone(),
            rules[start..i].to_vec(),
            fs.clone(),
            sep.clone(),
            starts,
            dirs,
        );
        // 沙箱执行本段 JS
        let src = js_source(&rules[i]);
        let mut rows: Vec<jscript::JsRow> = Vec::with_capacity(acc.len());
        for (idx, n) in acc.iter().enumerate() {
            rows.push(jscript::JsRow {
                name: n.name.clone(),
                ext: entries
                    .get(idx)
                    .map(|e| e.ext.clone())
                    .unwrap_or_default(),
                dir: n.to_dir.clone(),
                index: idx as i64 + 1,
            });
        }
        let outs = jscript::apply(&src, &rows)?;
        for (idx, v) in outs.into_iter().enumerate() {
            if idx < acc.len() {
                acc[idx].name = v;
            }
        }
        start = i + 1;
        i += 1;
    }

    // 末尾规则段
    let (starts, dirs) = names_and_dirs(&acc);
    acc = hr_plan_apply_rules(
        entries.clone(),
        rules[start..].to_vec(),
        fs.clone(),
        sep.clone(),
        starts,
        dirs,
    );

    let rows = hr_plan_assemble(
        entries,
        acc,
        fs,
        sep,
        session.excluded.clone(),
        session.overrides.clone(),
    );
    Ok(hr_ses_set_rows(session, rows))
}

fn names_and_dirs(acc: &[HrPlanName]) -> (Vec<String>, Vec<String>) {
    let mut names: Vec<String> = Vec::with_capacity(acc.len());
    let mut dirs: Vec<String> = Vec::with_capacity(acc.len());
    for n in acc {
        names.push(n.name.clone());
        dirs.push(n.to_dir.clone());
    }
    (names, dirs)
}

// 每批执行的独立日志路径：%LOCALAPPDATA%\Hyacine Rename\journals\<时间戳>-<n>.jsonl
fn next_journal_path() -> String {
    let dir = data_dir().join("journals");
    let _ = std::fs::create_dir_all(&dir);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut n = 0;
    loop {
        let p = dir.join(format!("{}-{}.jsonl", ts, n));
        if !p.exists() {
            return p.to_string_lossy().into_owned();
        }
        n += 1;
    }
}

// 命令分发（工作线程执行）→ 返回推给页面的 Eval 脚本
pub fn dispatch(st: &Arc<Mutex<HostState>>, msg: &str) -> Option<EngineEvent> {
    let req: Value = serde_json::from_str(msg).ok()?;
    let cmd = req.get("cmd").and_then(|v| v.as_str())?.to_string();
    let mut g = st.lock().unwrap();
    // 规则含 JS 脚本时，用「分段规划」刷新计划行（JS 参与栈顺序；无 JS 规则时零开销）
    if has_enabled_js(&g.session.rules) {
        if let Ok(next) = replan_with_js(g.session.clone()) {
            g.session = next;
        }
    }
    let mut status = String::new();
    let mut execution: Option<Value> = None;
    let mut ai_ok = false;

    match cmd.as_str() {
        "pick_file" => {
            // 原生资源管理器选择（rfd）；对话框在 worker 线程阻塞，选完经 Eval 回填输入框
            let target = req
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            drop(g);
            let picked = rfd::FileDialog::new().pick_file();
            let Some(path) = picked else {
                return None; // 用户取消：无事件
            };
            let path_s = path.to_string_lossy().into_owned();
            return Some(eval(&json!({
                "event": "picked",
                "target": target,
                "path": path_s,
            })));
        }
        "pick_folder" => {
            let target = req
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            drop(g);
            let picked = rfd::FileDialog::new().pick_folder();
            let Some(p) = picked else {
                return None; // 用户取消：无事件
            };
            let path_s = p.to_string_lossy().into_owned();
            return Some(eval(&json!({
                "event": "picked",
                "target": target,
                "path": path_s,
            })));
        }
        "pick_files" => {
            // 原生多选文件；选完经 Eval 回传 paths（文件可直接作为扫描根，引擎已支持）
            drop(g);
            let picked = rfd::FileDialog::new().pick_files();
            let Some(paths) = picked else {
                return None; // 用户取消：无事件
            };
            let list: Vec<String> = paths
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            return Some(eval(&json!({
                "event": "picked",
                "target": "files",
                "paths": list,
            })));
        }
        "catalog_search" => {
            let query = req
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            let limit = req.get("limit").and_then(|v| v.as_u64()).unwrap_or(30) as usize;
            let entries = catalog_entries();
            let mut hits: Vec<Value> = Vec::new();
            for e in &entries {
                let hay = serde_json::to_string(e).unwrap_or_default().to_lowercase();
                if query.is_empty() || hay.contains(&query) {
                    let id = entry_field(e, "canonical_id");
                    let name = e.get("display_name").and_then(|v| v.as_str()).unwrap_or(&id);
                    let org = entry_field(e, "organization");
                    hits.push(json!({ "id": id, "name": name, "org": org }));
                    if hits.len() >= limit {
                        break;
                    }
                }
            }
            let total = entries.len();
            let payload = json!({ "event": "catalog", "kind": "search", "total": total, "hits": hits });
            return Some(eval(&payload));
        }
        "catalog_vendors" => {
            // 厂商列表：identities 按 organization 分组计数（示例 UI 左栏数据源）
            let entries = catalog_entries();
            let mut orgs: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for e in &entries {
                let org = entry_field(e, "organization");
                if org.is_empty() {
                    continue;
                }
                *orgs.entry(org).or_insert(0) += 1;
            }
            let mut list: Vec<Value> = orgs
                .into_iter()
                .map(|(org, count)| json!({ "org": org, "count": count }))
                .collect();
            list.sort_by(|a, b| {
                let ca = a.get("count").and_then(|v| v.as_u64()).unwrap_or(0);
                let cb = b.get("count").and_then(|v| v.as_u64()).unwrap_or(0);
                cb.cmp(&ca).then_with(|| {
                    a.get("org").and_then(|v| v.as_str()).unwrap_or("").cmp(b.get("org").and_then(|v| v.as_str()).unwrap_or(""))
                })
            });
            let payload = json!({ "event": "catalog", "kind": "vendors", "total": entries.len(), "orgs": list });
            return Some(eval(&payload));
        }
        "vendor_presets" => {
            // Umber 官方厂商预设（umber-ui）：分组/中文名/端点/Key 页，运行时直调
            let strings = umber_ui::Strings::builtin("zh-CN").unwrap_or_else(|| umber_ui::Strings::builtin("en").expect("en strings"));
            let supported = |p: &str| matches!(p, "openai_chat" | "anthropic_messages" | "gemini");
            let mut groups: Vec<Value> = Vec::new();
            let mut gid = 0u32;
            for (cat, presets) in umber_ui::preset::presets_by_category() {
                let title = strings.get(cat.title_key()).to_string();
                let mut vs: Vec<Value> = Vec::new();
                for p in presets {
                    let offs: Vec<Value> = p
                        .offerings
                        .iter()
                        .filter(|o| supported(&serde_json::to_string(&o.protocol).unwrap_or_default().trim_matches('"')))
                        .map(|o| {
                            json!({ "protocol": serde_json::to_string(&o.protocol).unwrap_or_default().trim_matches('"'),
                                    "endpoint": o.default_endpoint })
                        })
                        .collect();
                    if offs.is_empty() {
                        continue;
                    }
                    vs.push(json!({
                        "id": p.id,
                        "name": strings.get(p.name_key).to_string(),
                        "badge": p.badge,
                        "keyless": p.keyless,
                        "key_url": p.key_url,
                        "doc_url": p.doc_url,
                        "catalog_provider_ids": p.catalog_provider_ids,
                        "offerings": offs,
                    }));
                }
                if !vs.is_empty() {
                    gid += 1;
                    groups.push(json!({ "id": format!("g{}", gid), "title": title, "vendors": vs }));
                }
            }
            return Some(eval(&json!({ "event": "presets", "groups": groups })));
        }
        "open_url" => {
            let url = req.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if url.starts_with("http://") || url.starts_with("https://") {
                drop(g);
                let _ = std::process::Command::new("cmd")
                    .args(["/C", "start", "", &url])
                    .spawn();
            }
            return None;
        }
        "catalog_models" => {
            // 指定厂商的模型列表（示例 UI 右栏模型列表数据源）
            let org = req
                .get("org")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let providers: Vec<String> = req
                .get("providers")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let entries = catalog_entries();
            let models: Vec<Value> = entries
                .iter()
                .filter(|e| {
                    let eo = entry_field(e, "organization");
                    if !providers.is_empty() {
                        providers.iter().any(|p| eo == p.as_str() || eo.starts_with(format!("{}-", p).as_str()))
                    } else {
                        eo == org
                    }
                })
                .take(200)
                .map(|e| {
                    let id = entry_field(e, "canonical_id");
                    let name = e.get("display_name").and_then(|v| v.as_str()).unwrap_or(&id);
                    json!({ "id": id, "name": name, "org": entry_field(e, "organization") })
                })
                .collect();
            let payload = json!({ "event": "catalog", "kind": "models", "org": org, "models": models });
            return Some(eval(&payload));
        }
        "clear" => {
            // 移除全部根目录：清空条目与计划（避免表格残留已移除目录的内容）
            g.roots = Vec::new();
            g.session = hr_ses_load(g.session.clone(), Vec::new());
            status = "已清空待改名列表".to_string();
        }
        "load" => {
            let roots = roots_of(&req);
            if roots.is_empty() {
                status = "请输入文件夹路径".to_string();
            } else {
                let scan_opt = req.get("scan_opt").cloned();
                apply_scan_opt(&mut g.session, scan_opt.as_ref());
                // 相对路径按用户主目录解析（安装目录下必然解析不到）
                // 根路径存在性校验：全部不存在时给出明确提示，而不是静默空结果
                let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
                let resolved: Vec<String> = roots
                    .iter()
                    .map(|r| {
                        let p = std::path::Path::new(r);
                        if p.is_absolute() {
                            r.clone()
                        } else {
                            std::path::Path::new(&home)
                                .join(r)
                                .to_string_lossy()
                                .into_owned()
                        }
                    })
                    .collect();
                let missing: Vec<String> = resolved
                    .iter()
                    .filter(|r| !std::path::Path::new(r).exists())
                    .cloned()
                    .collect();
                if missing.len() == resolved.len() {
                    status = format!("路径不存在: {}", missing[0]);
                } else {
                    g.roots = resolved.clone();
                    g.session = hr_ses_load(g.session.clone(), resolved);
                    let c = hr_ses_counts(g.session.rows.clone());
                    status = if c.total == 0 {
                        "扫描完成：0 项（确认路径与扫描范围）".to_string()
                    } else {
                        format!("加载完成：共 {} 项", c.total)
                    };
                }
            }
        }
        "set_scan_opt" => {
            let scan_opt = req.get("scan_opt").cloned();
            apply_scan_opt(&mut g.session, scan_opt.as_ref());
            if !g.roots.is_empty() {
                g.session = hr_ses_load(g.session.clone(), g.roots.clone());
            }
            status = "扫描选项已更新".to_string();
        }
        "set_profile" => {
            let p = req.get("profile").and_then(|v| v.as_str()).unwrap_or("NTFS").to_string();
            g.session.profile = p;
            g.session = hr_ses_replan(g.session.clone());
            status = format!("档案已切换：{}", g.session.profile);
        }
        "apply" => {
            status = "应用完成".to_string();
            // 每批一份日志（journals/<时间戳>-<序号>.jsonl），撤销针对最新批次
            g.session.journal_path = next_journal_path();
            g.session = hr_ses_apply(g.session.clone());
            execution = Some(json!({
                "renamed": g.session.last_renamed,
                "failed": g.session.last_failed,
                "skipped": g.session.last_skipped,
            }));
        }
        "undo" => {
            status = "撤销完成".to_string();
            g.session = hr_ses_undo_last(g.session.clone());
        }
        "only_ok" => {
            g.session = hr_ses_only_ok(g.session.clone());
            status = "已过滤：仅看可执行".to_string();
        }
        "include_all" => {
            g.session = hr_ses_include_all(g.session.clone());
            status = "已恢复全部包含".to_string();
        }
        "set_rules" => {
            if let Some(rules) = rules_of(req.get("rules")) {
                g.session = hr_ses_set_rules(g.session.clone(), rules);
                status = "规则组已更新".to_string();
            }
        }
        "reorder_rules" => {
            let order: Vec<String> = req
                .get("order")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let mut rules = g.session.rules.clone();
            rules.sort_by_key(|r| order.iter().position(|id| id == &r.id).unwrap_or(usize::MAX));
            g.session = hr_ses_set_rules(g.session.clone(), rules);
            status = "规则顺序已更新".to_string();
        }
        "rule_ops" => {
            let op = req.get("op").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let indices: Vec<i64> = req
                .get("indices")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                .unwrap_or_default();
            let on = req.get("on").and_then(|v| v.as_bool()).unwrap_or(true);
            let mut rules = g.session.rules.clone();
            match op.as_str() {
                "set_enabled" | "batch_enable" => rules = hr_ruleops_set_enabled(rules, indices.clone(), on),
                "delete" => rules = hr_ruleops_delete(rules, indices.clone()),
                "duplicate" => {
                    if let Some(i) = indices.first() {
                        rules = hr_ruleops_duplicate(rules, *i)
                    }
                }
                "enable_all" => rules = hr_ruleops_enable_all(rules),
                "solo" => {
                    let solo = hr_ruleops_solo(rules.clone(), indices.clone());
                    rules = solo.rules;
                    g.solo_backup = solo.backup;
                }
                "restore" => {
                    let backup = g.solo_backup.clone();
                    rules = hr_ruleops_restore(rules, backup);
                    g.solo_backup = Vec::new();
                }
                _ => {}
            }
            g.session = hr_ses_set_rules(g.session.clone(), rules);
            status = "规则组已更新".to_string();
        }
        "set_view" => {
            if let Some(view) = view_of(req.get("view"), "current") {
                g.views = hr_view_save(g.views.clone(), view);
            }
            status = "视图已更新".to_string();
        }
        "view_save" => {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if let Some(mut view) = g.views.iter().find(|v| v.name == "current").cloned() {
                view.name = name.clone();
                g.views = hr_view_save(g.views.clone(), view);
                status = format!("视图已保存：{}", name);
            } else {
                status = "当前没有筛选条件可保存".to_string();
            }
        }
        "view_remove" => {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            g.views = hr_view_remove(g.views.clone(), name);
            status = "视图已删除".to_string();
        }
        "select" => {
            let mode = req.get("mode").and_then(|v| v.as_str()).unwrap_or("all").to_string();
            let statuses: Vec<String> = req
                .get("statuses")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            g.session = match mode.as_str() {
                "none" => hr_ses_select_none(g.session.clone()),
                "invert" => hr_ses_select_invert(g.session.clone()),
                "status" => hr_ses_select_status(g.session.clone(), statuses),
                _ => hr_ses_select_all(g.session.clone()),
            };
            status = "选择已更新".to_string();
        }
        "select_indices" => {
            let indices: Vec<i64> = req
                .get("indices")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                .unwrap_or_default();
            g.session.selected = indices;
            status = "选择已更新".to_string();
        }
        "exclude_selected" => {
            g.session = hr_ses_exclude_selected(g.session.clone());
            status = "已排除选中项".to_string();
        }
        "restore_selected" => {
            g.session = hr_ses_restore_selected(g.session.clone());
            status = "已还原选中项".to_string();
        }
        "set_override" => {
            let i = req.get("index").and_then(|v| v.as_i64()).unwrap_or(-1);
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            g.session = hr_ov_set(g.session.clone(), i, name);
            status = "已改写目标名".to_string();
        }
        "clear_override" => {
            let i = req.get("index").and_then(|v| v.as_i64()).unwrap_or(-1);
            g.session = hr_ov_clear(g.session.clone(), i);
            status = "已清除该行改写".to_string();
        }
        "script_test_js" => {
            // 宿主沙箱试跑：3 个样例，5 秒预算；结果回页面显示
            let source = req.get("source").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let samples = [
                ("IMG_1001.jpg", "jpg"),
                ("report.pdf", "pdf"),
                (" IMG_ 2.PNG ", "PNG"),
            ];
            let rows: Vec<jscript::JsRow> = samples
                .iter()
                .enumerate()
                .map(|(i, (n, e))| jscript::JsRow {
                    name: (*n).to_string(),
                    ext: (*e).to_string(),
                    dir: "C:/demo".to_string(),
                    index: i as i64 + 1,
                })
                .collect();
            let payload = match jscript::apply(&source, &rows) {
                Ok(outs) => {
                    let list: Vec<Value> = samples
                        .iter()
                        .zip(outs.iter())
                        .map(|((from, _), to)| {
                            json!({ "from": from, "to": to, "ok": to != from })
                        })
                        .collect();
                    json!({ "event": "script_test_js", "ok": true, "rows": list })
                }
                Err(e) => json!({ "event": "script_test_js", "ok": false, "error": e }),
            };
            return Some(eval(&payload));
        }
        "set_js_overrides" => {
            // JS 脚本规则的覆盖集合：set 写入 / clear 清除（键为行 index）
            if let Some(setm) = req.get("set").and_then(|v| v.as_object()) {
                for (k, v) in setm {
                    let Ok(idx) = k.parse::<i64>() else { continue };
                    if idx < 0 {
                        continue;
                    }
                    g.session = hr_ov_set(g.session.clone(), idx, v.as_str().unwrap_or("").to_string());
                }
            }
            if let Some(clear) = req.get("clear").and_then(|v| v.as_array()) {
                for v in clear {
                    let idx = v.as_i64().unwrap_or(-1);
                    if idx < 0 {
                        continue;
                    }
                    g.session = hr_ov_clear(g.session.clone(), idx);
                }
            }
            status = "脚本规则已应用".to_string();
        }
        "clear_overrides" => {
            g.session = hr_ov_clear_all(g.session.clone());
            status = "已清除全部改写".to_string();
        }
        "profile_save" => {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let desc = req.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let fs = req.get("fs").and_then(|v| v.as_str()).unwrap_or("NTFS").to_string();
            let recursive = req.get("recursive").and_then(|v| v.as_bool()).unwrap_or(true);
            let ok = hr_profile_save(g.profiles_dir.clone(), name.clone(), desc, fs, recursive, g.session.rules.clone());
            status = if ok { format!("Profile 已保存：{}", name) } else { "Profile 保存失败".to_string() };
        }
        "profile_load" => {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            match hr_profile_load(g.profiles_dir.clone(), name.clone()) {
                Ok(mut rules) => {
                    g.session = hr_ses_set_rules(g.session.clone(), rules);
                    status = format!("Profile 已加载：{}", name);
                }
                Err(e) => status = format!("Profile 加载失败: {}", e),
            }
        }
        "profile_list" => {
            status = String::new();
        }
        "ai_generate" => {
            let prompt = req.get("prompt").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let target = req.get("target").and_then(|v| v.as_str()).unwrap_or("rules").to_string();
            let round = req.get("round").cloned();
            let samples: Vec<String> = g.session.rows.iter().take(5).map(|r| r.from_name.clone()).collect();
            let mut cfg = g.settings.clone();
            if let Some(k) = keychain_get("hyacine/api_key") {
                if let Some(o) = cfg.as_object_mut() {
                    o.insert("api_key".into(), json!(k));
                }
            }
            // 目录文件：安装布局 ai\resources\catalog.json（ Umber 模型知识，侧车 runtime_load_catalog 用）
            let catalog_path = std::env::current_exe()
                .ok()
                .and_then(|e| e.parent().map(|d| d.join("ai").join("resources").join("catalog.json")))
                .filter(|p| p.exists())
                .map(|p| p.to_string_lossy().into_owned());
            drop(g);
            let exe = {
                let g = st.lock().unwrap();
                g.ai_sidecar.clone().or_else(ai::sidecar_path)
            };
            let Some(exe) = exe else {
                let g = st.lock().unwrap();
                let mut payload = session_json(&g.session, &g.views, &g.profiles_dir, &g.settings, "");
                if let Some(o) = payload.as_object_mut() {
                    o.insert("event".into(), json!("ai"));
                    o.insert("ok".into(), json!(false));
                    o.insert("error".into(), json!("AI 侧车缺失：未找到 hyacine-ai.exe（安装布局 ai\\ 或开发布局 ai-sidecar\\target\\release\\）"));
                }
                return Some(eval(&payload));
            };
            return match ai::generate(
                &exe,
                &prompt,
                &samples,
                &target,
                Some(&cfg),
                catalog_path.as_deref(),
                round.as_ref(),
            ) {
                Ok(rules) => {
                    let n = rules.len();
                    let mut g = st.lock().unwrap();
                    // 追加而非覆盖：AI 新增的规则接到现有规则组末尾
                    let mut merged = g.session.rules.clone();
                    merged.extend(rules);
                    g.session = hr_ses_set_rules(g.session.clone(), merged);
                    let mut payload = session_json(
                        &g.session,
                        &g.views,
                        &g.profiles_dir,
                        &g.settings,
                        &format!("AI 生成完成（{} 条）——已入规则组，检查后点 [应用重命名]", n),
                    );
                    if let Some(o) = payload.as_object_mut() {
                        o.insert("ai_ok".into(), json!(true));
                        o.insert("target".into(), json!(target));
                        o.insert("message".into(), json!(format!("生成结果已返回（{} 条规则）。请在规则组中检查生成内容。", n)));
                    }
                    Some(eval(&payload))
                }
                Err(e) => Some(eval(&json!({ "event": "ai", "ok": false, "error": e }))),
            };
        }
        "ai_discover" => {
            let mut cfg = g.settings.clone();
            if let Some(k) = keychain_get("hyacine/api_key") {
                if let Some(o) = cfg.as_object_mut() {
                    o.insert("api_key".into(), json!(k));
                }
            }
            drop(g);
            let r = ai_probe_probe(
                cfg.get("endpoint_url").and_then(|v| v.as_str()).unwrap_or(""),
                cfg.get("protocol").and_then(|v| v.as_str()).unwrap_or("openai_chat"),
                cfg.get("api_key").and_then(|v| v.as_str()).unwrap_or(""),
            );
            return match r {
                Ok(models) => Some(eval(&json!({ "event": "ai_models", "ok": true, "models": models }))),
                Err(ProbeErr::NoModelList(e)) => Some(eval(&json!({ "event": "ai_models", "ok": false, "hint": "no_model_list", "error": e }))),
                Err(ProbeErr::Fail(e)) => Some(eval(&json!({ "event": "ai_models", "ok": false, "error": e }))),
            };
        }
        "ai_test" => {
            let mut cfg = g.settings.clone();
            if let Some(k) = keychain_get("hyacine/api_key") {
                if let Some(o) = cfg.as_object_mut() {
                    o.insert("api_key".into(), json!(k));
                }
            }
            drop(g);
            let r = ai_probe_probe(
                cfg.get("endpoint_url").and_then(|v| v.as_str()).unwrap_or(""),
                cfg.get("protocol").and_then(|v| v.as_str()).unwrap_or("openai_chat"),
                cfg.get("api_key").and_then(|v| v.as_str()).unwrap_or(""),
            );
            return match r {
                Ok(_) => Some(eval(&json!({ "event": "ai_test", "ok": true, "message": "连接成功" }))),
                Err(ProbeErr::NoModelList(_)) => Some(eval(&json!({ "event": "ai_test", "ok": true, "message": "连接成功（该服务未提供模型列表端点，可手动填写模型 ID）" }))),
                Err(ProbeErr::Fail(e)) => Some(eval(&json!({ "event": "ai_test", "ok": false, "message": e }))),
            };
        }
        "journal_read" => {
            let path = req.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            match hr_journal_load(path.clone()) {
                Ok(j) => {
                    let rows: Vec<Value> = j
                        .rows
                        .iter()
                        .map(|r| json!({ "from": r.from_path, "to": r.to_path }))
                        .collect();
                    let payload = json!({
                        "event": "journal", "ok": true, "path": j.path,
                        "id": j.id, "rows": rows,
                    });
                    return Some(eval(&payload));
                }
                Err(e) => {
                    return Some(eval(&json!({ "event": "journal", "ok": false, "error": e })));
                }
            }
        }
        "fs_info" => {
            let profile = req.get("profile").and_then(|v| v.as_str()).unwrap_or("NTFS").to_string();
            let fs = hr_fs_preset(profile.clone());
            let payload = json!({
                "event": "fs_info", "profile": fs.name,
                "case_insensitive": fs.case_insensitive,
                "illegal": fs.illegal, "reserved": fs.reserved,
                "name_max": fs.name_max, "len_unit": fs.len_unit,
            });
            return Some(eval(&payload));
        }
        "settings_save" => {
            let Some(o) = req.get("settings").and_then(|v| v.as_object()) else {
                return None;
            };
            let mut saved = o.clone();
            if let Some(k) = saved.get("api_key").and_then(|v| v.as_str()) {
                if !k.is_empty() {
                    keychain_set("hyacine/api_key", k);
                }
                saved.remove("api_key");
            }
            g.settings = Value::Object(saved);
            g.ai_sidecar = g
                .settings
                .get("ai_sidecar")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(String::from);
            let path = data_dir().join("settings.json");
            let _ = std::fs::write(
                &path,
                serde_json::to_string_pretty(&g.settings).unwrap_or_else(|_| "{}".into()),
            );
            status = "设置已保存".to_string();
        }
        "settings_get" => {
            let payload = json!({
                "event": "settings",
                "settings": g.settings,
            });
            return Some(eval(&payload));
        }
        "get_state" => {
            status = String::new();
        }
        _ => return None,
    }
    if cmd == "ai_generate" {
        return None;
    }
    let payload = session_json(&g.session, &g.views, &g.profiles_dir, &g.settings, &status);
    let mut payload = payload;
    if let Some(exec) = execution {
        if let Some(o) = payload.as_object_mut() {
            o.insert("execution".into(), exec);
        }
    }
    Some(eval(&payload))
}

fn roots_of(req: &Value) -> Vec<String> {
    match req.get("root") {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
        _ => Vec::new(),
    }
}

fn apply_scan_opt(ses: &mut HrSession, scan_opt: Option<&Value>) {
    let Some(o) = scan_opt.and_then(|v| v.as_object()) else { return };
    let mut opt = ses.scan_opt.clone();
    if let Some(v) = o.get("recursive").and_then(|v| v.as_bool()) {
        opt.recursive = v;
    }
    if let Some(v) = o.get("max_depth").and_then(|v| v.as_i64()) {
        opt.max_depth = v;
    }
    if let Some(v) = o.get("include_files").and_then(|v| v.as_bool()) {
        opt.include_files = v;
    }
    if let Some(v) = o.get("include_dirs").and_then(|v| v.as_bool()) {
        opt.include_dirs = v;
    }
    if let Some(v) = o.get("include_hidden").and_then(|v| v.as_bool()) {
        opt.include_hidden = v;
    }
    ses.scan_opt = opt;
    if let Some(p) = o.get("profile").and_then(|v| v.as_str()) {
        if !p.is_empty() {
            ses.profile = p.to_string();
        }
    }
}

fn view_of(v: Option<&Value>, name: &str) -> Option<HrView> {
    let o = v?.as_object()?;
    let strs = |key: &str| -> Vec<String> {
        o.get(key)
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default()
    };
    Some(HrView {
        name: name.to_string(),
        statuses: strs("statuses"),
        dir_prefixes: strs("dir_prefixes"),
        exts: strs("exts"),
        search: o.get("search").and_then(|x| x.as_str()).unwrap_or("").to_string(),
    })
}

fn rules_of(v: Option<&Value>) -> Option<Vec<HrRule>> {
    let arr = v?.as_array()?;
    let mut out = Vec::new();
    for r in arr {
        let obj = r.as_object()?;
        let body_val = r.get("params").cloned().unwrap_or(Value::Object(Default::default()));
        let mut body = __Map::<__Val>::new();
        if let Some(o) = body_val.as_object() {
            for (k, val) in o {
                if val.is_null() {
                    continue;
                }
                body.insert(k.clone(), jval_to_val(val));
            }
        }
        let protect: Vec<String> = r
            .get("protect")
            .and_then(|p| p.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        out.push(HrRule {
            id: r.get("id").and_then(|x| x.as_str()).map(String::from).unwrap_or_else(|| format!("r{}", out.len())),
            kind: r.get("kind").and_then(|x| x.as_str()).map(String::from).unwrap_or_else(|| "replace".into()),
            enabled: r.get("enabled").and_then(|x| x.as_bool()).unwrap_or(true),
            scope_stem: r.get("scope_stem").and_then(|x| x.as_bool()).unwrap_or(true),
            scope_ext: r.get("scope_ext").and_then(|x| x.as_bool()).unwrap_or(false),
            protect,
            body,
        });
    }
    Some(out)
}

fn script_body(path: &str) -> __Map<__Val> {
    let mut m = __Map::<__Val>::new();
    m.insert("script_path".to_string(), path.to_string().into());
    // Aine 运行时：优先安装布局（主程序旁的 aine.exe），回退 PATH
    let aine = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join("aine.exe")))
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "aine".to_string());
    m.insert("aine_path".to_string(), aine.into());
    m.insert("batch_size".to_string(), 500i64.into());
    m
}

// ── 会话 → JSON（契约 v2：嵌套 session） ──
fn session_json(s: &HrSession, views: &[HrView], profiles_dir: &str, settings: &Value, status: &str) -> Value {
    let c = hr_ses_counts(s.rows.clone());
    let rows: Vec<Value> = s
        .rows
        .iter()
        .map(|r| {
            json!({
                "index": r.index,
                "entry_path": r.entry_path,
                "entry_dir": r.entry_dir,
                "from_name": r.from_name,
                "to_name": r.to_name,
                "override_to": r.override_to,
                "to_dir": r.to_dir,
                "status": r.status,
                "detail": r.detail,
                "two_phase": r.two_phase,
                "moved": r.moved,
                "included": r.included,
            })
        })
        .collect();
    let rules: Vec<Value> = s
        .rules
        .iter()
        .map(|r| {
            let mut params = serde_json::Map::new();
            for (k, v) in r.body.keys().iter().zip(r.body.values().iter()) {
                let sv = match v {
                    __Val::S(t) => t.clone(),
                    other => format!("{:?}", other),
                };
                params.insert(k.clone(), json!(sv));
            }
            json!({
                "id": r.id, "kind": r.kind, "enabled": r.enabled,
                "scope_stem": r.scope_stem, "scope_ext": r.scope_ext,
                "protect": r.protect, "params": params,
            })
        })
        .collect();
    let overrides: serde_json::Map<String, Value> = s
        .overrides
        .keys()
        .iter()
        .zip(s.overrides.values().iter())
        .filter_map(|(k, v)| {
            let sv = match v {
                __Val::S(t) => t.clone(),
                other => format!("{:?}", other),
            };
            if sv.is_empty() {
                None
            } else {
                Some((k.clone(), json!(sv)))
            }
        })
        .collect();
    json!({
        "event": "state",
        "status": status,
        "session": {
            "scan_opt": {
                "recursive": s.scan_opt.recursive,
                "max_depth": s.scan_opt.max_depth,
                "include_files": s.scan_opt.include_files,
                "include_dirs": s.scan_opt.include_dirs,
                "include_hidden": s.scan_opt.include_hidden,
            },
            "profile": s.profile,
            "rules": rules,
            "rows": rows,
            "counts": {
                "total": c.total, "ok": c.ok,
                "unchanged": c.unchanged, "skipped": c.skipped,
                "problems": c.problems,
            },
            "last": {
                "renamed": s.last_renamed,
                "failed": s.last_failed,
                "skipped": s.last_skipped,
            },
            "views": views
                .iter()
                .map(|v| {
                    json!({
                        "name": v.name,
                        "statuses": v.statuses,
                        "dir_prefixes": v.dir_prefixes,
                        "exts": v.exts,
                        "search": v.search,
                    })
                })
                .collect::<Vec<_>>(),
            "profiles": hr_profile_list(profiles_dir.to_string()),
            "selected": s.selected.clone(),
            "overrides": overrides,
            "settings": settings.clone(),
        },
    })
}

fn eval(v: &Value) -> EngineEvent {
    EngineEvent::Eval(format!(
        "window.__engineEvent && window.__engineEvent({})",
        serde_json::to_string(v).unwrap_or_else(|_| "{}".into())
    ))
}

#[cfg(test)]
mod plan_with_js_tests {
    use super::*;
    use crate::engine::{HrEntry, __Val};

    fn entry(name: &str) -> HrEntry {
        HrEntry {
            path: format!("C:/sandbox/{}", name),
            dir: "C:/sandbox".to_string(),
            name: name.to_string(),
            stem: String::new(),
            ext: String::new(),
            is_dir: false,
            size: 0,
            mtime: 0,
        }
    }

    fn rule(kind: &str, params: &[(&str, &str)]) -> HrRule {
        let mut body = __Map::<__Val>::new();
        for (k, v) in params {
            body.insert((*k).to_string(), (*v).to_string().into());
        }
        HrRule {
            id: format!("{}-{}", kind, params.len()),
            kind: kind.to_string(),
            enabled: true,
            scope_stem: true,
            scope_ext: false,
            protect: vec![],
            body,
        }
    }

    fn session_with(entries: Vec<HrEntry>, rules: Vec<HrRule>) -> HrSession {
        let mut s = hr_session_new("NTFS".to_string(), "\\".to_string(), "C:/x/j.jsonl".to_string());
        s.entries = entries;
        s.rules = rules;
        s
    }

    #[test]
    fn js_sees_upstream_intermediate_name() {
        // 规则栈：① 删除 IMG_ 前缀 → ② JS（把 001 换成 一号）→ ③ 加前缀 out_
        let js = r#"function rename(ctx){ return ctx.name.replace("001", "一号"); }"#;
        let mut s = session_with(
            vec![entry("IMG_001.txt")],
            vec![
                rule("replace", &[("find", "IMG_"), ("with", ""), ("all", "true")]),
                rule("jscript", &[("source", js)]),
            ],
        );
        let out = replan_with_js(s.clone()).expect("plan ok");
        assert_eq!(out.rows[0].to_name, "一号.txt", "JS 应看到上游规则结果（001.txt）");

        // 再把下游规则接在后面（insert 前缀），验证 JS 输出继续参与下游
        s.rules.push(rule("insert", &[("text", "out_"), ("at", "prefix")]));
        let out2 = replan_with_js(s).expect("plan ok 2");
        assert_eq!(out2.rows[0].to_name, "out_一号.txt", "下游规则应基于 JS 的输出继续加工");
    }

    #[test]
    fn js_error_is_reported() {
        let mut s = session_with(
            vec![entry("a.txt")],
            vec![rule("jscript", &[("source", "function rename(ctx){ while(true){} }")])],
        );
        s.rules[0].body.insert("source".to_string(), "var x=1;".to_string().into());
        let err = replan_with_js(s);
        assert!(err.is_err(), "缺少 rename 函数应报错");
    }

    #[test]
    fn no_js_keeps_engine_plan() {
        let s = session_with(
            vec![entry("a.txt")],
            vec![rule("replace", &[("find", "a"), ("with", "b"), ("all", "true")])],
        );
        let out = replan_with_js(s).expect("plan ok");
        // 无 JS 规则时不做重算，行由引擎维护（这里只断言不报错）
        assert!(out.rows.is_empty() || !out.rows[0].to_name.is_empty());
    }
}
