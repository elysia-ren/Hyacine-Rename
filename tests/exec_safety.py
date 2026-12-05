# exec_safety.py —— 真实文件系统上的执行/撤销安全回归（不依赖 GUI）
#
# 覆盖：
#   1. 循环交换 a↔b（CSV 映射）
#   2. 链式 a→b, b→c（目标腾空后落位）
#   3. 目标被未参与文件占用 → 计划判 collision，执行不动磁盘
#   4. 仅大小写改名（临时名中转）
#   5. 撤销按逆序还原文名，且目标被外部修改时拒绝撤销
#   6. 执行后日志里写的是最终状态（done/failed），不是 pending
#
# 用法：python -I tests/exec_safety.py
import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
AINE = os.environ.get("AINE_BIN", os.path.join(ROOT, "tools", "aine.exe"))
TESTS = os.path.join(ROOT, "tests")
CLI = "exec_entry.aine"

try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

passed = []
failed = []


def ok(name):
    passed.append(name)
    print("PASS " + name)


def bad(name, why):
    failed.append((name, why))
    print("FAIL " + name + " :: " + str(why))


def run(args, cwd=None):
    # Aine 按当前目录解析引擎模块，必须固定在 tests/ 下执行；路径参数一律传绝对路径
    p = subprocess.run([AINE, "run", os.path.join(TESTS, CLI)] + args,
                       cwd=TESTS, capture_output=True, timeout=120)
    return (p.returncode,
            p.stdout.decode("utf-8", "replace"),
            p.stderr.decode("utf-8", "replace"))


