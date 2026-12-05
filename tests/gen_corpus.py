# gen_corpus.py —— 生成 M1 差分语料（≥60 例）
import json

cases = []
def case(name, files, rules, expect, profile="NTFS", after=None):
    c = {"name": name, "profile": profile, "files": files, "rules": rules, "expect": expect}
    if after:
        c["after"] = after
    cases.append(c)

def R(kind, body, scope_stem=True, scope_ext=False, protect=None, enabled=True):
    r = {"kind": kind, "enabled": enabled, "scope": {"stem": scope_stem, "ext": scope_ext}, "body": body}
    if protect is not None:
        r["protect"] = protect
    return r

def E(f, t, s="ok"):
    return {"from": f, "to": t, "status": s}

BS = chr(92)

# ---- R01 查找替换（10）----
case("r01_text_basic", ["IMG_001.jpg"], [R("replace", {"find": "IMG_", "with": "REP_", "all": True})], [E("IMG_001.jpg", "REP_001.jpg")])
case("r01_text_first", ["aaa.txt"], [R("replace", {"find": "a", "with": "b", "all": False})], [E("aaa.txt", "baa.txt")])
case("r01_text_all", ["aaa.txt"], [R("replace", {"find": "a", "with": "b", "all": True})], [E("aaa.txt", "bbb.txt")])
case("r01_ci", ["xAbCy.txt"], [R("replace", {"find": "abc", "with": "q", "all": True, "case_sensitive": False})], [E("xAbCy.txt", "xqy.txt")])
case("r01_cs_miss", ["xAbCy.txt"], [R("replace", {"find": "abc", "with": "q", "all": True, "case_sensitive": True})], [E("xAbCy.txt", "xAbCy.txt", "unchanged")])
case("r01_regex_group", ["IMG_4821.jpg"], [R("replace", {"find": "^IMG_(" + BS + "d+)$", "with": "shot-$1", "regex": True})], [E("IMG_4821.jpg", "shot-4821.jpg")])
case("r01_regex_all", ["hello.txt"], [R("replace", {"find": "l+", "with": "L", "regex": True, "all": True})], [E("hello.txt", "heLo.txt")])
case("r01_regex_err", ["ok.txt"], [R("replace", {"find": "(unclosed", "with": "x", "regex": True})], [E("ok.txt", "ok.txt", "invalid")])
case("r01_scope_ext", ["IMG.JPG"], [R("replace", {"find": "JPG", "with": "png", "all": True}, scope_stem=False, scope_ext=True)], [E("IMG.JPG", "IMG.png")])
case("r01_scope_stem", ["jpgname.txt"], [R("replace", {"find": "jpg", "with": "png", "all": False})], [E("jpgname.txt", "pngname.txt")])

# ---- R02 大小写（8）----
case("r02_lower", ["ABC.TXT"], [R("case", {"style": "lower"}, scope_ext=True)], [E("ABC.TXT", "abc.txt")])
case("r02_upper", ["abc.txt"], [R("case", {"style": "upper"}, scope_ext=True)], [E("abc.txt", "ABC.TXT")])
case("r02_title", ["my file.txt"], [R("case", {"style": "title"}, scope_ext=False)], [E("my file.txt", "My File.txt")])
case("r02_sentence", ["my FILE.txt"], [R("case", {"style": "sentence"}, scope_ext=False)], [E("my FILE.txt", "My file.txt")])
case("r02_camel", ["my file.txt"], [R("case", {"style": "camel"}, scope_ext=False)], [E("my file.txt", "myFile.txt")])
case("r02_pascal", ["my file.txt"], [R("case", {"style": "pascal"}, scope_ext=False)], [E("my file.txt", "MyFile.txt")])
case("r02_snake", ["my-file.txt"], [R("case", {"style": "snake"}, scope_ext=False)], [E("my-file.txt", "my_file.txt")])
case("r02_kebab", ["my file.txt"], [R("case", {"style": "kebab"}, scope_ext=False)], [E("my file.txt", "my-file.txt")])

