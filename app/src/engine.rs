// engine.rs —— Aine(D16) 引擎直连层
// build.rs 把 src/build/main_gen.rs 库化（main 改名 + 顶层项 pub(crate)），
// 本模块 include 后以 crate::engine::* 暴露引擎函数与类型。前端不重复实现任何引擎逻辑。
include!(concat!(env!("OUT_DIR"), "/engine_gen.rs"));