def rules_file(sandbox, rules):
    path = os.path.join(sandbox, "_rules.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"rules": rules}, f, ensure_ascii=False)
    return path


def make_sandbox(files):
    d = tempfile.mkdtemp(prefix="hyacine_exec_")
    for name, content in files.items():
        full = os.path.join(d, name)
        os.makedirs(os.path.dirname(full), exist_ok=True) if os.path.dirname(full) else None
        with open(full, "w", encoding="utf-8") as f:
            f.write(content)
    return d


def listing(d):
    out = []
    for dp, dns, fns in os.walk(d):
        for fn in fns:
            if fn in ("_rules.json",) or fn.endswith(".jsonl"):
                continue
            out.append(os.path.relpath(os.path.join(dp, fn), d).replace(os.sep, "/"))
    return sorted(out)


def csv_map_rule(csv_path):
    return {"kind": "csv_map", "enabled": True, "scope": {"stem": False, "ext": False},
            "body": {"path": csv_path, "match_full_name": False}}


def replace_rule(find, with_):
    return {"kind": "replace", "enabled": True, "scope": {"stem": True, "ext": False},
            "body": {"find": find, "with": with_, "all": True}}


def case_rule(style):
    return {"kind": "case", "enabled": True, "scope": {"stem": True, "ext": False},
            "body": {"style": style}}


# ── 1. 循环交换 a ↔ b ──
def t_swap():
    d = make_sandbox({"a.txt": "AAA", "b.txt": "BBB"})
    csv = os.path.join(d, "_map.csv")
    with open(csv, "w", encoding="utf-8") as f:
        f.write("a.txt,b.txt\nb.txt,a.txt\n")
    rf = rules_file(d, [csv_map_rule(csv)])
    code, out, err = run(["rename", d, "--rules", rf, "--journal", os.path.join(d, "_j.jsonl")], d)
    got = {n: open(os.path.join(d, n), encoding="utf-8").read() for n in listing(d) if n.endswith(".txt")}
    if got.get("a.txt") == "BBB" and got.get("b.txt") == "AAA":
        ok("1 循环交换 a↔b")
    else:
        bad("1 循环交换 a↔b", (got, out[-300:], err[-300:]))
    # 撤销后应完全还原
    code, out, err = run(["undo", os.path.join(d, "_j.jsonl")], d)
    got2 = {n: open(os.path.join(d, n), encoding="utf-8").read() for n in listing(d) if n.endswith(".txt")}
    if got2.get("a.txt") == "AAA" and got2.get("b.txt") == "BBB":
        ok("1b 交换后撤销还原")
    else:
        bad("1b 交换后撤销还原", (got2, out[-300:]))
    shutil.rmtree(d, ignore_errors=True)


# ── 2. 链式 a→b, b→c ──
def t_chain():
    d = make_sandbox({"a.txt": "A", "b.txt": "B"})
    csv = os.path.join(d, "_map.csv")
    with open(csv, "w", encoding="utf-8") as f:
        f.write("a.txt,b.txt\nb.txt,c.txt\n")
    rf = rules_file(d, [csv_map_rule(csv)])
    code, out, err = run(["rename", d, "--rules", rf, "--journal", os.path.join(d, "_j.jsonl")], d)
    got = {n: open(os.path.join(d, n), encoding="utf-8").read() for n in listing(d) if n.endswith(".txt")}
    if got.get("b.txt") == "A" and got.get("c.txt") == "B" and "a.txt" not in got:
        ok("2 链式 a→b, b→c")
    else:
        bad("2 链式 a→b, b→c", (got, out[-300:]))
    shutil.rmtree(d, ignore_errors=True)


# ── 3. 目标被未参与文件占用 → 计划 collision ──
def t_occupied():
    d = make_sandbox({"a.txt": "A", "b.txt": "B"})
    rf = rules_file(d, [replace_rule("a", "b")])
    code, out, err = run(["plan", d, "--rules", rf], d)
    after = listing(d)
    if "collision" in out and after == ["a.txt", "b.txt"]:
        ok("3 目标被占用 → collision 且不动磁盘")
    else:
        bad("3 目标被占用 → collision 且不动磁盘", (out[-400:], after))
    shutil.rmtree(d, ignore_errors=True)


# ── 4. 仅大小写改名 ──
def t_case_only():
    d = make_sandbox({"ABC.TXT": "x"})
    rf = rules_file(d, [{"kind": "case", "enabled": True,
                         "scope": {"stem": True, "ext": True},
                         "body": {"style": "lower"}}])
    code, out, err = run(["rename", d, "--rules", rf, "--journal", os.path.join(d, "_j.jsonl")], d)
    after = listing(d)
    if after == ["abc.txt"]:
        ok("4 仅大小写改名（临时名中转）")
    else:
        bad("4 仅大小写改名", (after, out[-300:]))
    shutil.rmtree(d, ignore_errors=True)


# ── 5. 撤销：外部改动后拒绝 ──
def t_undo_refuse():
    d = make_sandbox({"a.txt": "A"})
    rf = rules_file(d, [replace_rule("a", "z")])
    run(["rename", d, "--rules", rf, "--journal", os.path.join(d, "_j.jsonl")], d)
    # 篡改目标内容（大小变化）→ 撤销必须跳过
    with open(os.path.join(d, "z.txt"), "a", encoding="utf-8") as f:
        f.write("tampered")
    code, out, err = run(["undo", os.path.join(d, "_j.jsonl")], d)
    after = listing(d)
    if after == ["z.txt"] and "跳过" in out:
        ok("5 目标被改动 → 撤销拒绝")
    else:
        bad("5 目标被改动 → 撤销拒绝", (after, out[-300:]))
    shutil.rmtree(d, ignore_errors=True)


# ── 6. 日志写最终状态 ──
def t_journal_status():
    d = make_sandbox({"a.txt": "A", "b.txt": "B"})
    csv = os.path.join(d, "_map.csv")
    with open(csv, "w", encoding="utf-8") as f:
        f.write("a.txt,b.txt\nb.txt,a.txt\n")
    jp = os.path.join(d, "_j.jsonl")
    rf = rules_file(d, [csv_map_rule(csv)])
    run(["rename", d, "--rules", rf, "--journal", jp], d)
    states = []
    with open(jp, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            obj = json.loads(line)
            if obj.get("t") == "row":
                states.append(obj.get("st"))
    if states and all(s == "done" for s in states):
        ok("6 日志写最终状态 done")
    else:
        bad("6 日志写最终状态 done", states)
    shutil.rmtree(d, ignore_errors=True)


def main():
    for fn in (t_swap, t_chain, t_occupied, t_case_only, t_undo_refuse, t_journal_status):
        try:
            fn()
        except Exception as e:  # 单项异常不中断其余用例
            bad(fn.__name__, repr(e))
    print("—— 执行安全测试: %d 通过, %d 失败" % (len(passed), len(failed)))
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