# ---- R03 插入（6）----
case("r03_prefix", ["abc.txt"], [R("insert", {"text": "X", "at": "prefix"})], [E("abc.txt", "Xabc.txt")])
case("r03_suffix", ["abc.txt"], [R("insert", {"text": "X", "at": "suffix"})], [E("abc.txt", "abcX.txt")])
case("r03_index", ["abcd.txt"], [R("insert", {"text": "X", "at": "index", "index": 2}, scope_ext=False)], [E("abcd.txt", "abXcd.txt")])
case("r03_before", ["a-b-c.txt"], [R("insert", {"text": "X", "at": "before", "marker": "-", "all": True}, scope_ext=False)], [E("a-b-c.txt", "aX-bX-c.txt")])
case("r03_after", ["a-b.txt"], [R("insert", {"text": "X", "at": "after", "marker": "-", "all": False}, scope_ext=False)], [E("a-b.txt", "a-Xb.txt")])
case("r03_prefix_num", ["n.txt"], [R("insert", {"text": "%counter:3%_", "at": "prefix"})], [E("n.txt", "001_n.txt")])

# ---- R04 删除（6）----
case("r04_chars", ["a-b.txt"], [R("remove", {"what": "chars", "chars": "-"}, scope_ext=False)], [E("a-b.txt", "ab.txt")])
case("r04_word_once", ["aaa.txt"], [R("remove", {"what": "word", "word": "a", "all": False}, scope_ext=False)], [E("aaa.txt", "aa.txt")])
case("r04_range", ["abcd.txt"], [R("remove", {"what": "range", "from": 2, "to": 3}, scope_ext=False)], [E("abcd.txt", "ad.txt")])
case("r04_range_neg", ["abcdef.txt"], [R("remove", {"what": "range", "from": -3, "to": -2}, scope_ext=False)], [E("abcdef.txt", "abcf.txt")])
case("r04_digits", ["v2.txt"], [R("remove", {"what": "digits"}, scope_ext=False)], [E("v2.txt", "v.txt")])
case("r04_duplicates", ["__x.txt"], [R("remove", {"what": "duplicates", "text": "_"}, scope_ext=False)], [E("__x.txt", "_x.txt")])

# ---- R05 修剪（3）----
case("r05_ws", [" x .txt"], [R("trim", {"whitespace": True}, scope_ext=False)], [E(" x .txt", "x.txt")])
case("r05_collapse", ["a  b.txt"], [R("trim", {"whitespace": False, "collapse_spaces": True}, scope_ext=False)], [E("a  b.txt", "a b.txt")])
case("r05_chars", ["_x_.txt"], [R("trim", {"whitespace": False, "chars": "_"}, scope_ext=False)], [E("_x_.txt", "x.txt")])

# ---- R06 序列编号（6）----
case("r06_pad3", ["f.txt"], [R("number", {"start": 1, "step": 1, "pad": 3, "at": "suffix"})], [E("f.txt", "f001.txt")])
case("r06_start_step", ["f.txt"], [R("number", {"start": 10, "step": 5, "pad": 2, "at": "suffix"})], [E("f.txt", "f10.txt")])
case("r06_prefix", ["f.txt"], [R("number", {"start": 7, "pad": 2, "at": "prefix"})], [E("f.txt", "07f.txt")])
case("r06_sort_name", ["b.txt", "a.txt", "c.txt"], [R("number", {"sort": "name", "pad": 3, "at": "suffix"})],
     [E("a.txt", "a001.txt"), E("b.txt", "b002.txt"), E("c.txt", "c003.txt")])
case("r06_desc", ["a.txt", "b.txt", "c.txt"], [R("number", {"sort": "name", "pad": 2, "descending": True, "at": "suffix"})],
     [E("a.txt", "a03.txt"), E("b.txt", "b02.txt"), E("c.txt", "c01.txt")])
