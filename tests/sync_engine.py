# sync_engine.py —— 把 src/ 的引擎源码同步到 tests/（消除测试副本漂移）
#
# 用法：
#   python -I tests/sync_engine.py          # 同步：src/*.aine → tests/
#   python -I tests/sync_engine.py --check  # 只校验，不一致返回码 1
#
# 背景：tests/ 下的 .aine 是引擎模块的副本（aine run 按同目录解析模块），
# 手工维护会漂移，导致"测试通过 ≠ 实际引擎正确"。改完 src/ 后先跑同步。
import io
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "src")
TESTS = os.path.join(ROOT, "tests")


def engine_files():
    out = []
    for name in sorted(os.listdir(SRC)):
        if not name.endswith(".aine"):
            continue
        if not name.startswith("hr_"):
            continue  # 只同步引擎模块，main.aine / ui_*.aine 不进测试
        out.append(name)
    return out


def main():
    check = "--check" in sys.argv[1:]
    drift = []
    synced = []
    for name in engine_files():
        src_path = os.path.join(SRC, name)
        dst_path = os.path.join(TESTS, name)
        src = io.open(src_path, "rb").read()
        dst = io.open(dst_path, "rb").read() if os.path.exists(dst_path) else None
        if dst == src:
            continue
        if check:
            drift.append(name)
        else:
            io.open(dst_path, "wb").write(src)
            synced.append(name)

    if check:
        if drift:
            print("测试目录引擎副本与 src 不一致（%d 个）：" % len(drift))
            for n in drift:
                print("  " + n)
            print("执行 python -I tests/sync_engine.py 同步后再跑测试。")
            return 1
        print("测试目录引擎副本与 src 一致（%d 个文件）。" % len(engine_files()))
        return 0

    if synced:
        print("已同步 %d 个文件：" % len(synced))
        for n in synced:
            print("  " + n)
    else:
        print("无需同步（%d 个文件已一致）。" % len(engine_files()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
