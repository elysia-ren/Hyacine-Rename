// build.rs —— 把 Aine(D16) 引擎源库化：main 改名 + 可见性补齐
// 输入：src/build/main_gen.rs（先运行 aine build-rust src/main.aine 生成）
// 输出：$OUT_DIR/engine_gen.rs（前端 main.rs 经 crate::engine 直连）
// 规则（按生成器的稳定形态定制，不依赖括号深度）：
//   · 列 0 顶层项（fn/struct/enum/type/const/static/trait/union）→ pub(crate)
//   · 4 空格缩进的固有 impl 方法（fn X）→ pub(crate)；
//     trait impl 方法（本生成器仅 __disp/default/from 三名）不可加可见性，跳过
//   · 4 空格缩进的 name: T 形态（结构体字段）→ pub(crate)
//   · 内层属性 #![...] 在 include! 模块中非法 → 丢弃
use std::env;
use std::fs;
use std::path::PathBuf;

fn trait_item(t: &str) -> bool {
    t.starts_with("fn __disp(") || t.starts_with("fn default(") || t.starts_with("fn from(")
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // .aine 引擎源有改动 → 重新生成 main_gen.rs（否则引擎长期陈旧）
    println!("cargo:rerun-if-changed={}", manifest.join("../src").display());
    let gen = manifest.join("../src/build/main_gen.rs");
    println!("cargo:rerun-if-changed={}", gen.display());
    {
        // 构建期工具链：tools/aine.exe（仅开发机使用，不随安装包分发）
        let aine_candidates = [
            manifest.join("../tools/aine.exe"),
            manifest.join("../aine.exe"),
            PathBuf::from("aine.exe"),
        ];
        let aine = aine_candidates.iter().find(|p| p.exists());
        let aine = match aine {
            Some(p) => p.clone(),
            None => {
                // 开发机回退：Aine 仓库的 release 工具链
                manifest.join("../../Aine/target/release/aine.exe")
            }
        };
        if aine.exists() {
            let status = std::process::Command::new(&aine)
                .args(["build-rust", "src/main.aine"])
                .current_dir(manifest.parent().unwrap())
                .status()
                .expect("运行 aine build-rust 失败");
            if !status.success() {
                panic!("aine build-rust 失败（引擎源编译不过）");
            }
        }
    }
    let src = fs::read_to_string(&gen)
        .expect("引擎源缺失：先运行 aine build-rust src/main.aine");

    let mut out = String::with_capacity(src.len() + 16384);
    for line in src.lines() {
        // 内层属性（#![...]）在 include! 模块里非法，丢弃
        if line.starts_with("#!") {
            continue;
        }
        let t = line.trim_start();
        let indent = line.len() - t.len();
        let is_field = indent == 4
            && !t.starts_with("fn ")
            && !t.starts_with("let ")
            && !t.starts_with("//")
            && !t.starts_with("#[")
            && !t.starts_with("match ")
            && !t.starts_with("return ")
            && !t.starts_with("if ")
            && !t.starts_with("for ")
            && !t.starts_with("while ")
            && !t.starts_with("self")
            && !t.starts_with("mut ")
            && !t.starts_with("__t")
            && !t.starts_with("__g")
            && !t.starts_with("__w")
            && !t.starts_with("__cb")
            && !t.starts_with("__Cap")
            && !t.starts_with("__go")
            && ((t.contains(": ") && !t.contains("(")) || t.contains(":(&"));

        let owned;
        let l = if line.starts_with("fn main() {") {
            owned = "pub(crate) fn __engine_main() {".to_string();
            owned.as_str()
        } else if line.starts_with("fn ")
            || line.starts_with("struct ")
            || line.starts_with("enum ")
            || line.starts_with("type ")
            || line.starts_with("const ")
            || line.starts_with("static ")
            || line.starts_with("trait ")
            || line.starts_with("union ")
        {
            owned = format!("pub(crate) {}", line);
            owned.as_str()
        } else if indent == 4 && t.starts_with("fn ") && !trait_item(t) {
            owned = format!("pub(crate) {}", line);
            owned.as_str()
        } else if is_field {
            owned = format!("    pub(crate) {}", t);
            owned.as_str()
        } else {
            line
        };
        out.push_str(l);
        out.push('\n');
    }

    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(dir.join("engine_gen.rs"), out).unwrap();

    // 嵌入应用图标（快捷方式/任务栏/资源管理器）
    #[cfg(target_os = "windows")]
    {
        let icon = manifest.join("../assets/icons/hyacine.ico");
        println!("cargo:rerun-if-changed={}", icon.display());
        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon.to_str().unwrap());
        res.compile().expect("嵌入图标失败（检查 assets/icons/hyacine.ico）");
    }
}