case("r06_reset_folder", ["r1.txt", "r2.txt", "sub" + BS + "s1.txt"],
     [R("number", {"sort": "name", "pad": 3, "reset_per_folder": True, "at": "suffix"})],
     [E("r1.txt", "r1001.txt"), E("r2.txt", "r2002.txt"), E("s1.txt", "s1001.txt")])

# ---- R07 扩展名（5）----
case("r07_lower", ["X.JPG"], [R("extension", {"mode": "lower"}, scope_stem=False, scope_ext=True)], [E("X.JPG", "X.jpg")])
case("r07_upper", ["x.jpg"], [R("extension", {"mode": "upper"}, scope_stem=False, scope_ext=True)], [E("x.jpg", "x.JPG")])
case("r07_set", ["a.txt"], [R("extension", {"mode": "set", "ext": "png"}, scope_stem=False, scope_ext=True)], [E("a.txt", "a.png")])
case("r07_fill", ["noext"], [R("extension", {"mode": "fill", "ext": "txt"}, scope_stem=False, scope_ext=True)], [E("noext", "noext.txt")])
case("r07_remove", ["a.txt"], [R("extension", {"mode": "remove"}, scope_stem=False, scope_ext=True)], [E("a.txt", "a")])

# ---- R08 净化（4）----
case("r08_illegal", ["a.txt"], [R("insert", {"text": "<", "at": "prefix"}, scope_ext=False),
     R("sanitise", {"illegal": True, "replacement": "_"}, scope_ext=False)], [E("a.txt", "_a.txt")])
case("r08_collapse", ["a  b.txt"], [R("sanitise", {"illegal": False, "collapse_spaces": True}, scope_ext=False)], [E("a  b.txt", "a b.txt")])
case("r08_trim_dots", ["x...txt"], [R("sanitise", {"illegal": False, "trim_dots_spaces": True}, scope_ext=False)], [E("x...txt", "x.txt")])
case("r08_replacement", ["a.txt"], [R("insert", {"text": "<", "at": "prefix"}, scope_ext=False),
     R("sanitise", {"illegal": True, "replacement": "!"}, scope_ext=False)], [E("a.txt", "!a.txt")])

# ---- R09 模板（6）----
case("r09_stem_ext", ["x.txt"], [R("template", {"template": "%stem%-new.%ext%"})], [E("x.txt", "x-new.txt")])
case("r09_counter3", ["x.txt"], [R("template", {"template": "%counter:3%_%stem%.%ext%"})], [E("x.txt", "001_x.txt")])
case("r09_slice", ["abcdef.txt"], [R("template", {"template": "%n:2..4%.%ext%"})], [E("abcdef.txt", "bcd.txt")])
case("r09_parent", ["d" + BS + "x.txt"], [R("template", {"template": "%parent%_%stem%.%ext%"})], [E("x.txt", "d_x.txt")])
case("r09_name", ["x.txt"], [R("template", {"template": "%name%"})], [E("x.txt", "x.txt", "unchanged")])
case("r09_unknown", ["x.txt"], [R("template", {"template": "%foo%"})], [E("x.txt", "x.txt", "invalid")])

# ---- R10 移动到子目录（3）----
case("r10_counter", ["x.txt"], [R("move_into", {"template": "%counter%"})], [E("x.txt", "x.txt")], after=["1" + BS + "x.txt"])
case("r10_static", ["x.txt", "y.txt"], [R("move_into", {"template": "arch"})], [E("x.txt", "x.txt"), E("y.txt", "y.txt")],
     after=["arch" + BS + "x.txt", "arch" + BS + "y.txt"])
case("r10_parent", ["d" + BS + "x.txt"], [R("move_into", {"template": "%parent%"})], [E("x.txt", "x.txt")], after=["d" + BS + "d" + BS + "x.txt"])

