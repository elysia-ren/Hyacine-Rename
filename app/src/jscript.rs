// jscript.rs —— JS 脚本规则执行器（宿主内、同步、无宿主对象暴露）
//
// 安全边界（与页面内 new Function 的区别）：
//   · 运行在独立的 QuickJS 运行时，不在 WebView：没有 DOM、没有 window、没有 ipc、没有应用设置
//   · 不注册任何宿主函数/对象，脚本只能操作纯 JS 值
//   · 设内存上限与执行时间预算，超预算由中断回调终止（死循环不会挂住界面）
//
// 语义：脚本按规则栈顺序执行——入参是上游规则算出的中间名，返回值继续交给下游规则。
use rquickjs::{Context, Function, Object, Runtime};
use std::time::{Duration, Instant};

/// 一行脚本输入（与引擎 ctx 字段对齐）
pub struct JsRow {
    pub name: String,
    pub ext: String,
    pub dir: String,
    pub index: i64,
}

const MEMORY_LIMIT: usize = 64 * 1024 * 1024;
const MAX_STACK: usize = 512 * 1024;
const DEFAULT_BUDGET: Duration = Duration::from_secs(5);

/// 批量执行 rename(ctx)：source 需定义 function rename(ctx){...}
/// 返回与输入等长的结果名数组；任一行抛错／超预算／无 rename 函数 → Err
pub fn apply(source: &str, rows: &[JsRow]) -> Result<Vec<String>, String> {
    apply_with_budget(source, rows, DEFAULT_BUDGET)
}

pub fn apply_with_budget(
    source: &str,
    rows: &[JsRow],
    budget: Duration,
) -> Result<Vec<String>, String> {
    if source.trim().is_empty() {
        return Err("脚本源码为空".into());
    }

    let rt = Runtime::new().map_err(|e| format!("JS 运行时创建失败: {}", e))?;
    rt.set_memory_limit(MEMORY_LIMIT);
    rt.set_max_stack_size(MAX_STACK);

    // 时间预算：QuickJS 周期性调用该回调，返回 true 表示中断执行
    let deadline = Instant::now() + budget;
    rt.set_interrupt_handler(Some(Box::new(move || Instant::now() > deadline)));

    let ctx = Context::full(&rt).map_err(|e| format!("JS 上下文创建失败: {}", e))?;

    let mut out: Vec<String> = Vec::with_capacity(rows.len());
    let res = ctx.with(|ctx| -> Result<(), String> {
        ctx.eval::<(), _>(source.as_bytes())
            .map_err(|e| format!("脚本语法错误: {}", e))?;
        let globals = ctx.globals();
        let rename: Function = globals
            .get("rename")
            .map_err(|_| "脚本未定义 function rename(ctx)".to_string())?;

        for (i, row) in rows.iter().enumerate() {
            let arg = Object::new(ctx.clone()).map_err(|e| format!("构造入参失败: {}", e))?;
            arg.set("name", row.name.clone()).map_err(|e| e.to_string())?;
            arg.set("ext", row.ext.clone()).map_err(|e| e.to_string())?;
            arg.set("dir", row.dir.clone()).map_err(|e| e.to_string())?;
            arg.set("index", row.index).map_err(|e| e.to_string())?;
            let v: rquickjs::Value = rename
                .call((arg,))
                .map_err(|e| format!("第 {} 行脚本抛错: {}", i + 1, e))?;
            let s = v
                .as_string()
                .ok_or_else(|| format!("第 {} 行脚本未返回字符串", i + 1))?
                .to_string()
                .map_err(|e| e.to_string())?;
            out.push(s);
        }
        Ok(())
    });

    res?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<JsRow> {
        vec![
            JsRow { name: "IMG_001.txt".into(), ext: "txt".into(), dir: "C:/x".into(), index: 1 },
            JsRow { name: "note.txt".into(), ext: "txt".into(), dir: "C:/x".into(), index: 2 },
        ]
    }

    #[test]
    fn rewrites_prefix() {
        let src = r#"function rename(ctx){ return ctx.name.replace("IMG_", "photo_"); }"#;
        let out = apply(src, &rows()).unwrap();
        assert_eq!(out, vec!["photo_001.txt", "note.txt"]);
    }

    #[test]
    fn no_host_access() {
        // 页面上下文里的东西在沙箱里不存在
        for probe in [
            "typeof window",
            "typeof ipc",
            "typeof fetch",
            "typeof require",
            "typeof document",
        ] {
            let src = format!("function rename(ctx){{ if({} !== 'undefined') return 'LEAK'; return ctx.name; }}", probe);
            let out = apply(&src, &rows()).unwrap();
            assert_eq!(out[0], "IMG_001.txt", "{} 在沙箱内不应存在", probe);
        }
    }

    #[test]
    fn infinite_loop_is_interrupted() {
        let src = "function rename(ctx){ while(true){} }";
        let err = apply_with_budget(src, &rows()[..1], Duration::from_millis(300));
        assert!(err.is_err(), "死循环必须被中断");
    }

    #[test]
    fn missing_rename_reports() {
        let err = apply("var x = 1;", &rows());
        assert!(err.unwrap_err().contains("rename"));
    }

    #[test]
    fn syntax_error_reports() {
        let err = apply("function rename(ctx){ return ;;; }", &rows());
        assert!(err.is_err());
    }
}
