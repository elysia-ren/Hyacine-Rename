#!/usr/bin/env python3
# dual_backend.py —— 双后端对拍：解释器(aine run / aine test) vs 原生(aine build-rust → exe)
#
# 做法：在 tests/ 目录内原地顺序跑完整个测试集。
#   1) 解释器连跑 N 遍(默认 2)，先证明测试集自身"状态幂等"(输出与文件系统终态可复现)；
#   2) 原生后端：每个测试 aine build-rust 编译后运行 exe
#      (无 main 的 @test 套件由 D16 自动生成与 aine test 同格式的测试入口)；
#   3) 逐字节比对 stdout 与退出码，并比对两条序列结束后的文件系统终态(相对路径 → 内容指纹)。
# 文件系统终态比对会忽略编译产物(*.exe/*.pdb/build/)、带时间戳的运行目录，
# 并对日志类文件屏蔽毫秒时间戳——这些差异不反映语义。
# 本脚本只读取/编译/运行测试，不做删除或恢复目录的操作。
#
# 用法：python -I -u tests/dual_backend.py [--aine <aine.exe>] [--only probe1,runner] [--repeat 2]
#       环境变量 AINE_EXE 可替代 --aine。任一差异 → 退出码 1。

import hashlib
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_AINE = os.environ.get("AINE_BIN", "tools/aine.exe")
DEFAULT_TESTS = [
    "probe1", "probe2", "probe3", "probe4", "probe5", "probe6", "probe7",
    "probe7_script", "probe8", "probe_aiui", "runner",
]
# 文件系统终态比对忽略的路径: 编译产物, 以及路径段里含 13 位数字(毫秒时间戳)的运行目录/日志
# (各探针每次运行都新建 <名>_<now_ms> 沙箱与 j_<now_ms>.jsonl, 不反映语义)
# 易失项：构建产物、时间戳沙箱，以及 rustc 的临时 codegen 产物（*-cgu.N.rcgu.o，
# 编译被中断时会残留在 cwd，出现/消失都正常，不参与终态指纹）
VOLATILE = re.compile(r"(^|/)build/|\.exe$|\.pdb$|\.rcgu\.o$|(^|/)[^/]*\d{13}[^/]*(/|$)")


def parse_args(argv):
    aine = os.environ.get("AINE_EXE", DEFAULT_AINE)
    only = None
    repeat = 2
    i = 0
    while i < len(argv):
        if argv[i] == "--aine" and i + 1 < len(argv):
            aine = argv[i + 1]
            i += 2
        elif argv[i] == "--only" and i + 1 < len(argv):
            only = [x.strip() for x in argv[i + 1].split(",") if x.strip()]
            i += 2
        elif argv[i] == "--repeat" and i + 1 < len(argv):
            repeat = int(argv[i + 1])
            i += 2
        else:
            i += 1
    return aine, only, repeat


def run(cmd, timeout=300):
    # SD-16: ui{} 的编译产物是真 Win32 窗口并进消息循环; 对拍与 rust_diff 一致强制无头(解释器本身无头)
    env = dict(os.environ)
    env["AINE_UI_HEADLESS"] = "1"
    try:
        p = subprocess.run(cmd, cwd=HERE, capture_output=True, timeout=timeout, env=env)
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return 124, b"", b"TIMEOUT"


def has_main(name):
    with open(os.path.join(HERE, name + ".aine"), encoding="utf-8") as f:
        return re.search(r"^\s*fn\s+main\s*\(", f.read(), re.M) is not None


def fingerprint(full, rel):
    """内容指纹：日志类文件屏蔽 10 位以上的数字(毫秒/秒时间戳、按时间生成的 id)。"""
    with open(full, "rb") as f:
        data = f.read()
    if rel.endswith(".jsonl") or rel.endswith(".json"):
        data = re.sub(rb"\d{10,}", b"<ts>", data)
    return hashlib.sha256(data).hexdigest()