# ---- R11 CSV（3）----
case("r11_basic", ["old.txt"], [R("csv_map", {"path": "_corpus" + BS + "map1.csv"})], [E("old.txt", "new.txt")])
case("r11_missing", ["zzz.txt"], [R("csv_map", {"path": "_corpus" + BS + "map1.csv"})], [E("zzz.txt", "zzz.txt", "unchanged")])
case("r11_ci", ["old.txt"], [R("csv_map", {"path": "_corpus" + BS + "map1.csv"})], [E("old.txt", "new.txt")], profile="FAT32")

# ---- 校验与安全（8）----
# ---- R13 目标占用（目标已存在，占用者不参与改名）----
case("v_occupy_unchanged", ["a.txt", "b.txt"], [R("replace", {"find": "a", "with": "b", "all": True})],
     [E("a.txt", "b.txt", "collision"), E("b.txt", "b.txt", "unchanged")])
case("v_case_only_ok", ["ABC.txt"], [R("case", {"style": "lower"}, scope_ext=False)],
     [E("ABC.txt", "abc.txt", "ok")])
case("v_collision", ["a1.txt", "a2.txt"], [R("remove", {"what": "range", "from": 1, "to": 2}, scope_ext=False)],
     [E("a1.txt", ".txt", "collision"), E("a2.txt", ".txt", "collision")])
case("v_reserved", ["CON1.txt"], [R("replace", {"find": "CON1", "with": "CON"})], [E("CON1.txt", "CON.txt", "reserved")])
case("v_too_long", ["a.txt"], [R("insert", {"text": "A" * 300, "at": "prefix"})], [E("a.txt", "A" * 300 + "a.txt", "too_long")])
case("v_illegal_insert", ["a.txt"], [R("insert", {"text": "<", "at": "prefix"})], [E("a.txt", "<a.txt", "invalid")])
case("v_case_only", ["IMG.JPG"], [R("extension", {"mode": "lower"}, scope_stem=False, scope_ext=True)], [E("IMG.JPG", "IMG.jpg")], after=["IMG.jpg"])
case("v_protect_violated", ["IMG_001.jpg"], [R("replace", {"find": "IMG_", "with": "R", "all": True}, protect=["IMG_"])],
     [E("IMG_001.jpg", "IMG_001.jpg", "invalid")])
case("v_protect_absent", ["IMG_001.jpg"], [R("replace", {"find": "IMG_", "with": "R", "all": True}, protect=["ZZZ"])], [E("IMG_001.jpg", "R001.jpg")])
case("v_disabled", ["abc.txt"], [R("replace", {"find": "abc", "with": "xyz", "all": True}, enabled=False)], [E("abc.txt", "abc.txt", "unchanged")])

# ---- 跨档案（4）----
case("p_ntfs_illegal_lt", ["a.txt"], [R("insert", {"text": "<", "at": "prefix"})], [E("a.txt", "<a.txt", "invalid")], profile="NTFS")
case("p_ext4_allows_lt", ["a.txt"], [R("insert", {"text": "<", "at": "prefix"})], [E("a.txt", "<a.txt")], profile="EXT4")
case("p_ext4_cjk_bytes", ["照" * 100 + ".txt"], [R("insert", {"text": "x", "at": "prefix"})],
     [E("照" * 100 + ".txt", "x" + "照" * 100 + ".txt", "too_long")], profile="EXT4")
case("p_ntfs_cjk_ok", ["照" * 100 + ".txt"], [R("insert", {"text": "x", "at": "prefix"})],
     [E("照" * 100 + ".txt", "x" + "照" * 100 + ".txt")], profile="NTFS")

with open("corpus.jsonl", "w", encoding="utf-8", newline="\n") as f:
    for c in cases:
        f.write(json.dumps(c, ensure_ascii=False) + "\n")
print(f"corpus: {len(cases)} cases")
