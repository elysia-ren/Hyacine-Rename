# audit_escapes.py —— 扫描 Aine 源文件中的单反斜杠转义损坏（严格版，无白名单）
# 合法形态只有：双反斜杠后跟字母（\\d 正则/\\n 转义）或 \"。
# 单个反斜杠后跟任何字母 = bash 传输折叠造成的损坏，必须修复。
import os

BS = chr(92)  # 反斜杠
bad = []
for d in ["src", "tests", "script_templates"]:
    if not os.path.isdir(d):
        continue
    for fn in os.listdir(d):
        if not fn.endswith(".aine"):
            continue
        p = os.path.join(d, fn)
        for ln, line in enumerate(open(p, encoding="utf-8"), 1):
            s = line.rstrip("\n").rstrip("\r")
            for k in range(len(s) - 1):
                if s[k] == BS and s[k + 1].isalpha():
                    if k > 0 and s[k - 1] == BS:
                        continue  # 双反斜杠后跟字母 → 合法
                    bad.append((p, ln, s[:100]))
                    break
for b in bad:
    print(f"{b[0]}:{b[1]}: {b[2]}")
print(f"--- {len(bad)} suspicious lines")
