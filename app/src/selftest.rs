// selftest.rs —— 脚本化端到端：引擎直连（加载→应用→撤销）+ AI 协议链路（demo 假流）
use crate::ai;
use crate::engine::{
    hr_ses_apply, hr_ses_counts, hr_ses_load, hr_ses_set_rules, hr_session_new, HrRule, __Val,
    __dir_create, __file_delete, __file_exists, __now_ms, __write_file, __Map,
};

pub fn run() -> bool {
    let mut ok = true;
    {
        let mut check = |cond: bool, what: &str| {
            println!("  {} {}", if cond { "ok  " } else { "FAIL" }, what);
            ok &= cond;
        };

        let dir = format!("_selftest_{}", __now_ms());
        let _ = __dir_create(&dir);
        let _ = __write_file(&format!("{}\\IMG_1.jpg", dir), "x");
        let _ = __write_file(&format!("{}\\keep.txt", dir), "k");

        let ses = hr_session_new("NTFS".into(), "\\".into(), format!("{}\\j.jsonl", dir));
        let mut body = __Map::<__Val>::new();
        body.insert("find".to_string(), "IMG_".into());
        body.insert("with".to_string(), "p_".into());
        body.insert("all".to_string(), true.into());
        let rules = vec![HrRule {
            id: "st1".into(),
            kind: "replace".into(),
            enabled: true,
            scope_stem: true,
            scope_ext: false,
            protect: vec![],
            body,
        }];
        let ses = hr_ses_set_rules(ses, rules);
        let ses = hr_ses_load(ses, vec![dir.clone()]);
        let c = hr_ses_counts(ses.rows.clone());
        check(c.ok == 1, "加载：1 条可执行");

        let ses = hr_ses_apply(ses);
        check(
            __file_exists(&format!("{}\\p_1.jpg", dir)) && !__file_exists(&format!("{}\\IMG_1.jpg", dir)),
            "应用：IMG_1.jpg → p_1.jpg",
        );

        let ses = crate::engine::hr_ses_undo_last(ses);
        check(
            __file_exists(&format!("{}\\IMG_1.jpg", dir)) && !__file_exists(&format!("{}\\p_1.jpg", dir)),
            "撤销：还原",
        );
        let _ = ses;
        let _ = __file_delete(&dir);

        // AI 协议（demo 假流，无凭据）：链路通即可；未配置回 NOT_CONFIGURED 亦算通
        match ai::sidecar_path() {
            Some(exe) => match ai::generate(&exe, "test", &[], "rules", None, None, None) {
                Err(e) => check(
                    e.contains("未返回可用规则组") || e.contains("NOT_CONFIGURED"),
                    "AI demo 协议链路",
                ),
                Ok(rules) => check(!rules.is_empty(), "AI demo 返回规则组"),
            },
            None => check(false, "AI 侧车可达"),
        }
    }
    ok
}