def manifest():
    """文件系统终态：相对路径 → 内容指纹(排除编译产物与带时间戳的运行目录)。"""
    out = {}
    for dp, dns, fns in os.walk(HERE):
        for fn in fns:
            full = os.path.join(dp, fn)
            rel = os.path.relpath(full, HERE).replace(os.sep, "/")
            if VOLATILE.search(rel):
                continue
            out[rel] = fingerprint(full, rel)
    return out


def first_diff(a, b, limit=6):
    la = a.decode("utf-8", "replace").split("\n")
    lb = b.decode("utf-8", "replace").split("\n")
    shown = 0
    for n in range(max(len(la), len(lb))):
        x = la[n] if n < len(la) else "<EOF>"
        y = lb[n] if n < len(lb) else "<EOF>"
        if x != y:
            yield "    行 %d\n      解释器: %s\n      原生:   %s" % (n + 1, x[:200], y[:200])
            shown += 1
            if shown >= limit:
                yield "    ...(后续差异省略)"
                return


def main():
    aine, only, repeat = parse_args(sys.argv[1:])
    tests = only if only else DEFAULT_TESTS
    if not os.path.isfile(aine):
        print("找不到 aine.exe:", aine)
        return 2
    modes = {t: ("run" if has_main(t) else "test") for t in tests}

    # 1) 解释器基线(连跑 repeat 遍, 验证状态幂等)
    base_out = None
    base_man = None
    idem = True
    for r in range(repeat):
        outs = {}
        for t in tests:
            rc, out, err = run([aine, modes[t], t + ".aine"])
            outs[t] = (rc, out, err)
        man = manifest()
        if base_out is None:
            base_out, base_man = outs, man
        else:
            if {k: v[:2] for k, v in outs.items()} != {k: v[:2] for k, v in base_out.items()}:
                idem = False
                print("[警告] 解释器第 %d 遍输出/退出码与第 1 遍不同(测试集非状态幂等)" % (r + 1))
            if man != base_man:
                idem = False
                print("[警告] 解释器第 %d 遍文件系统终态与第 1 遍不同:" % (r + 1))
                for k in sorted(set(base_man) | set(man)):
                    if base_man.get(k) != man.get(k):
                        print("    %s" % k)
    print("解释器基线: %d 遍, 状态幂等=%s" % (repeat, idem))

    # 2) 原生后端
    nat_out = {}
    for t in tests:
        rc_b, _, err_b = run([aine, "build-rust", t + ".aine"])
        if rc_b != 0:
            nat_out[t] = ("BUILD_FAIL", err_b[-2500:], b"")
            continue
        exe = os.path.join(HERE, t + ".exe")
        rc, out, err = run([exe])
        nat_out[t] = (rc, out, err)
    nat_man = manifest()

    # 3) 比对
    fails = 0
    print("%-14s %-5s %-8s %-9s %s" % ("测试", "模式", "结果", "退出码", "输出字节"))
    for t in tests:
        brc, bout, _ = base_out[t]
        nrc, nout, _ = nat_out[t]
        ok = (brc == nrc) and (bout == nout)
        if ok:
            print("%-14s %-5s %-8s %-9s %d" % (t, modes[t], "PASS", nrc, len(nout)))
        else:
            fails += 1
            print("%-14s %-5s %-8s %s/%s      %d/%d" % (t, modes[t], "FAIL", brc, nrc, len(bout), len(nout)))
            if nrc == "BUILD_FAIL":
                print(nout.decode("utf-8", "replace")[-2000:])
            else:
                for line in first_diff(bout, nout):
                    print(line)
    man_ok = nat_man == base_man
    if not man_ok:
        fails += 1
        for k in sorted(set(base_man) | set(nat_man)):
            if base_man.get(k) != nat_man.get(k):
                kind = "仅解释器" if k not in nat_man else ("仅原生" if k not in base_man else "内容不同")
                print("  [终态差异] %s  %s" % (kind, k))
    same = sum(1 for t in tests if base_out[t][:2] == nat_out[t][:2])
    print("—— 对拍 %d/%d 一致；文件系统终态一致=%s；解释器状态幂等=%s" % (same, len(tests), man_ok, idem))
    return 0 if (fails == 0 and idem) else 1


if __name__ == "__main__":
    sys.exit(main())
