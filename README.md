# Hyacine Rename

Windows 批量文件重命名工具。扫描目录 → 按规则栈生成改名计划 → 预览确认 → 执行（写 JSONL 日志）→ 可撤销。

引擎与 UI 用 [Aine](https://github.com/elysia-ren/Aine) 语言编写，发布时经 Aine 的 Rust 发射（D16）编译成原生程序；界面是 WebView2 前端，与引擎同进程直连。

## 功能

- **12 类规则**：查找替换（含正则）、大小写、插入、删除字符、修剪、编号、扩展名、规范化、模板（token）、移入子目录、CSV 映射、JS 脚本
- **规则栈**：按顺序执行，可拖动排序、单独启停、复制、删除
- **预览与筛选**：逐行状态（可执行 / 未更改 / 已排除 / 需注意）、按状态与扩展名筛选、搜索、逐行勾选、手动改写目标名
- **安全执行**：先写 JSONL 日志再改名；两阶段改名处理循环交换；执行后可撤销
- **JS 脚本规则**：`function rename(ctx)` 返回新文件名，本地求值，支持试跑
- **AI 助手**：自然语言生成规则或脚本，经 [Umber](https://github.com/elysia-ren/Umber) 模型运行时（内置厂商预设、系统钥匙串存密钥），生成结果进预览确认后才落地

## 参考

功能与交互设计上参考了以下开源重命名工具（全部代码为本项目独立编写，未复制或移植上述项目的源码）：

- [ZRename](https://github.com/TheHolyOneZ/ZRename) —— 规则栈 + 计划先行 + 可重启撤销的整体形态
- [Szyszka](https://github.com/qarmin/szyszka) —— 大批量扫描与规则执行的性能取舍
- [KRename](https://apps.kde.org/krename/) —— 模板 token 与元数据（EXIF/ID3）参与命名
- [FreeReNamer](https://github.com/robinfriedli/freerenamer) —— 脚本规则与多套预设配置
- [den4b ReNamer](https://www.den4b.com/products/renamer) —— 规则类型划分与保护词（protect）概念

## 目录

```
src/                 Aine 引擎源码（扫描/规则/规划/执行/日志/会话）
src/build/main_gen.rs  引擎 Rust 发射产物（cargo build 的输入）
app/                 宿主 crate：wry + tao WebView2 窗口，库化链接引擎
app/webui/index.html 前端（单文件，含全部样式与脚本）
ai-sidecar/          hyacine-ai.exe 侧车（Umber FFI，行 JSON 协议）
vendor/umber/        Umber 运行时源码（path 依赖）
packaging/           皮肤重建脚本、NSIS 安装器脚本、模型目录
docs/                设计文档
tests/               引擎测试与对拍脚本
```

## 构建

前置：

1. Rust（stable，x86_64-pc-windows-msvc）
2. WebView2 运行时（Windows 10/11 通常已预装）
3. Aine 工具链：把 `aine.exe` 放到 `tools/aine.exe`（仅改动 `src/*.aine` 后重新发射引擎时需要；不改引擎则用仓库内已提交的 `src/build/main_gen.rs` 即可）

```bat
cd app
cargo build --release
```

产物：`app\target\release\hyacine-rename.exe`。

侧车：

```bat
cd ai-sidecar
cargo build --release
```

安装包（需 NSIS）：把主程序与侧车放进 `dist\Hyacine-Rename\`（侧车置于 `ai\` 子目录，模型目录置于 `ai\resources\`），然后

```bat
cd packaging
makensis hyacine-rename.nsi
```

## 数据位置

- 设置 / 日志 / Profile：`%LOCALAPPDATA%\Hyacine Rename\`
- API 密钥：Windows 凭据管理器（服务名 `Hyacine Rename`），配置文件只存引用
- 模型目录：`ai\resources\catalog.json`（随包）

## 许可

MIT
