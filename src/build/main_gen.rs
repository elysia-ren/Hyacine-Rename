// 本文件由 Aine Rust 后端自动生成
#![allow(unused)]

fn __add(a: i64, b: i64) -> i64 { a.wrapping_add(b) }
fn __sub(a: i64, b: i64) -> i64 { a.wrapping_sub(b) }
fn __mul(a: i64, b: i64) -> i64 { a.wrapping_mul(b) }
fn __div(a: i64, b: i64) -> i64 {
    if b == 0 { eprintln!("除零错误"); std::process::exit(101); }
    if a == i64::MIN && b == -1 { eprintln!("除法溢出: i64 最小值除以 -1"); std::process::exit(101); }
    a.wrapping_div(b)
}
fn __rem(a: i64, b: i64) -> i64 {
    if b == 0 { eprintln!("除零错误"); std::process::exit(101); }
    if a == i64::MIN && b == -1 { eprintln!("取余溢出: i64 最小值对 -1"); std::process::exit(101); }
    a.wrapping_rem(b)
}
fn __neg(a: i64) -> i64 {
    if a == i64::MIN { eprintln!("取负溢出: i64 最小值"); std::process::exit(101); }
    -a
}
fn __shl(a: i64, b: i64) -> i64 {
    if b < 0 || b > 63 { eprintln!("移位量越界: {}", b); std::process::exit(101); }
    ((a as u64) << b) as i64
}
fn __shr(a: i64, b: i64) -> i64 {
    if b < 0 || b > 63 { eprintln!("移位量越界: {}", b); std::process::exit(101); }
    a >> b
}
fn __strcat(a: &str, b: &str) -> String { format!("{}{}", a, b) }
fn __fnum(v: f64) -> String {
    if v == (v as i64) as f64 && v >= -1e15 && v <= 1e15 { format!("{:.1}", v) } else { __g(v) }
}
fn __g(v: f64) -> String {
    if v == 0.0 { return "0".to_string(); }
    let mag = v.abs().log10().floor() as i32;
    if mag < -5 || mag >= 6 {
        let mut s = format!("{:.5e}", v);
        if let Some(p) = s.find('e') {
            let (m, ex) = s.split_at(p);
            let m2 = m.trim_end_matches('0').trim_end_matches('.');
            s = format!("{}{}", m2, ex);
        }
        s
    } else {
        let dec = (5 - mag).max(0) as usize;
        let mut s = format!("{:.*}", dec, v);
        if s.contains('.') { while s.ends_with('0') { s.pop(); } if s.ends_with('.') { s.pop(); } }
        s
    }
}

#[derive(Clone, PartialEq, Debug)]
struct __Map<V> { keys: Vec<String>, vals: Vec<V> }
impl<V: Clone> __Map<V> {
    fn new() -> Self { __Map { keys: Vec::new(), vals: Vec::new() } }
    fn insert(&mut self, k: String, v: V) {
        if let Some(i) = self.keys.iter().position(|x| x == &k) { self.vals[i] = v; }
        else { self.keys.push(k); self.vals.push(v); }
    }
    fn get(&self, k: &str) -> Option<&V> {
        self.keys.iter().position(|x| x == k).and_then(|i| self.vals.get(i))
    }
    fn len(&self) -> i64 { self.keys.len() as i64 }
    fn contains(&self, k: &str) -> bool { self.keys.iter().any(|x| x == k) }
    fn remove(&mut self, k: &str) {
        if let Some(i) = self.keys.iter().position(|x| x == k) { self.keys.remove(i); self.vals.remove(i); }
    }
    fn keys(&self) -> Vec<String> { self.keys.clone() }
    fn values(&self) -> Vec<V> { self.vals.clone() }
}

trait __Disp { fn __disp(&self) -> String; }
impl __Disp for () { fn __disp(&self) -> String { "()".to_string() } }
impl __Disp for i64 { fn __disp(&self) -> String { self.to_string() } }
impl __Disp for f64 { fn __disp(&self) -> String { __fnum(*self) } }
impl __Disp for bool { fn __disp(&self) -> String { if *self { "true".into() } else { "false".into() } } }
impl __Disp for String { fn __disp(&self) -> String { self.clone() } }
impl<T: __Disp> __Disp for Vec<T> {
    fn __disp(&self) -> String {
        let parts: Vec<String> = self.iter().map(|x| x.__disp()).collect();
        format!("[{}]", parts.join(", "))
    }
}
impl<V: __Disp> __Disp for __Map<V> {
    fn __disp(&self) -> String {
        if self.keys.is_empty() { return "{  }".to_string(); }
        let parts: Vec<String> = (0..self.keys.len())
            .map(|i| format!("{}: {}", self.keys[i], self.vals[i].__disp())).collect();
        format!("{{ {} }}", parts.join(", "))
    }
}
impl<T: __Disp> __Disp for Option<T> {
    fn __disp(&self) -> String {
        match self { Some(x) => format!("Some({})", x.__disp()), None => "None".into() }
    }
}
impl<T: __Disp, E: __Disp> __Disp for Result<T, E> {
    fn __disp(&self) -> String {
        match self {
            Ok(x) => format!("Ok({})", x.__disp()),
            Err(e) => format!("Err({})", e.__disp()),
        }
    }
}

fn __cli_args() -> Vec<String> { std::env::args().skip(1).collect() }
fn __now() -> i64 { use std::time::{SystemTime, UNIX_EPOCH}; SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }
fn __now_ms() -> i64 { use std::time::{SystemTime, UNIX_EPOCH}; SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0) }
fn __read_line() -> String { let mut b = String::new(); use std::io::BufRead; std::io::stdin().lock().read_line(&mut b).unwrap_or(0); b.trim_end_matches('\n').trim_end_matches('\r').to_string() }
fn __write_file(p: &str, c: &str) -> bool { std::fs::write(p, c).is_ok() }
fn __append_file(p: &str, c: &str) -> bool { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { f.write_all(c.as_bytes()).is_ok() } else { false } }
fn __file_exists(p: &str) -> bool { std::path::Path::new(p).exists() }
fn __file_rename(f: &str, t: &str) -> bool { std::fs::rename(f, t).is_ok() }
fn __dir_create(p: &str) -> bool { std::fs::create_dir_all(p).is_ok() }
fn __file_delete(p: &str) -> bool { std::fs::remove_file(p).is_ok() }
fn __file_size(p: &str) -> i64 { match std::fs::metadata(p) { Ok(m) => m.len() as i64, Err(_) => -1 } }
fn __file_mtime(p: &str) -> i64 {
    match std::fs::metadata(p).and_then(|m| m.modified()) {
        Ok(t) => t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(-1),
        Err(_) => -1,
    }
}
fn __is_dir(p: &str) -> bool { std::path::Path::new(p).is_dir() }
fn __proc_run(prog: &str, args: &Vec<String>, stdin_text: &str) -> __Val {
    use std::io::Write;
    let mut cmd = std::process::Command::new(prog);
    for a in args.iter() {
        cmd.arg(a);
    }
    let spawned = cmd
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            let mut m = __Map::<__Val>::new();
            m.insert("exit".to_string(), __Val::I(-127));
            m.insert("stdout".to_string(), __Val::S(format!("[proc_run error: {}]", e)));
            return __Val::M(m);
        }
    };
    if let Some(mut sin) = child.stdin.take() {
        let _ = sin.write_all(stdin_text.as_bytes());
    }
    match child.wait_with_output() {
        Ok(out) => {
            let mut m = __Map::<__Val>::new();
            m.insert("exit".to_string(), __Val::I(out.status.code().unwrap_or(-1) as i64));
            m.insert("stdout".to_string(), __Val::S(String::from_utf8_lossy(&out.stdout).to_string()));
            __Val::M(m)
        }
        Err(e) => {
            let mut m = __Map::<__Val>::new();
            m.insert("exit".to_string(), __Val::I(-126));
            m.insert("stdout".to_string(), __Val::S(format!("[proc_run wait error: {}]", e)));
            __Val::M(m)
        }
    }
}
fn __b64_encode_bytes(v: &Vec<i64>) -> String {
    let bytes: Vec<u8> = v.iter().map(|x| *x as u8).collect();
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(CHARS[(b[0] >> 2) as usize] as char);
        out.push(CHARS[(((b[0] & 0x03) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { CHARS[(((b[1] & 0x0F) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { CHARS[(b[2] & 0x3F) as usize] as char } else { '=' });
    }
    out
}
fn __b64_encode_str(s: &str) -> String { let b: Vec<i64> = s.bytes().map(|x| x as i64).collect(); __b64_encode_bytes(&b) }
fn __b64_decode(s: &str) -> Vec<i64> {
    let rev = |c: u8| -> Option<u8> { match c { b'A'..=b'Z' => Some(c - b'A'), b'a'..=b'z' => Some(c - b'a' + 26), b'0'..=b'9' => Some(c - b'0' + 52), b'+' => Some(62), b'/' => Some(63), _ => None } };
    let bytes: Vec<u8> = s.bytes().filter(|c| *c != b'=' && *c != b'\n' && *c != b'\r').collect();
    let mut out: Vec<i64> = Vec::new();
    for chunk in bytes.chunks(4) {
        let b = [rev(chunk[0]).unwrap_or(0), rev(*chunk.get(1).unwrap_or(&b'A')).unwrap_or(0), rev(*chunk.get(2).unwrap_or(&b'A')).unwrap_or(0), rev(*chunk.get(3).unwrap_or(&b'A')).unwrap_or(0)];
        out.push(((b[0] << 2) | (b[1] >> 4)) as i64);
        if chunk.len() > 2 { out.push(((b[1] << 4) | (b[2] >> 2)) as i64); }
        if chunk.len() > 3 { out.push(((b[2] << 6) | b[3]) as i64); }
    }
    out
}
fn __to_bytes(s: &str) -> Vec<i64> { s.bytes().map(|x| x as i64).collect() }
// ---- 动态值(宿主异构 Map/数组语义跟随; W54-b) ----
#[derive(Clone, PartialEq, Debug)]
enum __Val { I(i64), F(f64), B(bool), S(String), V(Vec<__Val>), M(__Map<__Val>), N }
impl From<i64> for __Val { fn from(v: i64) -> Self { __Val::I(v) } }
impl From<f64> for __Val { fn from(v: f64) -> Self { __Val::F(v) } }
impl From<bool> for __Val { fn from(v: bool) -> Self { __Val::B(v) } }
impl From<String> for __Val { fn from(v: String) -> Self { __Val::S(v) } }
impl From<&str> for __Val { fn from(v: &str) -> Self { __Val::S(v.to_string()) } }
impl From<__Map<__Val>> for __Val { fn from(v: __Map<__Val>) -> Self { __Val::M(v) } }
// SD-18: 同构标量值 Map → 动态值(json_encode 链上的 Into 汇流; compiler_service 形态)
macro_rules! impl_val_from_scalar_map {
    ($t:ty, $ctor:expr) => {
        impl From<__Map<$t>> for __Val {
            fn from(v: __Map<$t>) -> Self {
                let mut m2 = __Map::new();
                for i in 0..v.keys.len() { m2.insert(v.keys[i].clone(), $ctor(v.vals[i].clone())); }
                __Val::M(m2)
            }
        }
    };
}
impl_val_from_scalar_map!(String, __Val::S);
impl_val_from_scalar_map!(i64, __Val::I);
impl_val_from_scalar_map!(f64, __Val::F);
impl_val_from_scalar_map!(bool, __Val::B);
impl<T: Into<__Val>> From<Vec<T>> for __Val { fn from(v: Vec<T>) -> Self { __Val::V(v.into_iter().map(|x| x.into()).collect()) } }
impl __Disp for __Val {
    fn __disp(&self) -> String {
        match self {
            __Val::I(i) => i.to_string(),
            __Val::F(f) => { let s2 = format!("{}", f); if s2.contains('.') || s2.contains('e') || s2.contains('E') { s2 } else { format!("{}.0", s2) } }
            __Val::B(b) => b.to_string(),
            __Val::S(s2) => s2.clone(),
            __Val::V(items) => format!("[{}]", items.iter().map(|v| v.__disp()).collect::<Vec<_>>().join(", ")),
            __Val::M(m) => format!("{{ {} }}", (0..m.keys.len()).map(|i| format!("{}: {}", m.keys[i], m.vals[i].__disp())).collect::<Vec<_>>().join(", ")),
            __Val::N => "None".to_string(),
        }
    }
}
fn __json_str_escape(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}
fn __json_encode_val_ref(v: &__Val) -> String {
    match v {
        __Val::I(i) => i.to_string(),
        __Val::F(f) => { if *f == f.trunc() && f.abs() < 1e15 { format!("{}", *f as i64) } else { format!("{}", f) } }
        __Val::B(b) => if *b { "true".to_string() } else { "false".to_string() },
        __Val::S(s2) => { let mut o = String::new(); __json_str_escape(s2, &mut o); o }
        __Val::N => "null".to_string(),
        __Val::V(items) => format!("[{}]", items.iter().map(__json_encode_val_ref).collect::<Vec<_>>().join(",")),
        __Val::M(m) => {
            let mut o = String::from("{");
            let parts: Vec<String> = (0..m.keys.len()).map(|i| { let mut k2 = String::new(); __json_str_escape(&m.keys[i], &mut k2); format!("{}:{}", k2, __json_encode_val_ref(&m.vals[i])) }).collect();
            o.push_str(&parts.join(","));
            o.push('}');
            o
        }
    }
}
fn __json_encode_val(v: &__Val) -> String { __json_encode_val_ref(v) }
// SD-18: 动态值遍历(镜像宿主 Value 动态 Map/Vec 语义 — compiler_service 注解谎言修复)
fn __val_get(v: &__Val, k: &str) -> __Val {
    match v { __Val::M(m) => m.get(k).cloned().unwrap_or(__Val::N), _ => __Val::N }
}
fn __val_or_v<T: Into<__Val>>(v: __Val, d: T) -> __Val {
    match v { __Val::N => d.into(), o => o }
}
fn __val_len(v: &__Val) -> i64 {
    match v { __Val::V(items) => items.len() as i64, __Val::M(m) => m.keys.len() as i64, __Val::S(s) => s.chars().count() as i64, _ => 0 }
}
fn __val_idx(v: &__Val, i: i64) -> __Val {
    match v {
        __Val::V(items) => {
            if i < 0 || i as usize >= items.len() { eprintln!("运行时错误: 索引越界: idx={} len={}", i, items.len()); std::process::exit(101); }
            items[i as usize].clone()
        }
        _ => __Val::N,
    }
}
// ---- 动态值入槽契约(SD-19) ----
// 动态值进入注解槽位时族别须相符(与宿主 contract_mismatch 同规则); 不符 = 运行时错误。
// 不做数值改表示、不做显示化落串: 注解是契约, 不是转换器。
fn __ck_panic(want: &str, got: &__Val) -> ! {
    eprintln!("注解契约不符: 期望 {}, 实得 {}", want, got.__disp());
    std::process::exit(101);
}
fn __ck_i(v: __Val) -> i64 { match v { __Val::I(x) => x, o => __ck_panic("i64", &o) } }
fn __ck_f(v: __Val) -> f64 { match v { __Val::F(x) => x, o => __ck_panic("f64", &o) } }
fn __ck_b(v: __Val) -> bool { match v { __Val::B(x) => x, o => __ck_panic("bool", &o) } }
fn __ck_s(v: __Val) -> String { match v { __Val::S(s2) => s2, o => __ck_panic("String", &o) } }
fn __ck_m(v: __Val) -> __Map<__Val> { match v { __Val::M(m) => m, o => __ck_panic("Map", &o) } }
fn __ck_ve(v: __Val) -> Vec<__Val> { match v { __Val::V(items) => items, o => __ck_panic("Vec", &o) } }
// 动态值 -> 元素逐一检查的具体容器
fn __ck_vec<T>(v: __Val, f: fn(__Val) -> T) -> Vec<T> {
    match v { __Val::V(items) => items.into_iter().map(f).collect(), o => __ck_panic("Vec", &o) }
}
impl Default for __Val { fn default() -> Self { __Val::N } }
// ---- 动态值运算(镜像宿主对动态值的运算规则: interp truthy / arith_op / compare / 一元) ----
fn __val_err(msg: &str) -> ! { eprintln!("{}", msg); std::process::exit(101); }
fn __val_truthy(v: &__Val) -> bool {
    match v { __Val::B(b) => *b, __Val::I(i) => *i != 0, __Val::N => false, _ => true }
}
fn __val_num_f(v: &__Val) -> f64 { match v { __Val::I(i) => *i as f64, __Val::F(f) => *f, _ => 0.0 } }
fn __val_int(v: &__Val) -> i64 { match v { __Val::I(i) => *i, __Val::F(f) => *f as i64, __Val::B(b) => *b as i64, _ => 0 } }
// op: 0加 1减 2乘 3除 4取余(按引用取操作数: 循环体内动态值可复用)
fn __val_arith(op: u8, a: &__Val, b: &__Val) -> __Val {
    match (a, b) {
        (__Val::I(x), __Val::I(y)) => {
            let (x, y) = (*x, *y);
            let v = match op {
                0 => x.wrapping_add(y),
                1 => x.wrapping_sub(y),
                2 => x.wrapping_mul(y),
                3 => {
                    if y == 0 { __val_err("除零错误"); }
                    if x == i64::MIN && y == -1 { __val_err("除法溢出: i64 最小值除以 -1"); }
                    x.wrapping_div(y)
                }
                _ => {
                    if y == 0 { __val_err("除零错误"); }
                    if x == i64::MIN && y == -1 { __val_err("取余溢出: i64 最小值对 -1"); }
                    x.wrapping_rem(y)
                }
            };
            __Val::I(v)
        }
        (__Val::F(_), __Val::F(_)) | (__Val::F(_), __Val::I(_)) | (__Val::I(_), __Val::F(_)) => {
            let (x, y) = (__val_num_f(a), __val_num_f(b));
            __Val::F(match op { 0 => x + y, 1 => x - y, 2 => x * y, 3 => x / y, _ => x % y })
        }
        (__Val::S(x), __Val::S(y)) if op == 0 => __Val::S(x.clone() + y),
        _ => __val_err("算术运算要求数值"),
    }
}
// op: 0小于 1小于等于 2大于 3大于等于(双字符串按字典序; 其余按数值, 非数值记 0)
fn __val_cmp(op: u8, a: &__Val, b: &__Val) -> bool {
    use std::cmp::Ordering::*;
    let (x, y) = match (a, b) {
        (__Val::S(xs), __Val::S(ys)) => {
            return matches!((op, xs.cmp(ys)), (0, Less) | (1, Less) | (1, Equal) | (2, Greater) | (3, Greater) | (3, Equal));
        }
        _ => (__val_num_f(a), __val_num_f(b)),
    };
    match op { 0 => x < y, 1 => x <= y, 2 => x > y, _ => x >= y }
}
fn __val_neg(v: &__Val) -> __Val {
    match v {
        __Val::I(i64::MIN) => __val_err("取负溢出: i64 最小值"),
        __Val::I(i) => __Val::I(-*i),
        __Val::F(f) => __Val::F(-*f),
        _ => __val_err("一元负号要求数值"),
    }
}
fn __val_not(v: &__Val) -> bool { match v { __Val::B(b) => !b, _ => __val_err("! 要求 bool") } }
// 具体元素容器 -> 动态元素容器(From 族仅覆盖标量元素)
fn __m_dyn<V: Into<__Val>>(m: __Map<V>) -> __Map<__Val> {
    let mut o = __Map::new();
    for (k, v) in m.keys.into_iter().zip(m.vals.into_iter()) { o.insert(k, v.into()); }
    o
}
fn __v_dyn<T: Into<__Val>>(v: Vec<T>) -> Vec<__Val> { v.into_iter().map(|x| x.into()).collect() }
fn __json_decode(s: &str) -> __Val {
    match __json_decode_val(s) {
        Ok(v) => v,
        Err(e) => { eprintln!("json_decode 错误: {}", e); std::process::exit(101); }
    }
}
struct __Jp { cs: Vec<char>, i: usize }
impl __Jp {
    fn skip_ws(&mut self) { while self.i < self.cs.len() && self.cs[self.i].is_whitespace() { self.i += 1; } }
    fn peek(&self) -> Option<char> { self.cs.get(self.i).copied() }
    fn expect(&mut self, kw: &str) -> Result<(), String> {
        for ch in kw.chars() {
            if self.peek() != Some(ch) { return Err(format!("json_decode: 期望 {}", kw)); }
            self.i += 1;
        }
        Ok(())
    }
    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some('"') { return Err("json_decode: 期望字符串".to_string()); }
        self.i += 1;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err("json_decode: 字符串未闭合".to_string()),
                Some('"') => { self.i += 1; return Ok(out); }
                Some('\\') => {
                    self.i += 1;
                    match self.peek() {
                        Some('"') => { out.push('"'); self.i += 1; }
                        Some('\\') => { out.push('\\'); self.i += 1; }
                        Some('/') => { out.push('/'); self.i += 1; }
                        Some('n') => { out.push('\n'); self.i += 1; }
                        Some('r') => { out.push('\r'); self.i += 1; }
                        Some('t') => { out.push('\t'); self.i += 1; }
                        Some('b') => { out.push('\u{08}'); self.i += 1; }
                        Some('f') => { out.push('\u{0c}'); self.i += 1; }
                        Some('u') => {
                            self.i += 1;
                            let hex: String = self.cs[self.i..self.i + 4].iter().collect();
                            self.i += 4;
                            let cp = u32::from_str_radix(&hex, 16).map_err(|_| "json_decode: 非法 \\u".to_string())?;
                            out.push(char::from_u32(cp).unwrap_or('?'));
                        }
                        _ => return Err("json_decode: 非法转义".to_string()),
                    }
                }
                Some(c) => { out.push(c); self.i += 1; }
            }
        }
    }
    fn parse_number(&mut self) -> Result<__Val, String> {
        let start = self.i;
        let mut is_float = false;
        if self.peek() == Some('-') { self.i += 1; }
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() { self.i += 1; }
            else if c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-' { is_float = true; self.i += 1; }
            else { break; }
        }
        let text: String = self.cs[start..self.i].iter().collect();
        if text.is_empty() || text == "-" { return Err("json_decode: 非法数字".to_string()); }
        if is_float { text.parse::<f64>().map(__Val::F).map_err(|_| "json_decode: 非法浮点数".to_string()) }
        else { text.parse::<i64>().map(__Val::I).map_err(|_| "json_decode: 整数溢出".to_string()) }
    }
    fn parse_value(&mut self) -> Result<__Val, String> {
        self.skip_ws();
        match self.peek() {
            None => Err("json_decode: 输入为空".to_string()),
            Some('n') => { self.expect("null")?; Ok(__Val::N) }
            Some('t') => { self.expect("true")?; Ok(__Val::B(true)) }
            Some('f') => { self.expect("false")?; Ok(__Val::B(false)) }
            Some('"') => Ok(__Val::S(self.parse_string()?)),
            Some('[') => {
                self.i += 1;
                let mut items: Vec<__Val> = Vec::new();
                self.skip_ws();
                if self.peek() == Some(']') { self.i += 1; return Ok(__Val::V(items)); }
                loop {
                    items.push(self.parse_value()?);
                    self.skip_ws();
                    match self.peek() {
                        Some(',') => { self.i += 1; }
                        Some(']') => { self.i += 1; return Ok(__Val::V(items)); }
                        _ => return Err("json_decode: 期望 , 或 ]".to_string()),
                    }
                }
            }
            Some('{') => {
                self.i += 1;
                let mut m: __Map<__Val> = __Map::new();
                self.skip_ws();
                if self.peek() == Some('}') { self.i += 1; return Ok(__Val::M(m)); }
                loop {
                    self.skip_ws();
                    let k = self.parse_string()?;
                    self.skip_ws();
                    if self.peek() != Some(':') { return Err("json_decode: 期望 :".to_string()); }
                    self.i += 1;
                    let v = self.parse_value()?;
                    m.insert(k, v);
                    self.skip_ws();
                    match self.peek() {
                        Some(',') => { self.i += 1; }
                        Some('}') => { self.i += 1; return Ok(__Val::M(m)); }
                        _ => return Err("json_decode: 期望 , 或 }".to_string()),
                    }
                }
            }
            _ => self.parse_number(),
        }
    }
}
fn __json_decode_val(s: &str) -> Result<__Val, String> {
    let mut p = __Jp { cs: s.chars().collect(), i: 0 };
    p.skip_ws();
    let v = p.parse_value()?;
    p.skip_ws();
    if p.i < p.cs.len() { return Err(format!("json_decode: 第 {} 字符后有残留", p.i)); }
    Ok(v)
}
impl<V: Clone> Default for __Map<V> {
    fn default() -> Self { __Map::new() }
}
fn __read_bytes(p: &str) -> Vec<i64> {
    match std::fs::read(p) {
        Ok(b) => b.iter().map(|x| *x as i64).collect(),
        Err(e) => { eprintln!("[read_bytes error: {}]", e); Vec::new() }
    }
}
fn __write_bytes(p: &str, data: &Vec<i64>) -> bool {
    let bytes: Vec<u8> = data.iter().map(|x| *x as u8).collect();
    std::fs::write(p, bytes).is_ok()
}
fn __file_list(p: &str) -> Vec<String> { std::fs::read_dir(p).map(|rd| rd.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string())).collect()).unwrap_or_default() }
fn __sleep(ms: i64) { std::thread::sleep(std::time::Duration::from_millis(ms.max(0) as u64)); }
fn __env(k: &str) -> String { std::env::var(k).unwrap_or_default() }
fn __vslice<T: Clone>(v: &Vec<T>, a: i64, b: i64) -> Vec<T> {
    let s = (a.max(0) as usize).min(v.len());
    let e = (b.max(0) as usize).min(v.len());
    if s >= e { Vec::new() } else { v[s..e].to_vec() }
}
fn __try_opt<T>(o: Option<T>) -> T {
    match o { Some(v) => v, None => { eprintln!("错误: None 传播到顶层"); std::process::exit(101); } }
}
fn __try_res<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    match r { Ok(v) => v, Err(e) => { eprintln!("错误: {}", e); std::process::exit(101); } }
}
fn __len_s(s: &String) -> i64 { s.chars().count() as i64 }
fn __char_at(s: &String, i: i64) -> String {
    match s.chars().nth(i as usize) {
        Some(c) => c.to_string(),
        None => { eprintln!("字符串索引越界: idx={}", i); std::process::exit(101); }
    }
}
fn __substr(s: &String, a: i64, b: i64) -> String {
    s.chars().skip(a.max(0) as usize).take((b - a).max(0) as usize).collect()
}
fn __push<T: Clone>(v: &mut Vec<T>, x: T) -> Vec<T> { v.push(x); v.clone() }
fn __pop<T: Clone>(v: &mut Vec<T>) -> Option<T> { v.pop() }
fn __vset<T: Clone>(v: &mut Vec<T>, i: i64, x: T) -> Vec<T> {
    if i < 0 || i as usize >= v.len() { eprintln!("索引越界: idx={} len={}", i, v.len()); std::process::exit(101); }
    v[i as usize] = x; v.clone()
}
fn __vinsert<T: Clone>(v: &mut Vec<T>, i: i64, x: T) -> Vec<T> {
    let p = if i < 0 { 0usize } else { (i as usize).min(v.len()) };
    v.insert(p, x); v.clone()
}
fn __vremove<T: Clone>(v: &mut Vec<T>, i: i64) -> Vec<T> {
    if i < 0 || i as usize >= v.len() { eprintln!("索引越界: idx={} len={}", i, v.len()); std::process::exit(101); }
    v.remove(i as usize); v.clone()
}
fn __vconcat<T: Clone>(a: &Vec<T>, b: &Vec<T>) -> Vec<T> {
    let mut r = a.clone(); r.extend(b.iter().cloned()); r
}
fn __vsort<T: __Disp>(v: &mut Vec<T>) { v.sort_by(|a, b| a.__disp().cmp(&b.__disp())); }
fn __read_file(p: &str) -> String {
    match std::fs::read_to_string(p) { Ok(s) => s, Err(e) => format!("[read_file error: {}]", e) }
}
fn __map_get_i(m: &__Map<i64>, k: &str) -> i64 {
    match m.get(k) { Some(v) => *v, None => { eprintln!("Map 中不存在键: {}", k); std::process::exit(101); } }
}
fn __map_get_s(m: &__Map<String>, k: &str) -> String {
    match m.get(k) { Some(v) => v.clone(), None => { eprintln!("Map 中不存在键: {}", k); std::process::exit(101); } }
}
fn __mget<V: Clone>(m: &__Map<V>, k: &str) -> V {
    match m.get(k) { Some(v) => v.clone(), None => { eprintln!("Map 中不存在键: {}", k); std::process::exit(101); } }
}
fn __bytes_to_string(bytes: &Vec<i64>) -> String {
    let mut r = String::new();
    for b in bytes { r.push(*b as u8 as char); }
    r
}

// ===== UI 运行时 (SD-16 双模) =====
// 编译产物 = 真窗口(Win32 原生控件); AINE_UI_HEADLESS=1 = 无头(仅建模型, 不进消息循环)。
// 解释执行(aine run)恒为无头语义, 与此处无头分支一致。
#[repr(C)]
struct __MsgW { hwnd: isize, message: u32, wparam: usize, lparam: isize, time: u32, ptx: i32, pty: i32 }
#[repr(C)]
struct __WndClassW { style: u32, proc_: usize, cls_extra: i32, wnd_extra: i32, inst: isize, icon: isize, cursor: isize, brush: isize, menu: *const u16, class: *const u16, icon_sm: isize }
#[repr(C)]
struct __RectW { l: i32, t: i32, r: i32, b: i32 }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(wc: *const __WndClassW) -> u16;
    fn CreateWindowExW(ex: u32, cls: *const u16, text: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, inst: isize, param: isize) -> isize;
    fn ShowWindow(h: isize, cmd: i32) -> i32;
    fn GetMessageW(msg: *mut __MsgW, h: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const __MsgW) -> i32;
    fn DispatchMessageW(msg: *const __MsgW) -> isize;
    fn SendMessageW(h: isize, m: u32, w: usize, l: isize) -> isize;
    fn GetWindowTextW(h: isize, buf: *mut u16, max: i32) -> i32;
    fn SetWindowTextW(h: isize, text: *const u16) -> i32;
    fn PostQuitMessage(code: i32);
    fn DefWindowProcW(h: isize, m: u32, w: usize, l: isize) -> isize;
    fn GetClientRect(h: isize, r: *mut __RectW) -> i32;
    fn DestroyWindow(h: isize) -> i32;
    fn PostMessageW(h: isize, m: u32, w: usize, l: isize) -> i32;
    fn GetWindowLongPtrW(h: isize, idx: i32) -> isize;
    fn SetWindowLongPtrW(h: isize, idx: i32, v: isize) -> isize;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(i: i32) -> isize;
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strikeout: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32, pitch: u32, face: *const u16) -> isize;
}

fn __wstr(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

const __UIK_WINDOW: u8 = 0;
const __UIK_TEXT: u8 = 1;
const __UIK_INPUT: u8 = 2;
const __UIK_BUTTON: u8 = 3;
const __UIK_LIST: u8 = 4;

struct __UiWidget { kind: u8, hwnd: isize, cb: String, items: Vec<String>, sel: i32, y: i32, cw: i32, text: String,
    cb_fn: usize, cap: Option<Box<dyn std::any::Any + Send>>, comp: String, bind_field: String }
static __UI_WS: std::sync::OnceLock<std::sync::Mutex<Vec<__UiWidget>>> = std::sync::OnceLock::new();
fn __ui_ws() -> std::sync::MutexGuard<'static, Vec<__UiWidget>> {
    __UI_WS.get_or_init(|| std::sync::Mutex::new(Vec::new())).lock().unwrap()
}
static __UI_CBS: std::sync::OnceLock<std::sync::Mutex<Vec<(String, usize)>>> = std::sync::OnceLock::new();
fn __ui_cbs() -> std::sync::MutexGuard<'static, Vec<(String, usize)>> {
    __UI_CBS.get_or_init(|| std::sync::Mutex::new(Vec::new())).lock().unwrap()
}
static __UI_HEADLESS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn __ui_headless() -> bool {
    *__UI_HEADLESS.get_or_init(|| std::env::var("AINE_UI_HEADLESS").map(|v| v != "0").unwrap_or(false))
}

// ---- SD-16b: 项级组件运行时(状态/重渲染/bind 同步/捕获/行布局) ----
static __UI_ROOT_HWND: std::sync::OnceLock<std::sync::Mutex<isize>> = std::sync::OnceLock::new();
static __UI_ROOT_WIN: std::sync::OnceLock<std::sync::Mutex<isize>> = std::sync::OnceLock::new();
fn __ui_root_hwnd() -> isize { *__UI_ROOT_HWND.get_or_init(|| std::sync::Mutex::new(0)).lock().unwrap() }
fn __ui_set_root(h: i64) {
    // 双记: 句柄(注册表 1-based, 布局/取值空间) + Win32 hwnd(消息投递空间)
    *__UI_ROOT_HWND.get_or_init(|| std::sync::Mutex::new(0)).lock().unwrap() = h as isize;
    let win = { let ws = __ui_ws(); ws.get((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)).map(|w| w.hwnd).unwrap_or(0) };
    *__UI_ROOT_WIN.get_or_init(|| std::sync::Mutex::new(0)).lock().unwrap() = win;
}
static __UI_RENDER_FN: std::sync::OnceLock<std::sync::Mutex<usize>> = std::sync::OnceLock::new();
static __UI_BINDVALS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<(String, String), String>>> = std::sync::OnceLock::new();
static __UI_ROWCTX: std::sync::OnceLock<std::sync::Mutex<Option<(isize, i32, i32, i32)>>> = std::sync::OnceLock::new(); // (parent, x, y, max_h)
static __UI_FONTS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<i32, isize>>> = std::sync::OnceLock::new();

fn __ui_root() -> i64 { __ui_root_hwnd() as i64 }
fn __ui_set_render(f: extern "C" fn()) { *__UI_RENDER_FN.get_or_init(|| std::sync::Mutex::new(0)).lock().unwrap() = f as usize; }

fn __ui_bind(h: i64, comp: &str, field: &str) {
    let mut ws = __ui_ws();
    if let Some(wd) = ws.get_mut((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        wd.comp = comp.to_string();
        wd.bind_field = field.to_string();
    }
}
fn __ui_set_cb(h: i64, f: usize, cap: Option<Box<dyn std::any::Any + Send>>) {
    let mut ws = __ui_ws();
    if let Some(wd) = ws.get_mut((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        wd.cb_fn = f;
        wd.cap = cap;
    }
}
fn __ui_bindvals_drain(comp: &str) -> Vec<(String, String)> {
    let mut m = __UI_BINDVALS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
    let keys: Vec<(String, String)> = m.keys().filter(|(c, _)| c == comp).cloned().collect();
    keys.into_iter().map(|(c, f)| { let v = m.remove(&(c.clone(), f.clone())).unwrap_or_default(); (f, v) }).collect()
}
fn __ui_set_font_h(h: i64, px: i64) {
    if __ui_headless() { return; }
    let ws = __ui_ws();
    let hwnd = match ws.get((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) { Some(w) => w.hwnd, None => return };
    drop(ws);
    if hwnd == 0 { return; }
    let mut fonts = __UI_FONTS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
    let f = *fonts.entry(px as i32).or_insert_with(|| unsafe {
        CreateFontW(-px as i32, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, __wstr("Segoe UI\0").as_ptr())
    });
    drop(fonts);
    unsafe { SendMessageW(hwnd, 0x0030, f as usize, 1); } // WM_SETFONT
}
// 行布局: begin 记录 (parent, x, y); 子控件按类定宽横排; end 把父窗口 y 推进到行底
fn __ui_row_begin(parent: i64) {
    let py = { let ws = __ui_ws(); ws.get((parent.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)).map(|w| w.y).unwrap_or(8) };
    *__UI_ROWCTX.get_or_init(|| std::sync::Mutex::new(None)).lock().unwrap() = Some((parent as isize, 16, py, 0));
}
fn __ui_row_end() {
    let row = __UI_ROWCTX.get_or_init(|| std::sync::Mutex::new(None)).lock().unwrap().take();
    if let Some((parent, _x, y, max_h)) = row {
        let mut ws = __ui_ws();
        if let Some(p) = ws.get_mut((parent.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
            p.y = y + max_h + 8;
        }
    }
}

fn __ui_rebuild() {
    // 毁掉根窗口全部子控件(index >= 1), 截断注册表(连带释放捕获 Box), 重跑渲染 thunk
    let root = __ui_root_hwnd();
    let mut ws = __ui_ws();
    let stale: Vec<isize> = ws.iter().skip(1).map(|w| w.hwnd).collect();
    ws.truncate(1);
    drop(ws);
    if !__ui_headless() {
        for h in stale { if h != 0 { unsafe { DestroyWindow(h); } } }
    }
    let f = *__UI_RENDER_FN.get_or_init(|| std::sync::Mutex::new(0)).lock().unwrap();
    if f != 0 {
        let f: extern "C" fn() = unsafe { std::mem::transmute(f) };
        f();
    }
    let _ = root;
}

extern "system" fn __ui_wndproc(h: isize, m: u32, w: usize, l: isize) -> isize {
    const WM_DESTROY: u32 = 0x0002;
    const WM_COMMAND: u32 = 0x0111;
    const WM_USER_REBUILD: u32 = 0x0400 + 7;
    if m == WM_DESTROY { unsafe { PostQuitMessage(0); } return 0; }
    if m == WM_USER_REBUILD { __ui_rebuild(); return 0; }
    if m == WM_COMMAND && (w >> 16) == 0 {
        // bind 同步: 所有已登记 bind 的 EDIT 文本 → bindvals(回调体序言 drain 到状态)
        {
            let mut ws = __ui_ws();
            let mut binds: Vec<(isize, String, String)> = Vec::new();
            for wd in ws.iter() {
                if wd.kind == __UIK_INPUT && wd.hwnd != 0 && !wd.bind_field.is_empty() {
                    binds.push((wd.hwnd, wd.comp.clone(), wd.bind_field.clone()));
                }
            }
            drop(ws);
            let mut m2 = __UI_BINDVALS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
            for (bh, comp, field) in binds {
                let mut buf = [0u16; 1024];
                let n = unsafe { GetWindowTextW(bh, buf.as_mut_ptr(), 1024) };
                m2.insert((comp, field), String::from_utf16_lossy(&buf[..n.max(0) as usize]));
            }
        }
        // 派发: 先 M7-R2 hwnd->cb_fn(带捕获), 再 M7-R1 名称注册表(锁先释放防重入)
        let disp = {
            let mut widgets = __ui_ws();
            widgets.iter_mut().find(|wd| wd.kind == __UIK_BUTTON && wd.hwnd == l).map(|wd| (wd.cb_fn, wd.cb.clone(), wd.cap.take()))
        };
        if let Some((faddr, name, cap)) = disp {
            if faddr != 0 {
                let raw = cap.map(|b| Box::into_raw(b) as *mut u8 as usize).unwrap_or(0);
                let f: extern "C" fn(usize) = unsafe { std::mem::transmute(faddr) };
                f(raw);
            } else if !name.is_empty() {
                let fa = __ui_cbs().iter().find(|(n, _)| *n == name).map(|(_, a)| *a);
                if let Some(a) = fa {
                    let f: extern "C" fn() = unsafe { std::mem::transmute(a) };
                    f();
                }
            }
        }
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}

fn __ui_window_new(title: &str, w: i64, h: i64) -> i64 {
    let headless = __ui_headless();
    let mut hwnd: isize = 0;
    let mut cw: i32 = 0;
    if !headless {
        unsafe {
            static REG: std::sync::OnceLock<()> = std::sync::OnceLock::new();
            if REG.get().is_none() {
                let cls = __wstr("aine_window");
                let wc = __WndClassW {
                    style: 0, proc_: __ui_wndproc as usize, cls_extra: 0, wnd_extra: 0,
                    inst: 0, icon: 0, cursor: 0, brush: 5, menu: std::ptr::null(),
                    class: cls.as_ptr(), icon_sm: 0,
                };
                RegisterClassW(&wc);
                REG.set(()).ok();
            }
            let t = __wstr(title);
            // x/y = CW_USEDEFAULT(i32::MIN); WS_OVERLAPPEDWINDOW|WS_VISIBLE
            hwnd = CreateWindowExW(0, __wstr("aine_window").as_ptr(), t.as_ptr(),
                0x00CF0000u32 | 0x10000000u32, (-2147483648i32), 0, w as i32, h as i32,
                0, 0, 0, 0);
            let mut r = __RectW { l: 0, t: 0, r: 0, b: 0 };
            GetClientRect(hwnd, &mut r);
            cw = r.r - r.l;
            ShowWindow(hwnd, 5);
        }
    }
    let mut ws = __ui_ws();
    ws.push(__UiWidget { kind: __UIK_WINDOW, hwnd, cb: String::new(), items: Vec::new(), sel: -1, y: 8, cw, text: title.to_string(),
        cb_fn: 0, cap: None, comp: String::new(), bind_field: String::new() });
    ws.len() as i64
}

// 行内控件默认宽(按类): 行布局时 x 游标推进用
fn __ui_row_width(kind: u8) -> i32 {
    match kind { __UIK_TEXT => 200, __UIK_INPUT => 180, __UIK_BUTTON => 120, _ => 240 }
}

fn __ui_add_child(kind: u8, parent: i64, cb: String, h: i32) -> i64 {
    let mut ws = __ui_ws();
    let pidx = (parent.max(1) as usize).checked_sub(1).unwrap_or(0);
    let (phwnd, py, pcw) = match ws.get(pidx) {
        Some(p) => (p.hwnd, p.y, p.cw),
        None => (0, 8, 0),
    };
    // 行布局模式: x 游标横排 + 类定宽; 否则纵向流(父宽铺满)
    let row = *__UI_ROWCTX.get_or_init(|| std::sync::Mutex::new(None)).lock().unwrap();
    let (x, w, y) = match row {
        // 句柄空间比较: row ctx 存的 parent 是调用方传入的注册表句柄(非 Win32 hwnd)
        Some((rp, rx, ry, _mh)) if rp == parent as isize => {
            let rw = __ui_row_width(kind);
            (rx, rw, ry)
        }
        _ => (16i32, (pcw - 32).max(80), py),
    };
    let headless = __ui_headless();
    let mut hwnd: isize = 0;
    if !headless && phwnd != 0 {
        unsafe {
            let (cls, text, style): (&str, &str, u32) = match kind {
                __UIK_TEXT => ("STATIC", "", 0),
                __UIK_INPUT => ("EDIT", "", 0x00800000),          // WS_BORDER
                __UIK_BUTTON => ("BUTTON", "", 0),
                _ => ("LISTBOX", "", 0x00800000 | 0x0001),        // WS_BORDER|LBS_NOTIFY
            };
            let c = __wstr(cls);
            let t = __wstr(text);
            // WS_CHILD|WS_VISIBLE
            hwnd = CreateWindowExW(0, c.as_ptr(), t.as_ptr(), style | 0x40000000u32 | 0x10000000u32,
                x, y, w, h, phwnd, 0, 0, 0);
            // 默认 GUI 字体(否则控件回落到粗体 System 位图字体)
            SendMessageW(hwnd, 0x0030, GetStockObject(17) as usize, 1); // WM_SETFONT DEFAULT_GUI_FONT
        }
    }
    if let Some((rp, rx, ry, mh)) = row {
        if rp == parent as isize {
            *__UI_ROWCTX.get_or_init(|| std::sync::Mutex::new(None)).lock().unwrap() = Some((rp, rx + w + 8, ry, mh.max(h)));
        } else if let Some(p) = ws.get_mut(pidx) { p.y = y + h + 8; }
    } else if let Some(p) = ws.get_mut(pidx) { p.y = y + h + 8; }
    ws.push(__UiWidget { kind, hwnd, cb, items: Vec::new(), sel: -1, y: 8, cw: 0, text: String::new(),
        cb_fn: 0, cap: None, comp: String::new(), bind_field: String::new() });
    ws.len() as i64
}

fn __ui_text_new(parent: i64, text: &str) -> i64 {
    let hd = __ui_add_child(__UIK_TEXT, parent, String::new(), 26);
    let mut ws = __ui_ws();
    if let Some(wd) = ws.get_mut((hd as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        wd.text = text.to_string();
        if !__ui_headless() && wd.hwnd != 0 {
            let t = __wstr(text);
            unsafe { SetWindowTextW(wd.hwnd, t.as_ptr()); }
        }
    }
    hd
}

fn __ui_input_new(parent: i64, _placeholder: &str) -> i64 { __ui_add_child(__UIK_INPUT, parent, String::new(), 28) }
// SD-16b: TextInput(type = number) → ES_NUMBER 样式
fn __ui_input_new_ex(parent: i64, _placeholder: &str, numeric: bool) -> i64 {
    let hd = __ui_add_child(__UIK_INPUT, parent, String::new(), 28);
    if numeric && !__ui_headless() {
        // ES_NUMBER 需创建期样式 — 用 SetWindowLongPtrW 补挂 GWL_STYLE
        let ws = __ui_ws();
        if let Some(wd) = ws.get((hd as usize).checked_sub(1).unwrap_or(usize::MAX)) {
            if wd.hwnd != 0 {
                unsafe {
                    let gw = GetWindowLongPtrW(wd.hwnd, -16); // GWL_STYLE
                    SetWindowLongPtrW(wd.hwnd, -16, gw | 0x2000); // ES_NUMBER
                }
            }
        }
    }
    hd
}
fn __ui_button_new(parent: i64, label: &str, cb: &str) -> i64 {
    let hd = __ui_add_child(__UIK_BUTTON, parent, cb.to_string(), 32);
    if !__ui_headless() {
        let ws = __ui_ws();
        if let Some(wd) = ws.get((hd as usize) - 1) {
            if wd.hwnd != 0 {
                let t = __wstr(label);
                unsafe { SetWindowTextW(wd.hwnd, t.as_ptr()); }
            }
        }
    }
    hd
}
fn __ui_listbox_new(parent: i64) -> i64 { __ui_add_child(__UIK_LIST, parent, String::new(), 130) }

fn __ui_get_text(h: i64) -> String {
    let ws = __ui_ws();
    match ws.get((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        Some(wd) => {
            if !__ui_headless() && wd.hwnd != 0 {
                let mut buf = [0u16; 1024];
                let n = unsafe { GetWindowTextW(wd.hwnd, buf.as_mut_ptr(), 1024) };
                String::from_utf16_lossy(&buf[..n.max(0) as usize])
            } else {
                wd.text.clone()
            }
        }
        None => { eprintln!("[ui] 无效句柄 {}", h); String::new() }
    }
}
fn __ui_set_text(h: i64, s: &str) {
    let mut ws = __ui_ws();
    if let Some(wd) = ws.get_mut((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        wd.text = s.to_string();
        if !__ui_headless() && wd.hwnd != 0 {
            let t = __wstr(s);
            unsafe { SetWindowTextW(wd.hwnd, t.as_ptr()); }
        }
    } else {
        eprintln!("[ui] 无效句柄 {}", h);
    }
}
fn __ui_listbox_add(h: i64, s: &str) {
    let mut ws = __ui_ws();
    if let Some(wd) = ws.get_mut((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        if !__ui_headless() && wd.hwnd != 0 {
            let t = __wstr(s);
            unsafe { SendMessageW(wd.hwnd, 0x0180, 0, t.as_ptr() as isize); } // LB_ADDSTRING
        }
        wd.items.push(s.to_string());
    } else {
        eprintln!("[ui] 无效句柄 {}", h);
    }
}
fn __ui_listbox_clear(h: i64) {
    let mut ws = __ui_ws();
    if let Some(wd) = ws.get_mut((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        if !__ui_headless() && wd.hwnd != 0 {
            unsafe { SendMessageW(wd.hwnd, 0x0184, 0, 0); } // LB_RESETCONTENT
        }
        wd.items.clear();
        wd.sel = -1;
    }
}
fn __ui_listbox_selected(h: i64) -> i64 {
    let mut ws = __ui_ws();
    match ws.get_mut((h.max(1) as usize).checked_sub(1).unwrap_or(usize::MAX)) {
        Some(wd) => {
            if !__ui_headless() && wd.hwnd != 0 {
                let sel = unsafe { SendMessageW(wd.hwnd, 0x0188, 0, 0) } as i64; // LB_GETCURSEL
                wd.sel = sel as i32;
                sel
            } else {
                wd.sel as i64
            }
        }
        None => { eprintln!("[ui] 无效句柄 {}", h); -1 }
    }
}
fn __ui_on(name: &str, f: extern "C" fn()) {
    let mut cbs = __ui_cbs();
    if !cbs.iter().any(|(n, _)| n == name) {
        cbs.push((name.to_string(), f as usize));
    }
}

// ===== SD-16b: db 内建模块(JSONL 行存储, 镜像解释器 call_db_method) =====
// 路径语义与解释器 db_path() 一致: 恒 "account.db"
fn __db_init(_p: &str) -> Result<(), String> {
    match std::fs::OpenOptions::new().append(true).create(true).open("account.db") {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("db.insert: {}", e)),
    }
}
fn __db_insert(table: &str, fields_json: &str) -> Result<(), String> {
    let line = format!("{{\"__table\":\"{}\",{}}}\n", table, fields_json);
    match std::fs::OpenOptions::new().append(true).create(true).open("account.db") {
        Ok(mut f) => std::io::Write::write_all(&mut f, line.as_bytes())
            .map_err(|e| format!("db.insert: {}", e)),
        Err(e) => Err(format!("db.insert: {}", e)),
    }
}
// 行扫描: "key":value 对(值带引号去引号), 镜像解释器 db_parse_row
fn __db_parse_row(line: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let b = line.as_bytes();
    let n = b.len();
    let mut i = 0usize;
    while i < n {
        if b[i] != b'"' { i += 1; continue; }
        let ks = i + 1;
        let mut ke = ks;
        while ke < n && b[ke] != b'"' { ke += 1; }
        let key = line[ks..ke].to_string();
        i = ke + 1;
        while i < n && (b[i] == b' ' || b[i] == b':') { i += 1; }
        let (vs, ve, adv) = if i < n && b[i] == b'"' {
            let s0 = i + 1;
            let mut j = s0;
            while j < n && b[j] != b'"' { j += 1; }
            (s0, j, j + 1 - i)
        } else {
            let s0 = i;
            let mut j = i;
            while j < n && b[j] != b',' && b[j] != b'}' { j += 1; }
            (s0, j, j - i)
        };
        let val = line[vs..ve].to_string();
        out.push((key, val));
        i += adv;
        while i < n && b[i] != b',' { if b[i] == b'}' { break; } i += 1; }
        if i < n && b[i] == b',' { i += 1; }
    }
    out
}
// SQL 子集: SELECT * FROM <t> [ORDER BY <col> [DESC]] — 镜像解释器 db_parse_sql
fn __db_parse_sql(sql: &str) -> (String, Option<String>, bool) {
    let mut table = String::new();
    let mut order_col = None;
    let mut desc = false;
    let upper = sql.to_uppercase();
    if let Some(fi) = upper.find("FROM ") {
        let rest = &sql[fi + 5..];
        let mut t = String::new();
        for c in rest.chars() { if c.is_whitespace() { break; } t.push(c); }
        table = t;
    }
    if let Some(oi) = upper.find("ORDER BY ") {
        let rest = &sql[oi + 9..];
        let mut col = String::new();
        for c in rest.chars() { if c.is_whitespace() { break; } col.push(c); }
        order_col = Some(col);
        desc = upper[oi..].contains("DESC");
    }
    (table, order_col, desc)
}
fn __db_query(sql: &str) -> Result<Vec<__Map<String>>, String> {
    let (table, order_col, desc) = __db_parse_sql(sql);
    let content = std::fs::read_to_string("account.db").unwrap_or_default();
    let mut rows: Vec<Vec<(String, String)>> = Vec::new();
    for line in content.lines() {
        if line.trim().is_empty() { continue; }
        let row = __db_parse_row(line);
        let t = row.iter().find(|(k, _)| k == "__table").map(|(_, v)| v.clone()).unwrap_or_default();
        if t == table { rows.push(row); }
    }
    if let Some(col) = order_col {
        rows.sort_by(|a, b| {
            let av = a.iter().find(|(k, _)| k == &col).map(|(_, v)| v.clone()).unwrap_or_default();
            let bv = b.iter().find(|(k, _)| k == &col).map(|(_, v)| v.clone()).unwrap_or_default();
            let ord = av.cmp(&bv);
            if desc { ord.reverse() } else { ord }
        });
    }
    let mut maps = Vec::new();
    for row in rows {
        let mut m = __Map::new();
        for (k, v) in row {
            if k != "__table" { m.insert(k, v); }
        }
        maps.push(m);
    }
    Ok(maps)
}
fn __db_delete(table: &str, id: &str) -> Result<(), String> {
    let content = std::fs::read_to_string("account.db").unwrap_or_default();
    let mut kept = String::new();
    for line in content.lines() {
        if line.trim().is_empty() { continue; }
        let row = __db_parse_row(line);
        let t = row.iter().find(|(k, _)| k == "__table").map(|(_, v)| v.clone()).unwrap_or_default();
        let rid = row.iter().find(|(k, _)| k == "id").map(|(_, v)| v.clone()).unwrap_or_default();
        if !(t == table && rid == id) {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    let _ = std::fs::write("account.db", kept);
    Ok(())
}
fn __ui_rerender() {
    if __ui_headless() { return; }
    unsafe { PostMessageW(*__UI_ROOT_WIN.get_or_init(|| std::sync::Mutex::new(0)).lock().unwrap(), 0x0400 + 7, 0, 0); }
}

// ===== SD-17: http 内建模块(std::net, 零外部依赖) =====
// 镜像解释器 http_get: HTTP/1.0 连接关闭即响应尾, 状态行含 200 否则 Err
fn __http_get(url: &str) -> Result<String, String> {
    use std::io::{Read, Write};
    let rest = url.strip_prefix("http://").ok_or_else(|| "仅支持 http:// URL".to_string())?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hostport.find(':') {
        Some(i) => (&hostport[..i], hostport[i + 1..].parse::<u16>().unwrap_or(80)),
        None => (hostport, 80),
    };
    let addr = format!("{}:{}", host, port);
    let mut stream = std::net::TcpStream::connect(&addr).map_err(|e| format!("连接失败 {}: {}", addr, e))?;
    let req = format!("GET {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n", path, host);
    stream.write_all(req.as_bytes()).map_err(|e| format!("发送失败: {}", e))?;
    let mut resp = Vec::new();
    stream.read_to_end(&mut resp).map_err(|e| format!("读取失败: {}", e))?;
    let text = String::from_utf8_lossy(&resp).into_owned();
    let status = text.lines().next().unwrap_or("").to_string();
    if !status.contains("200") {
        return Err(format!("HTTP {}", status));
    }
    match text.find("\r\n\r\n") {
        Some(i) => Ok(text[i + 4..].to_string()),
        None => Ok(text),
    }
}

// ===== SD-17: go{} 真线程(detached spawn + main 退出 join) =====
// 编译产物语义: go{} = 派生线程, 语句顺序非确定(与解释器顺序执行已登记分歧);
// 捕获 = 快照(发射器预克隆元组 + move 闭包解构), 外部变量不受线程影响。
// UI 回调体内的 go{} 保持同步块(extern "C" fn 内派生不安全)。
static __GO_HANDLES: std::sync::OnceLock<std::sync::Mutex<Vec<std::thread::JoinHandle<()>>>> = std::sync::OnceLock::new();
fn __go_spawn(f: Box<dyn FnOnce() + Send>) {
    __GO_HANDLES
        .get_or_init(|| std::sync::Mutex::new(Vec::new()))
        .lock()
        .unwrap()
        .push(std::thread::spawn(move || f()));
}
fn __go_join_all() {
    let mut m = match __GO_HANDLES.get_or_init(|| std::sync::Mutex::new(Vec::new())).lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    for h in m.drain(..) {
        let _ = h.join();
    }
}
fn __ui_run() {
    if __ui_headless() { return; }
    unsafe {
        let mut msg = __MsgW { hwnd: 0, message: 0, wparam: 0, lparam: 0, time: 0, ptx: 0, pty: 0 };
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

// ---- 用户代码 ----
#[derive(Clone, PartialEq, Debug)]
struct HrL1Cond {
    kind: String,
    text: String,
}

impl Default for HrL1Cond {
    fn default() -> Self { HrL1Cond {
            kind: String::new(),
            text: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrPattern {
    name: String,
    pattern: String,
    hint: String,
}

impl Default for HrPattern {
    fn default() -> Self { HrPattern {
            name: String::new(),
            pattern: String::new(),
            hint: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrProfileFile {
    name: String,
    description: String,
    fs: String,
    recursive: bool,
    rules: Vec<HrRule>,
}

impl Default for HrProfileFile {
    fn default() -> Self { HrProfileFile {
            name: String::new(),
            description: String::new(),
            fs: String::new(),
            recursive: false,
            rules: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrSolo {
    rules: Vec<HrRule>,
    backup: Vec<bool>,
}

impl Default for HrSolo {
    fn default() -> Self { HrSolo {
            rules: Vec::new(),
            backup: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrView {
    name: String,
    statuses: Vec<String>,
    dir_prefixes: Vec<String>,
    exts: Vec<String>,
    search: String,
}

impl Default for HrView {
    fn default() -> Self { HrView {
            name: String::new(),
            statuses: Vec::new(),
            dir_prefixes: Vec::new(),
            exts: Vec::new(),
            search: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrSession {
    roots: Vec<String>,
    scan_opt: HrScanOptions,
    profile: String,
    sep: String,
    rules: Vec<HrRule>,
    entries: Vec<HrEntry>,
    rows: Vec<HrPlanRow>,
    excluded: Vec<i64>,
    overrides: __Map<__Val>,
    selected: Vec<i64>,
    journal_path: String,
    last_renamed: i64,
    last_failed: i64,
    last_skipped: i64,
    last_ok: bool,
}

impl Default for HrSession {
    fn default() -> Self { HrSession {
            roots: Vec::new(),
            scan_opt: HrScanOptions::default(),
            profile: String::new(),
            sep: String::new(),
            rules: Vec::new(),
            entries: Vec::new(),
            rows: Vec::new(),
            excluded: Vec::new(),
            overrides: __Map::new(),
            selected: Vec::new(),
            journal_path: String::new(),
            last_renamed: 0,
            last_failed: 0,
            last_skipped: 0,
            last_ok: false,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrCounts {
    total: i64,
    ok: i64,
    unchanged: i64,
    skipped: i64,
    problems: i64,
}

impl Default for HrCounts {
    fn default() -> Self { HrCounts {
            total: 0,
            ok: 0,
            unchanged: 0,
            skipped: 0,
            problems: 0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrScriptCfg {
    script_path: String,
    aine_exe: String,
    batch_size: i64,
}

impl Default for HrScriptCfg {
    fn default() -> Self { HrScriptCfg {
            script_path: String::new(),
            aine_exe: String::new(),
            batch_size: 0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrSplitName {
    stem: String,
    ext: String,
}

impl Default for HrSplitName {
    fn default() -> Self { HrSplitName {
            stem: String::new(),
            ext: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct RInst {
    op: i64,
    cp: i64,
    x: i64,
    y: i64,
    cls: Vec<i64>,
    neg: bool,
}

impl Default for RInst {
    fn default() -> Self { RInst {
            op: 0,
            cp: 0,
            x: 0,
            y: 0,
            cls: Vec::new(),
            neg: false,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct RProg {
    insts: Vec<RInst>,
    nslots: i64,
    ci: bool,
}

impl Default for RProg {
    fn default() -> Self { RProg {
            insts: Vec::new(),
            nslots: 0,
            ci: false,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct RC {
    pat: Vec<i64>,
    pos: i64,
    insts: Vec<RInst>,
    holes: Vec<i64>,
    ngroups: i64,
    ci: bool,
    failed: bool,
    err: String,
}

impl Default for RC {
    fn default() -> Self { RC {
            pat: Vec::new(),
            pos: 0,
            insts: Vec::new(),
            holes: Vec::new(),
            ngroups: 0,
            ci: false,
            failed: false,
            err: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct RMatch {
    start: i64,
    end: i64,
    caps: Vec<String>,
}

impl Default for RMatch {
    fn default() -> Self { RMatch {
            start: 0,
            end: 0,
            caps: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct RThread {
    pc: i64,
    caps: Vec<i64>,
}

impl Default for RThread {
    fn default() -> Self { RThread {
            pc: 0,
            caps: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct RAdd {
    list: Vec<RThread>,
    visited: Vec<i64>,
    budget: i64,
}

impl Default for RAdd {
    fn default() -> Self { RAdd {
            list: Vec::new(),
            visited: Vec::new(),
            budget: 0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrFs {
    name: String,
    case_insensitive: bool,
    illegal: String,
    reserved: Vec<String>,
    name_max: i64,
    len_unit: i64,
    path_max: i64,
}

impl Default for HrFs {
    fn default() -> Self { HrFs {
            name: String::new(),
            case_insensitive: false,
            illegal: String::new(),
            reserved: Vec::new(),
            name_max: 0,
            len_unit: 0,
            path_max: 0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrNameCheck {
    bad_cp: i64,
    reserved: String,
    name_len: i64,
    path_len: i64,
}

impl Default for HrNameCheck {
    fn default() -> Self { HrNameCheck {
            bad_cp: 0,
            reserved: String::new(),
            name_len: 0,
            path_len: 0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrSpan {
    op: i64,
    text: String,
}

impl Default for HrSpan {
    fn default() -> Self { HrSpan {
            op: 0,
            text: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrScanOptions {
    recursive: bool,
    max_depth: i64,
    include_files: bool,
    include_dirs: bool,
    include_hidden: bool,
}

impl Default for HrScanOptions {
    fn default() -> Self { HrScanOptions {
            recursive: false,
            max_depth: 0,
            include_files: false,
            include_dirs: false,
            include_hidden: false,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrEntry {
    path: String,
    dir: String,
    name: String,
    stem: String,
    ext: String,
    is_dir: bool,
    size: i64,
    mtime: i64,
}

impl Default for HrEntry {
    fn default() -> Self { HrEntry {
            path: String::new(),
            dir: String::new(),
            name: String::new(),
            stem: String::new(),
            ext: String::new(),
            is_dir: false,
            size: 0,
            mtime: 0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrRule {
    id: String,
    kind: String,
    enabled: bool,
    scope_stem: bool,
    scope_ext: bool,
    protect: Vec<String>,
    body: __Map<__Val>,
}

impl Default for HrRule {
    fn default() -> Self { HrRule {
            id: String::new(),
            kind: String::new(),
            enabled: false,
            scope_stem: false,
            scope_ext: false,
            protect: Vec::new(),
            body: __Map::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrCtx {
    index: i64,
    folder_index: i64,
    dir: String,
    sep: String,
    fs: HrFs,
}

impl Default for HrCtx {
    fn default() -> Self { HrCtx {
            index: 0,
            folder_index: 0,
            dir: String::new(),
            sep: String::new(),
            fs: HrFs::default(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrCsvMap {
    keys: Vec<String>,
    values: Vec<String>,
}

impl Default for HrCsvMap {
    fn default() -> Self { HrCsvMap {
            keys: Vec::new(),
            values: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrPlanName {
    name: String,
    to_dir: String,
    err: String,
    err_rule: String,
}

impl Default for HrPlanName {
    fn default() -> Self { HrPlanName {
            name: String::new(),
            to_dir: String::new(),
            err: String::new(),
            err_rule: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrPlanRow {
    index: i64,
    entry_path: String,
    entry_dir: String,
    from_name: String,
    to_name: String,
    override_to: String,
    to_dir: String,
    status: String,
    detail: String,
    two_phase: bool,
    moved: bool,
    included: bool,
    size: i64,
    mtime: i64,
    diff: Vec<HrSpan>,
}

impl Default for HrPlanRow {
    fn default() -> Self { HrPlanRow {
            index: 0,
            entry_path: String::new(),
            entry_dir: String::new(),
            from_name: String::new(),
            to_name: String::new(),
            override_to: String::new(),
            to_dir: String::new(),
            status: String::new(),
            detail: String::new(),
            two_phase: false,
            moved: false,
            included: false,
            size: 0,
            mtime: 0,
            diff: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrJournalRow {
    from_path: String,
    to_path: String,
    two_phase: bool,
    size: i64,
    mtime: i64,
    status: String,
}

impl Default for HrJournalRow {
    fn default() -> Self { HrJournalRow {
            from_path: String::new(),
            to_path: String::new(),
            two_phase: false,
            size: 0,
            mtime: 0,
            status: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrJournal {
    id: String,
    created: i64,
    path: String,
    rows: Vec<HrJournalRow>,
}

impl Default for HrJournal {
    fn default() -> Self { HrJournal {
            id: String::new(),
            created: 0,
            path: String::new(),
            rows: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrExecStats {
    renamed: i64,
    failed: i64,
    skipped: i64,
    two_phase: i64,
    log: String,
}

impl Default for HrExecStats {
    fn default() -> Self { HrExecStats {
            renamed: 0,
            failed: 0,
            skipped: 0,
            two_phase: 0,
            log: String::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct HrExecOutcome {
    stats: HrExecStats,
    journal: HrJournal,
}

impl Default for HrExecOutcome {
    fn default() -> Self { HrExecOutcome {
            stats: HrExecStats::default(),
            journal: HrJournal::default(),
        }
    }
}

impl __Disp for HrCounts {
    fn __disp(&self) -> String {
        "HrCounts { ".to_string() + &(vec!["total".to_string() + ": " + &self.total.__disp(), "ok".to_string() + ": " + &self.ok.__disp(), "unchanged".to_string() + ": " + &self.unchanged.__disp(), "skipped".to_string() + ": " + &self.skipped.__disp(), "problems".to_string() + ": " + &self.problems.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrCsvMap {
    fn __disp(&self) -> String {
        "HrCsvMap { ".to_string() + &(vec!["keys".to_string() + ": " + &self.keys.__disp(), "values".to_string() + ": " + &self.values.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrCtx {
    fn __disp(&self) -> String {
        "HrCtx { ".to_string() + &(vec!["index".to_string() + ": " + &self.index.__disp(), "folder_index".to_string() + ": " + &self.folder_index.__disp(), "dir".to_string() + ": " + &self.dir.__disp(), "sep".to_string() + ": " + &self.sep.__disp(), "fs".to_string() + ": " + &self.fs.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrEntry {
    fn __disp(&self) -> String {
        "HrEntry { ".to_string() + &(vec!["path".to_string() + ": " + &self.path.__disp(), "dir".to_string() + ": " + &self.dir.__disp(), "name".to_string() + ": " + &self.name.__disp(), "stem".to_string() + ": " + &self.stem.__disp(), "ext".to_string() + ": " + &self.ext.__disp(), "is_dir".to_string() + ": " + &self.is_dir.__disp(), "size".to_string() + ": " + &self.size.__disp(), "mtime".to_string() + ": " + &self.mtime.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrExecOutcome {
    fn __disp(&self) -> String {
        "HrExecOutcome { ".to_string() + &(vec!["stats".to_string() + ": " + &self.stats.__disp(), "journal".to_string() + ": " + &self.journal.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrExecStats {
    fn __disp(&self) -> String {
        "HrExecStats { ".to_string() + &(vec!["renamed".to_string() + ": " + &self.renamed.__disp(), "failed".to_string() + ": " + &self.failed.__disp(), "skipped".to_string() + ": " + &self.skipped.__disp(), "two_phase".to_string() + ": " + &self.two_phase.__disp(), "log".to_string() + ": " + &self.log.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrFs {
    fn __disp(&self) -> String {
        "HrFs { ".to_string() + &(vec!["name".to_string() + ": " + &self.name.__disp(), "case_insensitive".to_string() + ": " + &self.case_insensitive.__disp(), "illegal".to_string() + ": " + &self.illegal.__disp(), "reserved".to_string() + ": " + &self.reserved.__disp(), "name_max".to_string() + ": " + &self.name_max.__disp(), "len_unit".to_string() + ": " + &self.len_unit.__disp(), "path_max".to_string() + ": " + &self.path_max.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrJournal {
    fn __disp(&self) -> String {
        "HrJournal { ".to_string() + &(vec!["id".to_string() + ": " + &self.id.__disp(), "created".to_string() + ": " + &self.created.__disp(), "path".to_string() + ": " + &self.path.__disp(), "rows".to_string() + ": " + &self.rows.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrJournalRow {
    fn __disp(&self) -> String {
        "HrJournalRow { ".to_string() + &(vec!["from_path".to_string() + ": " + &self.from_path.__disp(), "to_path".to_string() + ": " + &self.to_path.__disp(), "two_phase".to_string() + ": " + &self.two_phase.__disp(), "size".to_string() + ": " + &self.size.__disp(), "mtime".to_string() + ": " + &self.mtime.__disp(), "status".to_string() + ": " + &self.status.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrL1Cond {
    fn __disp(&self) -> String {
        "HrL1Cond { ".to_string() + &(vec!["kind".to_string() + ": " + &self.kind.__disp(), "text".to_string() + ": " + &self.text.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrNameCheck {
    fn __disp(&self) -> String {
        "HrNameCheck { ".to_string() + &(vec!["bad_cp".to_string() + ": " + &self.bad_cp.__disp(), "reserved".to_string() + ": " + &self.reserved.__disp(), "name_len".to_string() + ": " + &self.name_len.__disp(), "path_len".to_string() + ": " + &self.path_len.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrPattern {
    fn __disp(&self) -> String {
        "HrPattern { ".to_string() + &(vec!["name".to_string() + ": " + &self.name.__disp(), "pattern".to_string() + ": " + &self.pattern.__disp(), "hint".to_string() + ": " + &self.hint.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrPlanName {
    fn __disp(&self) -> String {
        "HrPlanName { ".to_string() + &(vec!["name".to_string() + ": " + &self.name.__disp(), "to_dir".to_string() + ": " + &self.to_dir.__disp(), "err".to_string() + ": " + &self.err.__disp(), "err_rule".to_string() + ": " + &self.err_rule.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrPlanRow {
    fn __disp(&self) -> String {
        "HrPlanRow { ".to_string() + &(vec!["index".to_string() + ": " + &self.index.__disp(), "entry_path".to_string() + ": " + &self.entry_path.__disp(), "entry_dir".to_string() + ": " + &self.entry_dir.__disp(), "from_name".to_string() + ": " + &self.from_name.__disp(), "to_name".to_string() + ": " + &self.to_name.__disp(), "override_to".to_string() + ": " + &self.override_to.__disp(), "to_dir".to_string() + ": " + &self.to_dir.__disp(), "status".to_string() + ": " + &self.status.__disp(), "detail".to_string() + ": " + &self.detail.__disp(), "two_phase".to_string() + ": " + &self.two_phase.__disp(), "moved".to_string() + ": " + &self.moved.__disp(), "included".to_string() + ": " + &self.included.__disp(), "size".to_string() + ": " + &self.size.__disp(), "mtime".to_string() + ": " + &self.mtime.__disp(), "diff".to_string() + ": " + &self.diff.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrScanOptions {
    fn __disp(&self) -> String {
        "HrScanOptions { ".to_string() + &(vec!["recursive".to_string() + ": " + &self.recursive.__disp(), "max_depth".to_string() + ": " + &self.max_depth.__disp(), "include_files".to_string() + ": " + &self.include_files.__disp(), "include_dirs".to_string() + ": " + &self.include_dirs.__disp(), "include_hidden".to_string() + ": " + &self.include_hidden.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrScriptCfg {
    fn __disp(&self) -> String {
        "HrScriptCfg { ".to_string() + &(vec!["script_path".to_string() + ": " + &self.script_path.__disp(), "aine_exe".to_string() + ": " + &self.aine_exe.__disp(), "batch_size".to_string() + ": " + &self.batch_size.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrSpan {
    fn __disp(&self) -> String {
        "HrSpan { ".to_string() + &(vec!["op".to_string() + ": " + &self.op.__disp(), "text".to_string() + ": " + &self.text.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrSplitName {
    fn __disp(&self) -> String {
        "HrSplitName { ".to_string() + &(vec!["stem".to_string() + ": " + &self.stem.__disp(), "ext".to_string() + ": " + &self.ext.__disp()]).join(", ") + " }"
    }
}

impl __Disp for HrView {
    fn __disp(&self) -> String {
        "HrView { ".to_string() + &(vec!["name".to_string() + ": " + &self.name.__disp(), "statuses".to_string() + ": " + &self.statuses.__disp(), "dir_prefixes".to_string() + ": " + &self.dir_prefixes.__disp(), "exts".to_string() + ": " + &self.exts.__disp(), "search".to_string() + ": " + &self.search.__disp()]).join(", ") + " }"
    }
}

impl __Disp for RAdd {
    fn __disp(&self) -> String {
        "RAdd { ".to_string() + &(vec!["list".to_string() + ": " + &self.list.__disp(), "visited".to_string() + ": " + &self.visited.__disp(), "budget".to_string() + ": " + &self.budget.__disp()]).join(", ") + " }"
    }
}

impl __Disp for RC {
    fn __disp(&self) -> String {
        "RC { ".to_string() + &(vec!["pat".to_string() + ": " + &self.pat.__disp(), "pos".to_string() + ": " + &self.pos.__disp(), "insts".to_string() + ": " + &self.insts.__disp(), "holes".to_string() + ": " + &self.holes.__disp(), "ngroups".to_string() + ": " + &self.ngroups.__disp(), "ci".to_string() + ": " + &self.ci.__disp(), "failed".to_string() + ": " + &self.failed.__disp(), "err".to_string() + ": " + &self.err.__disp()]).join(", ") + " }"
    }
}

impl __Disp for RInst {
    fn __disp(&self) -> String {
        "RInst { ".to_string() + &(vec!["op".to_string() + ": " + &self.op.__disp(), "cp".to_string() + ": " + &self.cp.__disp(), "x".to_string() + ": " + &self.x.__disp(), "y".to_string() + ": " + &self.y.__disp(), "cls".to_string() + ": " + &self.cls.__disp(), "neg".to_string() + ": " + &self.neg.__disp()]).join(", ") + " }"
    }
}

impl __Disp for RMatch {
    fn __disp(&self) -> String {
        "RMatch { ".to_string() + &(vec!["start".to_string() + ": " + &self.start.__disp(), "end".to_string() + ": " + &self.end.__disp(), "caps".to_string() + ": " + &self.caps.__disp()]).join(", ") + " }"
    }
}

impl __Disp for RProg {
    fn __disp(&self) -> String {
        "RProg { ".to_string() + &(vec!["insts".to_string() + ": " + &self.insts.__disp(), "nslots".to_string() + ": " + &self.nslots.__disp(), "ci".to_string() + ": " + &self.ci.__disp()]).join(", ") + " }"
    }
}

impl __Disp for RThread {
    fn __disp(&self) -> String {
        "RThread { ".to_string() + &(vec!["pc".to_string() + ": " + &self.pc.__disp(), "caps".to_string() + ": " + &self.caps.__disp()]).join(", ") + " }"
    }
}

fn hr_l1_compile_cond(mut c: HrL1Cond) -> Result<String, String> {
    if c.kind.clone() == "prefix".to_string() {
    return Ok(__strcat(&"^".to_string(), &hr_escape_re(c.text.clone())))
}
;
    if c.kind.clone() == "suffix".to_string() {
    return Ok(__strcat(&hr_escape_re(c.text.clone()), &"$".to_string()))
}
;
    if c.kind.clone() == "contains".to_string() {
    return Ok(hr_escape_re(c.text.clone()))
}
;
    if c.kind.clone() == "not_contains".to_string() {
    return Ok("".to_string())
}
;
    if c.kind.clone() == "digits_head".to_string() {
    return Ok("^\\d+".to_string())
}
;
    if c.kind.clone() == "digits_tail".to_string() {
    return Ok("\\d+$".to_string())
}
;
    if c.kind.clone() == "spaces_run".to_string() {
    return Ok(" {2,}".to_string())
}
;
    return Err(__strcat(&"未知条件类型: ".to_string(), &c.kind.clone()))
}

fn hr_l1_compile(mut conds: Vec<HrL1Cond>) -> Result<String, String> {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < ((conds).len() as i64) {
    let c = hr_l1_compile_cond(conds[(i) as usize].clone());
    match (c).clone() { Ok(p) => {  if __len_s(&p) == 0i64 {
    i = __add(i, 1i64);
    continue;
}
;
out.push_str(&p);; }, Err(e) => {  return Err(e.clone()) }, };
    i = __add(i, 1i64);
}
    out = hr_replace_all(out.clone(), "^^".to_string(), "^".to_string());
    out = hr_replace_all(out.clone(), "$$".to_string(), "$".to_string());
    if __len_s(&out) == 0i64 {
    return Err("无有效条件".to_string())
}
;
    return Ok(out.clone())
}

fn hr_l1_not_contains_ok(mut s: String, mut text: String) -> bool {
    return !(s.contains(&text))
}

fn hr_regex_library() -> Vec<HrPattern> {
    let mut lib: Vec<HrPattern> = Vec::new();
    lib.push(HrPattern { name: "去掉前缀 IMG_".to_string(), pattern: "^IMG_".to_string(), hint: "配合替换为空即删除前缀".to_string(), });
    lib.push(HrPattern { name: "去掉后缀（备份）".to_string(), pattern: "(_bak|\\\\.bak)$".to_string(), hint: "删除 _bak/.bak 后缀".to_string(), });
    lib.push(HrPattern { name: "括号内容".to_string(), pattern: "\\\\([^\\\\)]*\\\\)".to_string(), hint: "匹配 (…) 全角或半角括号内容改写为半角组".to_string(), });
    lib.push(HrPattern { name: "连串空格".to_string(), pattern: " {2,}".to_string(), hint: "配合替换为单空格".to_string(), });
    lib.push(HrPattern { name: "序号 IMG_123".to_string(), pattern: "^IMG_\\\\d+$".to_string(), hint: "相机原始命名".to_string(), });
    lib.push(HrPattern { name: "日期前缀 20240101".to_string(), pattern: "^\\\\d{8}".to_string(), hint: "yyyyMMdd 形式的日期前缀".to_string(), });
    lib.push(HrPattern { name: "时间戳 20240101_0930".to_string(), pattern: "^\\\\d{8}_\\\\d{4}".to_string(), hint: "日期_时间 形式".to_string(), });
    lib.push(HrPattern { name: "剧集 S01E02".to_string(), pattern: "^S\\\\d{2}E\\\\d{2}".to_string(), hint: "美剧标准命名".to_string(), });
    lib.push(HrPattern { name: "结尾副本 (2)".to_string(), pattern: "\\\\\\((\\\\d+)\\\\)\\\\.[a-z0-9]+$".to_string(), hint: "浏览器重复下载命名".to_string(), });
    lib.push(HrPattern { name: "全大写文件名".to_string(), pattern: "^[A-Z0-9_]+$".to_string(), hint: "识别全大写命名".to_string(), });
    return lib.clone().clone().clone()
}

fn hr_id3_trim(mut s: String) -> String {
    let mut out = s.clone().clone();
    while __len_s(&out) > 0i64 && __substr(&out, __sub(__len_s(&out), 1i64), __len_s(&out)) == " ".to_string() {
    out = __substr(&out, 0i64, __sub(__len_s(&out), 1i64)).clone();
}
    while __len_s(&out) > 0i64 && __substr(&out, __sub(__len_s(&out), 1i64), __len_s(&out)) == " ".to_string() {
    out = __substr(&out, 0i64, __sub(__len_s(&out), 1i64)).clone();
}
    while __len_s(&out) > 0i64 && __substr(&out, 0i64, 1i64) == " ".to_string() {
    out = __substr(&out, 1i64, __len_s(&out)).clone();
}
    while __len_s(&out) > 0i64 && __substr(&out, 0i64, 1i64) == " ".to_string() {
    out = __substr(&out, 1i64, __len_s(&out)).clone();
}
    return out.clone().clone()
}

fn hr_id3_v1_field(mut path: String, mut off: i64, mut len: i64) -> Option<String> {
    let size = __file_size(&path);
    if size < 128i64 {
    return None.clone()
}
;
    let mut all = __read_bytes(&path);
    let start = __sub(((all).len() as i64), 128i64);
    if !((all[(start) as usize].clone() == 84i64 && all[(__add(start, 1i64)) as usize].clone() == 65i64 && all[(__add(start, 2i64)) as usize].clone() == 71i64)) {
    return None.clone()
}
;
    return Some(hr_id3_trim(hr_b_ascii(all.clone().clone(), __add(start, off), len.clone())))
}

fn hr_id3_synchsafe(mut b: Vec<i64>, mut off: i64) -> i64 {
    return __add(__add(__add(__mul((__rem(b[(off) as usize].clone(), 128i64)), 2097152i64), __mul((__rem(b[(__add(off, 1i64)) as usize].clone(), 128i64)), 16384i64)), __mul((__rem(b[(__add(off, 2i64)) as usize].clone(), 128i64)), 128i64)), (__rem(b[(__add(off, 3i64)) as usize].clone(), 128i64)))
}

fn hr_id3_text_payload(mut b: Vec<i64>, mut off: i64, mut len: i64) -> String {
    if len <= 1i64 || __add(off, len) > ((b).len() as i64) {
    return "".to_string()
}
;
    let enc = b[(off) as usize].clone().clone();
    if enc == 0i64 || enc == 3i64 {
    return hr_b_ascii(b.clone().clone(), __add(off, 1i64), __sub(len, 1i64))
}
;
    return "".to_string()
}

fn hr_id3_v2_find(mut b: Vec<i64>, mut frame_id: String) -> Option<String> {
    if ((b).len() as i64) < 10i64 {
    return None.clone()
}
;
    if !((b[(0i64) as usize].clone() == 73i64 && b[(1i64) as usize].clone() == 68i64 && b[(2i64) as usize].clone() == 51i64)) {
    return None.clone()
}
;
    let total = hr_id3_synchsafe(b.clone().clone(), 6i64);
    let mut pos = 10i64;
    let end = __add(10i64, total);
    let mut guard = 0i64;
    while __add(pos, 10i64) <= end && guard < 10000i64 {
    guard = __add(guard, 1i64);
    if b[(pos) as usize].clone() == 0i64 {
    break;
}
;
    let fid = hr_b_ascii(b.clone().clone(), pos.clone(), 4i64);
    let mut fsize = 0i64;
    if b[(3i64) as usize].clone() == 4i64 {
    fsize = hr_id3_synchsafe(b.clone().clone(), __add(pos, 4i64));
} else {
    fsize = __add(__add(__add(__mul(b[(__add(pos, 4i64)) as usize].clone(), 16777216i64), __mul(b[(__add(pos, 5i64)) as usize].clone(), 65536i64)), __mul(b[(__add(pos, 6i64)) as usize].clone(), 256i64)), b[(__add(pos, 7i64)) as usize].clone());
}
;
    if fsize <= 0i64 || __add(__add(pos, 10i64), fsize) > ((b).len() as i64) {
    break;
}
;
    let mut want = false;
    if fid == frame_id {
    want = true;
}
;
    if want {
    let txt = hr_id3_text_payload(b.clone().clone(), __add(pos, 10i64), fsize.clone());
    let t = hr_id3_trim(txt.clone());
    if __len_s(&t) > 0i64 {
    return Some(t.clone())
}
;
    return None.clone()
}
;
    pos = __add(__add(pos, 10i64), fsize);
}
    return None.clone()
}

fn hr_id3_v2_key(mut key: String) -> String {
    if key == "title".to_string() {
    return "TIT2".to_string()
}
;
    if key == "artist".to_string() {
    return "TPE1".to_string()
}
;
    if key == "album".to_string() {
    return "TALB".to_string()
}
;
    if key == "track".to_string() {
    return "TRCK".to_string()
}
;
    if key == "year".to_string() {
    return "TDRC".to_string()
}
;
    return "".to_string()
}

fn hr_id3_v1_key(mut key: String) -> i64 {
    if key == "title".to_string() {
    return 3i64
}
;
    if key == "artist".to_string() {
    return 33i64
}
;
    if key == "album".to_string() {
    return 63i64
}
;
    if key == "year".to_string() {
    return 93i64
}
;
    if key == "track".to_string() {
    return 126i64
}
;
    return __neg(1i64)
}

fn hr_id3_get(mut path: String, mut key: String) -> Option<String> {
    let mut b = __read_bytes(&path);
    if ((b).len() as i64) < 10i64 {
    return None.clone()
}
;
    if b[(0i64) as usize].clone() == 73i64 && b[(1i64) as usize].clone() == 68i64 && b[(2i64) as usize].clone() == 51i64 {
    let fid = hr_id3_v2_key(key.clone());
    if __len_s(&fid) > 0i64 {
    let r = hr_id3_v2_find(b.clone().clone(), fid.clone());
    let mut hit = false;
    let mut val = "".to_string();
    match (r).clone() { Some(v) => {  hit = true;
val = v.clone(); }, None => {  hit = false; }, };
    if hit {
    return Some(val.clone())
}
;
    return hr_id3_v1_field(path.clone(), hr_id3_v1_key(key.clone()), hr_v1_len(key.clone()))
}
;
    if key == "track".to_string() {
    return hr_id3_v1_field(path.clone(), 126i64, 1i64)
}
;
    return None.clone()
}
;
    if key == "track".to_string() {
    let size = __file_size(&path);
    if size < 128i64 {
    return None.clone()
}
;
    let mut all = __read_bytes(&path);
    let start = __sub(((all).len() as i64), 128i64);
    if !((all[(start) as usize].clone() == 84i64 && all[(__add(start, 1i64)) as usize].clone() == 65i64 && all[(__add(start, 2i64)) as usize].clone() == 71i64)) {
    return None.clone()
}
;
    let tr = all[(__add(start, 126i64)) as usize].clone().clone();
    if tr <= 0i64 {
    return None.clone()
}
;
    return Some(format!("{}", (tr).__disp()))
}
;
    let off = hr_id3_v1_key(key.clone());
    if off < 0i64 {
    return None.clone()
}
;
    return hr_id3_v1_field(path.clone(), off.clone(), 30i64)
}

fn hr_v1_len(mut key: String) -> i64 {
    if key == "year".to_string() {
    return 4i64
}
;
    if key == "track".to_string() {
    return 1i64
}
;
    return 30i64
}

fn hr_b_u16(mut b: Vec<i64>, mut off: i64, mut le: bool) -> i64 {
    if off < 0i64 || __add(off, 1i64) >= ((b).len() as i64) {
    return __neg(1i64)
}
;
    if le {
    return __add(b[(off) as usize].clone(), __mul(b[(__add(off, 1i64)) as usize].clone(), 256i64))
}
;
    return __add(__mul(b[(off) as usize].clone(), 256i64), b[(__add(off, 1i64)) as usize].clone())
}

fn hr_b_u32(mut b: Vec<i64>, mut off: i64, mut le: bool) -> i64 {
    if off < 0i64 || __add(off, 3i64) >= ((b).len() as i64) {
    return __neg(1i64)
}
;
    if le {
    return __add(__add(__add(b[(off) as usize].clone(), __mul(b[(__add(off, 1i64)) as usize].clone(), 256i64)), __mul(b[(__add(off, 2i64)) as usize].clone(), 65536i64)), __mul(b[(__add(off, 3i64)) as usize].clone(), 16777216i64))
}
;
    return __add(__add(__add(__mul(b[(off) as usize].clone(), 16777216i64), __mul(b[(__add(off, 1i64)) as usize].clone(), 65536i64)), __mul(b[(__add(off, 2i64)) as usize].clone(), 256i64)), b[(__add(off, 3i64)) as usize].clone())
}

fn hr_exif_tiff_off(mut b: Vec<i64>) -> i64 {
    let mut i = 2i64;
    while __add(i, 1i64) < ((b).len() as i64) {
    if b[(i) as usize].clone() == 255i64 && b[(__add(i, 1i64)) as usize].clone() == 225i64 {
    let tiff = __add(i, 4i64);
    if __add(tiff, 6i64) <= ((b).len() as i64) && b[(tiff) as usize].clone() == 69i64 && b[(__add(tiff, 1i64)) as usize].clone() == 120i64 && b[(__add(tiff, 2i64)) as usize].clone() == 105i64 && b[(__add(tiff, 3i64)) as usize].clone() == 102i64 && b[(__add(tiff, 4i64)) as usize].clone() == 0i64 && b[(__add(tiff, 5i64)) as usize].clone() == 0i64 {
    return __add(tiff, 6i64)
}
;
}
;
    if b[(i) as usize].clone() == 255i64 && b[(__add(i, 1i64)) as usize].clone() == 218i64 {
    return __neg(1i64)
}
;
    i = __add(i, 1i64);
}
    return __neg(1i64)
}

fn hr_ifd_find(mut b: Vec<i64>, mut tiff: i64, mut ifd_off: i64, mut tag_want: i64, mut le: bool) -> __Map<__Val> {
    let mut out: __Map<__Val> = __Map::new();
    out.insert("found".to_string().clone(), (false).into());
    out.insert("type".to_string().clone(), (0i64).into());
    out.insert("count".to_string().clone(), (0i64).into());
    out.insert("value_field".to_string().clone(), (0i64).into());
    out.insert("entry_base".to_string().clone(), (0i64).into());
    let cnt = hr_b_u16(b.clone().clone(), __add(tiff, ifd_off), le.clone());
    if cnt < 0i64 {
    return out.clone().clone().clone()
}
;
    let mut i = 0i64;
    while i < cnt {
    let base = __add(__add(__add(tiff, ifd_off), 2i64), __mul(i, 12i64));
    let tag = hr_b_u16(b.clone().clone(), base.clone(), le.clone());
    if tag == tag_want {
    out.insert("found".to_string().clone(), (true).into());
    out.insert("type".to_string().clone(), (hr_b_u16(b.clone().clone(), __add(base, 2i64), le.clone())).into());
    out.insert("count".to_string().clone(), (hr_b_u32(b.clone().clone(), __add(base, 4i64), le.clone())).into());
    out.insert("value_field".to_string().clone(), (hr_b_u32(b.clone().clone(), __add(base, 8i64), le.clone())).into());
    out.insert("entry_base".to_string().clone(), (base).into());
    return out.clone().clone().clone()
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_ifd_ascii(mut b: Vec<i64>, mut tiff: i64, mut le: bool, mut e: __Map<__Val>) -> String {
    let count = e.get(&"count".to_string()).cloned().unwrap_or(__Val::from(0i64));
    let eb = e.get(&"entry_base".to_string()).cloned().unwrap_or(__Val::from(0i64));
    if __val_cmp(1, &count, &__Val::from(0i64)) {
    return "".to_string()
}
;
    if __val_cmp(1, &count, &__Val::from(4i64)) {
    let mut out = "".to_string();
    let mut i = 0i64;
    while __val_cmp(0, &__Val::from(i), &count) {
    let by = __rem(hr_b_u16(b.clone().clone(), __ck_i(__val_arith(0, &__val_arith(0, &eb, &__Val::from(8i64)), &__Val::from(i))), le.clone()), 256i64);
    if by <= 0i64 {
    break;
}
;
    let mut one: Vec<i64> = Vec::new();
    one.push(by.clone());
    out.push_str(&__bytes_to_string(&one.clone()));;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}
;
    let off = e.get(&"value_field".to_string()).cloned().unwrap_or(__Val::from(0i64));
    return hr_b_ascii(b.clone().clone(), __ck_i(__val_arith(0, &__Val::from(tiff), &off)), __ck_i(count.clone()))
}

fn hr_exif_get(mut path: String, mut key: String) -> Option<String> {
    let mut want = 0i64;
    let mut in_exif_ifd = false;
    if key == "Make".to_string() {
    want = 271i64;
} else if key == "Model".to_string() {
    want = 272i64;
} else if key == "DateTime".to_string() {
    want = 306i64;
} else if key == "DateTimeOriginal".to_string() {
    want = 36867i64;
    in_exif_ifd = true;
} else {
    return None.clone()
}
;
    let mut b = __read_bytes(&path);
    if ((b).len() as i64) < 16i64 {
    return None.clone()
}
;
    let tiff = hr_exif_tiff_off(b.clone().clone());
    if tiff < 0i64 {
    return None.clone()
}
;
    let bo0 = b[(tiff) as usize].clone().clone();
    let bo1 = b[(__add(tiff, 1i64)) as usize].clone().clone();
    let mut le = true;
    if bo0 == 77i64 && bo1 == 77i64 {
    le = false;
} else if !((bo0 == 73i64 && bo1 == 73i64)) {
    return None.clone()
}
;
    let ifd0_off = hr_b_u32(b.clone().clone(), __add(tiff, 4i64), le.clone());
    let mut target_off = ifd0_off.clone();
    if in_exif_ifd {
    let mut e0 = hr_ifd_find(b.clone().clone(), tiff.clone(), ifd0_off.clone(), 34665i64, le.clone());
    let found = e0.get(&"found".to_string()).cloned().unwrap_or(__Val::from(false));
    if __val_not(&found) {
    return None.clone()
}
;
    target_off = __ck_i(e0.get(&"value_field".to_string()).cloned().unwrap_or(__Val::from(0i64)));
}
;
    let mut e = hr_ifd_find(b.clone().clone(), tiff.clone(), target_off.clone(), want.clone(), le.clone());
    let found = e.get(&"found".to_string()).cloned().unwrap_or(__Val::from(false));
    if __val_not(&found) {
    return None.clone()
}
;
    let s = hr_ifd_ascii(b.clone().clone(), tiff.clone(), le.clone(), e.clone().clone());
    if __len_s(&s) == 0i64 {
    return None.clone()
}
;
    return Some(s.clone())
}

fn hr_profile_path(mut dir: String, mut pname: String) -> String {
    return __strcat(&__strcat(&__strcat(&dir, &"\\".to_string()), &pname), &".hrprof.json".to_string())
}

fn hr_rule_to_map(mut r: HrRule) -> __Map<__Val> {
    let mut m: __Map<__Val> = __Map::new();
    m.insert("id".to_string().clone(), (r.id.clone()).into());
    m.insert("kind".to_string().clone(), (r.kind.clone()).into());
    m.insert("enabled".to_string().clone(), (r.enabled.clone()).into());
    let mut scope = __Map::new();
    scope.insert("stem".to_string().clone(), (r.scope_stem.clone()).clone());
    scope.insert("ext".to_string().clone(), (r.scope_ext.clone()).clone());
    m.insert("scope".to_string().clone(), (scope.clone()).into());
    let mut prot: Vec<String> = Vec::new();
    let mut pi = 0i64;
    while pi < ((r.protect).len() as i64) {
    prot.push(r.protect[(pi) as usize].clone().clone());
    pi = __add(pi, 1i64);
}
    if ((prot).len() as i64) > 0i64 {
    m.insert("protect".to_string().clone(), (prot.clone()).into());
}
;
    m.insert("body".to_string().clone(), (r.body.clone()).into());
    return m.clone().clone().clone()
}

fn hr_profile_save(mut dir: String, mut pname: String, mut description: String, mut fs: String, mut recursive: bool, mut rules: Vec<HrRule>) -> bool {
    let mut m: __Map<__Val> = __Map::new();
    m.insert("name".to_string().clone(), (pname.clone()).into());
    m.insert("description".to_string().clone(), (description.clone()).into());
    m.insert("fs".to_string().clone(), (fs.clone()).into());
    m.insert("recursive".to_string().clone(), (recursive).into());
    let mut arr: Vec<__Map<__Val>> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    arr.push(hr_rule_to_map(rules[(i) as usize].clone()));
    i = __add(i, 1i64);
}
    m.insert("rules".to_string().clone(), (arr.clone()).into());
    return __write_file(&hr_profile_path(dir.clone(), pname.clone()), &__json_encode_val(&(__Val::M(m.clone())).into()))
}

fn hr_profile_list(mut dir: String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut names = __file_list(&dir);
    let mut i = 0i64;
    while i < ((names).len() as i64) {
    let n = names[(i) as usize].clone().clone();
    let suffix = ".hrprof.json".to_string();
    if __len_s(&n) > __len_s(&suffix) && __substr(&n, __sub(__len_s(&n), __len_s(&suffix)), __len_s(&n)) == suffix {
    { let __pv = (__substr(&n, 0i64, __sub(__len_s(&n), __len_s(&suffix)))).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_profile_load(mut dir: String, mut pname: String) -> Result<Vec<HrRule>, String> {
    let content = __read_file(&hr_profile_path(dir.clone(), pname.clone()));
    if __len_s(&content) >= 17i64 && __substr(&content, 0i64, 17i64) == "[read_file error:".to_string() {
    return Err(__strcat(&"Profile 文件无法读取: ".to_string(), &pname))
}
;
    let obj = __json_decode(&content);
    let arr = __val_or_v(__val_get(&obj, &"rules".to_string()), __Val::from(Vec::<__Val>::new()));
    return Ok(hr_rules_from_val(__ck_vec(arr.clone(), __ck_m)))
}

fn hr_rule_has_idx(mut v: Vec<i64>, mut x: i64) -> bool {
    let mut i = 0i64;
    while i < ((v).len() as i64) {
    if v[(i) as usize].clone() == x {
    return true
}
;
    i = __add(i, 1i64);
}
    return false
}

fn hr_ruleops_set_enabled(mut rules: Vec<HrRule>, mut indices: Vec<i64>, mut v: bool) -> Vec<HrRule> {
    let mut out: Vec<HrRule> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    let r = rules[(i) as usize].clone().clone();
    if hr_rule_has_idx(indices.clone().clone(), i.clone()) {
    { let __pv = (HrRule { id: r.id.clone(), kind: r.kind.clone(), enabled: v.clone(), scope_stem: r.scope_stem.clone(), scope_ext: r.scope_ext.clone(), protect: r.protect.clone(), body: r.body.clone(), }).clone(); __push(&mut out, __pv) };
} else {
    { let __pv = (r).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_ruleops_delete(mut rules: Vec<HrRule>, mut indices: Vec<i64>) -> Vec<HrRule> {
    let mut out: Vec<HrRule> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    if !(hr_rule_has_idx(indices.clone().clone(), i.clone())) {
    { let __pv = (rules[(i) as usize].clone()).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_ruleops_duplicate(mut rules: Vec<HrRule>, mut index: i64) -> Vec<HrRule> {
    let mut out: Vec<HrRule> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    let r = rules[(i) as usize].clone().clone();
    out.push(r.clone());
    if i == index {
    { let __pv = (HrRule { id: __strcat(&r.id.clone(), &"_copy".to_string()), kind: r.kind.clone(), enabled: false, scope_stem: r.scope_stem.clone(), scope_ext: r.scope_ext.clone(), protect: r.protect.clone(), body: r.body.clone(), }).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_ruleops_enable_all(mut rules: Vec<HrRule>) -> Vec<HrRule> {
    let mut idx: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    idx.push(i.clone());
    i = __add(i, 1i64);
}
    return hr_ruleops_set_enabled(rules.clone().clone(), idx.clone().clone(), true)
}

fn hr_ruleops_solo(mut rules: Vec<HrRule>, mut indices: Vec<i64>) -> HrSolo {
    let mut backup: Vec<bool> = Vec::new();
    let mut out: Vec<HrRule> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    backup.push(rules[(i) as usize].clone().enabled.clone().clone());
    let want = hr_rule_has_idx(indices.clone().clone(), i.clone());
    out.push(HrRule { id: rules[(i) as usize].clone().id.clone(), kind: rules[(i) as usize].clone().kind.clone(), enabled: want.clone(), scope_stem: rules[(i) as usize].clone().scope_stem.clone(), scope_ext: rules[(i) as usize].clone().scope_ext.clone(), protect: rules[(i) as usize].clone().protect.clone(), body: rules[(i) as usize].clone().body.clone(), });
    i = __add(i, 1i64);
}
    return HrSolo { rules: out.clone(), backup: backup.clone(), }
}

fn hr_ruleops_restore(mut rules: Vec<HrRule>, mut backup: Vec<bool>) -> Vec<HrRule> {
    let mut out: Vec<HrRule> = Vec::new();
    let mut i = 0i64;
    while i < ((rules).len() as i64) {
    if i < ((backup).len() as i64) {
    let r = rules[(i) as usize].clone().clone();
    { let __pv = (HrRule { id: r.id.clone(), kind: r.kind.clone(), enabled: backup[(i) as usize].clone(), scope_stem: r.scope_stem.clone(), scope_ext: r.scope_ext.clone(), protect: r.protect.clone(), body: r.body.clone(), }).clone(); __push(&mut out, __pv) };
} else {
    { let __pv = (rules[(i) as usize].clone()).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_view_all() -> HrView {
    return HrView { name: "全部".to_string(), statuses: Vec::new(), dir_prefixes: Vec::new(), exts: Vec::new(), search: "".to_string(), }
}

fn hr_view_in_list(mut views: Vec<HrView>, mut vname: String) -> bool {
    let mut i = 0i64;
    while i < ((views).len() as i64) {
    if views[(i) as usize].clone().name.clone() == vname {
    return true
}
;
    i = __add(i, 1i64);
}
    return false
}

fn hr_view_get(mut views: Vec<HrView>, mut vname: String) -> HrView {
    let mut i = 0i64;
    while i < ((views).len() as i64) {
    if views[(i) as usize].clone().name.clone() == vname {
    return views[(i) as usize].clone().clone()
}
;
    i = __add(i, 1i64);
}
    return hr_view_all()
}

fn hr_view_save(mut views: Vec<HrView>, mut v: HrView) -> Vec<HrView> {
    let mut out: Vec<HrView> = Vec::new();
    let mut replaced = false;
    let mut i = 0i64;
    while i < ((views).len() as i64) {
    if views[(i) as usize].clone().name.clone() == v.name.clone() {
    out.push(v.clone());
    replaced = true;
} else {
    { let __pv = (views[(i) as usize].clone()).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    if !(replaced) {
    { let __pv = (v).clone(); __push(&mut out, __pv) };
}
;
    return out.clone().clone().clone()
}

fn hr_view_remove(mut views: Vec<HrView>, mut vname: String) -> Vec<HrView> {
    let mut out: Vec<HrView> = Vec::new();
    let mut i = 0i64;
    while i < ((views).len() as i64) {
    if views[(i) as usize].clone().name.clone() != vname {
    { let __pv = (views[(i) as usize].clone()).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_view_row_visible(mut v: HrView, mut row: HrPlanRow, mut ci: bool) -> bool {
    if ((v.statuses).len() as i64) > 0i64 {
    let mut hit_st = false;
    let mut j = 0i64;
    while j < ((v.statuses).len() as i64) {
    if v.statuses[(j) as usize].clone() == row.status.clone() {
    hit_st = true;
}
;
    j = __add(j, 1i64);
}
    if !(hit_st) {
    return false
}
;
}
;
    if ((v.dir_prefixes).len() as i64) > 0i64 {
    let mut hit_dir = false;
    let mut j2 = 0i64;
    while j2 < ((v.dir_prefixes).len() as i64) {
    let pre = v.dir_prefixes[(j2) as usize].clone().clone();
    if __len_s(&pre) > 0i64 && __len_s(&row.entry_dir) >= __len_s(&pre) && __substr(&row.entry_dir, 0i64, __len_s(&pre)) == pre {
    hit_dir = true;
}
;
    j2 = __add(j2, 1i64);
}
    if !(hit_dir) {
    return false
}
;
}
;
    if ((v.exts).len() as i64) > 0i64 {
    let sp = hr_split_name(row.from_name.clone());
    let mut hit_ext = false;
    let mut j3 = 0i64;
    while j3 < ((v.exts).len() as i64) {
    let e = hr_lower(v.exts[(j3) as usize].clone());
    let se = hr_lower(sp.ext.clone());
    if e == se || (__len_s(&se) == 0i64 && e == "-".to_string()) {
    hit_ext = true;
}
;
    j3 = __add(j3, 1i64);
}
    if !(hit_ext) {
    return false
}
;
}
;
    if __len_s(&v.search) > 0i64 {
    if !(hr_eq_ci_row(row.from_name.clone(), row.to_name.clone(), v.search.clone())) {
    return false
}
;
}
;
    return true
}

fn hr_eq_ci_row(mut a: String, mut b: String, mut q: String) -> bool {
    return hr_contains_ci(a.clone(), q.clone()) || hr_contains_ci(b.clone(), q.clone())
}

fn hr_contains_ci(mut s: String, mut q: String) -> bool {
    if __len_s(&q) == 0i64 {
    return true
}
;
    if __len_s(&q) > __len_s(&s) {
    return false
}
;
    let mut i = 0i64;
    while __add(i, __len_s(&q)) <= __len_s(&s) {
    let mut hit = true;
    let mut j = 0i64;
    while j < __len_s(&q) {
    if hr_fold_cp(__substr(&s, __add(i, j), __add(__add(i, j), 1i64)).chars().nth((0i64) as usize).map(|c| c as i64).unwrap_or(0)) != hr_fold_cp(__substr(&q, j, __add(j, 1i64)).chars().nth((0i64) as usize).map(|c| c as i64).unwrap_or(0)) {
    hit = false;
}
;
    j = __add(j, 1i64);
}
    if hit {
    return true
}
;
    i = __add(i, 1i64);
}
    return false
}

fn hr_view_visible(mut rows: Vec<HrPlanRow>, mut v: HrView, mut ci: bool) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((rows).len() as i64) {
    if hr_view_row_visible(v.clone(), rows[(i) as usize].clone(), ci.clone()) {
    { let __pv = (rows[(i) as usize].clone().index.clone()).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_sel_has(mut v: Vec<i64>, mut x: i64) -> bool {
    let mut i = 0i64;
    while i < ((v).len() as i64) {
    if v[(i) as usize].clone() == x {
    return true
}
;
    i = __add(i, 1i64);
}
    return false
}

fn hr_ses_select_all(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut sel: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.rows).len() as i64) {
    sel.push(s2.rows[(i) as usize].clone().index.clone().clone());
    i = __add(i, 1i64);
}
    s2.selected = sel.clone();
    return s2.clone()
}

fn hr_ses_select_none(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    s2.selected = Vec::new();
    return s2.clone()
}

fn hr_ses_select_invert(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut sel: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.rows).len() as i64) {
    if !(hr_sel_has(s2.selected.clone(), s2.rows[(i) as usize].clone().index.clone())) {
    { let __pv = (s2.rows[(i) as usize].clone().index.clone()).clone(); __push(&mut sel, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.selected = sel.clone();
    return s2.clone()
}

fn hr_ses_select_status(mut ses: HrSession, mut statuses: Vec<String>) -> HrSession {
    let mut s2 = ses.clone();
    if ((statuses).len() as i64) == 0i64 {
    return s2.clone()
}
;
    let mut sel: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.rows).len() as i64) {
    let mut hit = false;
    let mut j = 0i64;
    while j < ((statuses).len() as i64) {
    if statuses[(j) as usize].clone() == s2.rows[(i) as usize].clone().status.clone() {
    hit = true;
}
;
    j = __add(j, 1i64);
}
    if hit {
    { let __pv = (s2.rows[(i) as usize].clone().index.clone()).clone(); __push(&mut sel, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.selected = sel.clone();
    return s2.clone()
}

fn hr_ses_exclude_selected(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut ex = s2.excluded.clone().clone();
    let mut i = 0i64;
    while i < ((s2.selected).len() as i64) {
    if !(hr_sel_has(ex.clone().clone(), s2.selected[(i) as usize].clone())) {
    { let __pv = (s2.selected[(i) as usize].clone()).clone(); __push(&mut ex, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.excluded = ex.clone();
    s2.selected = Vec::new();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_restore_selected(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut ex: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.excluded).len() as i64) {
    if !(hr_sel_has(s2.selected.clone(), s2.excluded[(i) as usize].clone())) {
    { let __pv = (s2.excluded[(i) as usize].clone()).clone(); __push(&mut ex, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.excluded = ex.clone();
    s2.selected = Vec::new();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ov_path_of(mut ses: HrSession, mut index: i64) -> String {
    let mut i = 0i64;
    while i < ((ses.rows).len() as i64) {
    if ses.rows[(i) as usize].clone().index.clone() == index {
    return ses.rows[(i) as usize].clone().entry_path.clone().clone()
}
;
    i = __add(i, 1i64);
}
    return "".to_string()
}

fn hr_ov_set(mut ses: HrSession, mut index: i64, mut name: String) -> HrSession {
    let mut s2 = ses.clone();
    let path = hr_ov_path_of(s2.clone(), index.clone());
    if __len_s(&path) == 0i64 {
    return s2.clone()
}
;
    let mut ov = s2.overrides.clone().clone();
    ov.remove(&path);
    if __len_s(&name) > 0i64 {
    ov.insert(path.clone(), (name.clone()).into());
    let mut ex: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.excluded).len() as i64) {
    if s2.excluded[(i) as usize].clone() != index {
    { let __pv = (s2.excluded[(i) as usize].clone()).clone(); __push(&mut ex, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.excluded = ex.clone();
}
;
    s2.overrides = ov.clone();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ov_clear(mut ses: HrSession, mut index: i64) -> HrSession {
    return hr_ov_set(ses.clone(), index.clone(), "".to_string())
}

fn hr_ov_clear_all(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    s2.overrides = __Map::<__Val>::new();
    return hr_ses_with_rows(s2.clone())
}

fn hr_session_new(mut profile: String, mut sep: String, mut journal_path: String) -> HrSession {
    return HrSession { roots: Vec::new(), scan_opt: hr_scan_default_options(), profile: profile.clone(), sep: sep.clone(), rules: Vec::new(), entries: Vec::new(), rows: Vec::new(), excluded: Vec::new(), overrides: __Map::<__Val>::new(), selected: Vec::new(), journal_path: journal_path.clone(), last_renamed: 0i64, last_failed: 0i64, last_skipped: 0i64, last_ok: true, }
}

fn hr_ses_set_rows(mut ses: HrSession, mut rows: Vec<HrPlanRow>) -> HrSession {
    let mut s2 = ses.clone();
    s2.rows = rows.clone();
    return s2.clone()
}

fn hr_ses_with_rows(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    s2.rows = hr_build_plan_ov(s2.entries.clone(), s2.rules.clone(), hr_fs_preset(s2.profile.clone()), s2.sep.clone(), s2.excluded.clone(), s2.overrides.clone());
    return s2.clone()
}

fn hr_ses_load(mut ses: HrSession, mut roots: Vec<String>) -> HrSession {
    let mut s2 = ses.clone();
    s2.roots = roots.clone();
    s2.entries = hr_scan_roots(roots.clone().clone(), s2.scan_opt.clone(), s2.sep.clone());
    s2.excluded = Vec::new();
    s2.overrides = __Map::<__Val>::new();
    s2.selected = Vec::new();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_set_rules(mut ses: HrSession, mut rules: Vec<HrRule>) -> HrSession {
    let mut s2 = ses.clone();
    s2.rules = rules.clone();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_replan(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    s2.entries = hr_scan_roots(s2.roots.clone(), s2.scan_opt.clone(), s2.sep.clone());
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_set_included(mut ses: HrSession, mut index: i64, mut v: bool) -> HrSession {
    let mut s2 = ses.clone();
    let mut ex: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.excluded).len() as i64) {
    if s2.excluded[(i) as usize].clone() != index {
    { let __pv = (s2.excluded[(i) as usize].clone()).clone(); __push(&mut ex, __pv) };
}
;
    i = __add(i, 1i64);
}
    if !(v) {
    { let __pv = (index).clone(); __push(&mut ex, __pv) };
}
;
    s2.excluded = ex.clone();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_include_all(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    s2.excluded = Vec::new();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_include_none(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut ex: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.rows).len() as i64) {
    ex.push(s2.rows[(i) as usize].clone().index.clone().clone());
    i = __add(i, 1i64);
}
    s2.excluded = ex.clone();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_invert(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut ex: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.rows).len() as i64) {
    let mut was_ex = false;
    let mut j = 0i64;
    while j < ((s2.excluded).len() as i64) {
    if s2.excluded[(j) as usize].clone() == s2.rows[(i) as usize].clone().index.clone() {
    was_ex = true;
}
;
    j = __add(j, 1i64);
}
    if !(was_ex) {
    { let __pv = (s2.rows[(i) as usize].clone().index.clone()).clone(); __push(&mut ex, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.excluded = ex.clone();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_only_ok(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut ex: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((s2.rows).len() as i64) {
    if s2.rows[(i) as usize].clone().status.clone() != "ok".to_string() {
    { let __pv = (s2.rows[(i) as usize].clone().index.clone()).clone(); __push(&mut ex, __pv) };
}
;
    i = __add(i, 1i64);
}
    s2.excluded = ex.clone();
    return hr_ses_with_rows(s2.clone())
}

fn hr_ses_counts(mut rows: Vec<HrPlanRow>) -> HrCounts {
    let mut c = HrCounts { total: ((rows).len() as i64), ok: 0i64, unchanged: 0i64, skipped: 0i64, problems: 0i64, };
    let mut i = 0i64;
    while i < ((rows).len() as i64) {
    let st = rows[(i) as usize].clone().status.clone().clone();
    if st == "ok".to_string() {
    c.ok = __add(c.ok.clone(), 1i64);
} else if st == "unchanged".to_string() {
    c.unchanged = __add(c.unchanged.clone(), 1i64);
} else if st == "skipped".to_string() {
    c.skipped = __add(c.skipped.clone(), 1i64);
} else {
    c.problems = __add(c.problems.clone(), 1i64);
}
;
    i = __add(i, 1i64);
}
    return c.clone()
}

fn hr_ses_apply(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let mut jrows = hr_journal_rows_from_plan(s2.rows.clone());
    if ((jrows).len() as i64) == 0i64 {
    s2.last_ok = false;
    s2.last_renamed = 0i64;
    s2.last_failed = 0i64;
    s2.last_skipped = 0i64;
    return s2.clone()
}
;
    let j = hr_journal_make(format!("{}", (__now()).__disp()), __now(), s2.journal_path.clone(), jrows.clone().clone());
    if !(hr_journal_save(j.clone())) {
    s2.last_ok = false;
    s2.last_failed = __neg(1i64);
    return s2.clone()
}
;
    let r = hr_exec_apply(j.clone());
    let mut stats = HrExecStats { renamed: 0i64, failed: 0i64, skipped: 0i64, two_phase: 0i64, log: "".to_string(), };
    match (r).clone() { Ok(x) => {  stats = x.stats.clone().clone();
let _ = hr_journal_save_atomic(x.journal.clone()); }, Err(e) => {  s2.last_ok = false;
s2.last_failed = __neg(1i64);
return s2.clone() }, };
    s2.last_renamed = stats.renamed.clone().clone();
    s2.last_failed = stats.failed.clone().clone();
    s2.last_skipped = stats.skipped.clone().clone();
    s2.last_ok = stats.failed.clone() == 0i64;
    s2.entries = hr_scan_roots(s2.roots.clone(), s2.scan_opt.clone(), s2.sep.clone());
    s2.excluded = Vec::new();
    s2 = hr_ses_with_rows(s2.clone());
    return s2.clone()
}

fn hr_ses_undo_last(mut ses: HrSession) -> HrSession {
    let mut s2 = ses.clone();
    let lr = hr_journal_load(s2.journal_path.clone());
    let mut j = hr_journal_make("".to_string(), 0i64, s2.journal_path.clone(), Vec::new());
    match (lr).clone() { Ok(x) => {  j = x.clone(); }, Err(e) => {  s2.last_ok = false;
s2.last_failed = __neg(1i64);
return s2.clone() }, };
    let r = hr_exec_undo(j.clone());
    let mut stats = HrExecStats { renamed: 0i64, failed: 0i64, skipped: 0i64, two_phase: 0i64, log: "".to_string(), };
    match (r).clone() { Ok(x) => {  stats = x.stats.clone().clone();
let _ = hr_journal_save_atomic(x.journal.clone()); }, Err(e) => {  s2.last_ok = false;
s2.last_failed = __neg(1i64);
return s2.clone() }, };
    s2.last_renamed = stats.renamed.clone().clone();
    s2.last_failed = stats.failed.clone().clone();
    s2.last_skipped = stats.skipped.clone().clone();
    s2.last_ok = stats.failed.clone() == 0i64;
    s2.entries = hr_scan_roots(s2.roots.clone(), s2.scan_opt.clone(), s2.sep.clone());
    s2.excluded = Vec::new();
    s2 = hr_ses_with_rows(s2.clone());
    return s2.clone()
}

fn hr_script_cfg(mut body: __Map<__Val>) -> HrScriptCfg {
    let path = hr_bstr(body.clone().clone(), "script_path".to_string(), "".to_string());
    let aine = hr_bstr(body.clone().clone(), "aine_path".to_string(), "aine".to_string());
    let bs = hr_bint(body.clone().clone(), "batch_size".to_string(), 500i64);
    return HrScriptCfg { script_path: path.clone(), aine_exe: aine.clone(), batch_size: bs.clone(), }
}

fn hr_script_batch(mut cfg: HrScriptCfg, mut names: Vec<String>, mut dirs: Vec<String>, mut exts: Vec<String>, mut idxs: Vec<i64>) -> Result<Vec<String>, String> {
    let mut req = "{\"rows\":[".to_string();
    let mut i = 0i64;
    while i < ((names).len() as i64) {
    if i > 0i64 {
    req.push_str(&",".to_string());;
}
;
    let nm = hr_json_escape(names[(i) as usize].clone());
    let dr = hr_json_escape(dirs[(i) as usize].clone());
    let ex = hr_json_escape(exts[(i) as usize].clone());
    req = __strcat(&__strcat(&__strcat(&__strcat(&__strcat(&__strcat(&__strcat(&__strcat(&__strcat(&req, &"{\"i\":".to_string()), &format!("{}", (idxs[(i) as usize].clone()).__disp())), &",\"name\":\"".to_string()), &nm), &"\",\"dir\":\"".to_string()), &dr), &"\",\"ext\":\"".to_string()), &ex), &"\"}".to_string());
    i = __add(i, 1i64);
}
    req.push_str(&"],\"params\":{}}".to_string());;
    let mut args: Vec<String> = Vec::new();
    args.push("run".to_string());
    args.push(cfg.script_path.clone().clone());
    args.push("--".to_string());
    args.push("hrp1".to_string());
    let r = __proc_run(&cfg.aine_exe.clone(), &args.clone(), &req);
    let exit = hr_parse_int(format!("{}", (__val_or_v(__val_get(&r, &"exit".to_string()), __Val::from("0".to_string()))).__disp()));
    if exit != 0i64 {
    let out = format!("{}", (__val_or_v(__val_get(&r, &"stdout".to_string()), __Val::from("".to_string()))).__disp());
    return Err(__strcat(&__strcat(&__strcat(&"脚本进程退出码 ".to_string(), &format!("{}", (exit).__disp())), &": ".to_string()), &out))
}
;
    let out_raw = format!("{}", (__val_or_v(__val_get(&r, &"stdout".to_string()), __Val::from("".to_string()))).__disp());
    let resp = __json_decode(&out_raw);
    let arr = __val_or_v(__val_get(&resp, &"results".to_string()), __Val::from(Vec::<__Val>::new()));
    if __val_len(&arr) != ((names).len() as i64) {
    return Err("结果行数不符".to_string())
}
;
    let mut out_names: Vec<String> = Vec::new();
    let mut k = 0i64;
    while k < __val_len(&arr) {
    let item = __val_idx(&arr, k).clone().clone();
    let nm = format!("{}", (__val_or_v(__val_get(&item, &"name".to_string()), __Val::from("".to_string()))).__disp());
    out_names.push(nm.clone());
    k = __add(k, 1i64);
}
    return Ok(out_names.clone().clone())
}

fn hr_json_escape(mut s: String) -> String {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    let c = __substr(&s, i, __add(i, 1i64)).clone();
    if c == "\"".to_string() {
    out.push_str(&"\\\"".to_string());;
} else if c == "\\".to_string() {
    out.push_str(&"\\\\".to_string());;
} else {
    out.push_str(&c);;
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_lower_alphabet() -> String {
    return "abcdefghijklmnopqrstuvwxyz".to_string()
}

fn hr_upper_alphabet() -> String {
    return "ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string()
}

fn hr_change_case(mut s: String, mut upper: bool) -> String {
    let lower_ab = hr_lower_alphabet();
    let upper_ab = hr_upper_alphabet();
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    let c = __substr(&s, i, __add(i, 1i64)).clone();
    let cp = s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    let mut mapped = c.clone().clone();
    if upper && cp >= 97i64 && cp <= 122i64 {
    mapped = __substr(&upper_ab, __sub(cp, 97i64), __sub(cp, 96i64)).clone();
}
;
    if !(upper) && cp >= 65i64 && cp <= 90i64 {
    mapped = __substr(&lower_ab, __sub(cp, 65i64), __sub(cp, 64i64)).clone();
}
;
    out.push_str(&mapped);;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_lower(mut s: String) -> String {
    return hr_change_case(s.clone(), false)
}

fn hr_upper(mut s: String) -> String {
    return hr_change_case(s.clone(), true)
}

fn hr_fold_cp(mut cp: i64) -> i64 {
    if cp >= 65i64 && cp <= 90i64 {
    return __add(cp, 32i64)
}
;
    return cp.clone()
}

fn hr_eq_ci(mut a: String, mut b: String) -> bool {
    if __len_s(&a) != __len_s(&b) {
    return false
}
;
    let mut i = 0i64;
    while i < __len_s(&a) {
    if hr_fold_cp(a.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0)) != hr_fold_cp(b.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0)) {
    return false
}
;
    i = __add(i, 1i64);
}
    return true
}

fn hr_cp_utf8_width(mut cp: i64) -> i64 {
    if cp < 0i64 {
    return 0i64
}
;
    if cp < 128i64 {
    return 1i64
}
;
    if cp < 2048i64 {
    return 2i64
}
;
    if cp < 65536i64 {
    return 3i64
}
;
    return 4i64
}

fn hr_utf8_len(mut s: String) -> i64 {
    let mut n = 0i64;
    let mut i = 0i64;
    while i < __len_s(&s) {
    n = __add(n, hr_cp_utf8_width(s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0)));
    i = __add(i, 1i64);
}
    return n.clone()
}

fn hr_repeat(mut s: String, mut n: i64) -> String {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < n {
    out.push_str(&s);;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_pad_int(mut n: i64, mut width: i64) -> String {
    let mut v = n.clone();
    if v < 0i64 {
    v = 0i64;
}
;
    let mut digits = "".to_string();
    if v == 0i64 {
    digits = "0".to_string();
}
;
    while v > 0i64 {
    digits = __strcat(&format!("{}", (__rem(v, 10i64)).__disp()), &digits);
    v = __div(v, 10i64);
}
    while __len_s(&digits) < width {
    digits = __strcat(&"0".to_string(), &digits);
}
    return digits.clone().clone()
}

fn hr_b_ascii(mut b: Vec<i64>, mut off: i64, mut count: i64) -> String {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < count && __add(off, i) < ((b).len() as i64) {
    let by = b[(__add(off, i)) as usize].clone().clone();
    if by <= 0i64 {
    break;
}
;
    let mut one: Vec<i64> = Vec::new();
    one.push(by.clone());
    out.push_str(&__bytes_to_string(&one.clone()));;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_replace_all(mut s: String, mut find: String, mut with: String) -> String {
    if __len_s(&find) == 0i64 {
    return s.clone().clone()
}
;
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    if __add(i, __len_s(&find)) <= __len_s(&s) && __substr(&s, i, __add(i, __len_s(&find))) == find {
    out.push_str(&with);;
    i = __add(i, __len_s(&find));
} else {
    out.push_str(&__substr(&s, i, __add(i, 1i64)));;
    i = __add(i, 1i64);
}
;
}
    return out.clone().clone()
}

fn hr_replace_first(mut s: String, mut find: String, mut with: String) -> String {
    if __len_s(&find) == 0i64 {
    return s.clone().clone()
}
;
    let mut i = 0i64;
    while __add(i, __len_s(&find)) <= __len_s(&s) {
    if __substr(&s, i, __add(i, __len_s(&find))) == find {
    return __strcat(&__strcat(&__substr(&s, 0i64, i), &with), &__substr(&s, __add(i, __len_s(&find)), __len_s(&s)))
}
;
    i = __add(i, 1i64);
}
    return s.clone().clone()
}

fn hr_is_re_meta(mut c: String) -> bool {
    return c == "\\".to_string() || c == "^".to_string() || c == "$".to_string() || c == ".".to_string() || c == "|".to_string() || c == "?".to_string() || c == "*".to_string() || c == "+".to_string() || c == "(".to_string() || c == ")".to_string() || c == "[".to_string() || c == "]".to_string() || c == "{".to_string()
}

fn hr_escape_re(mut s: String) -> String {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    let c = __substr(&s, i, __add(i, 1i64)).clone();
    if hr_is_re_meta(c.clone()) {
    out = __strcat(&__strcat(&out, &"\\".to_string()), &c);
} else {
    out.push_str(&c);;
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_split_name(mut name: String) -> HrSplitName {
    let mut dot = __neg(1i64);
    let mut i = 0i64;
    while i < __len_s(&name) {
    if __substr(&name, i, __add(i, 1i64)) == ".".to_string() {
    dot = i.clone();
}
;
    i = __add(i, 1i64);
}
    if dot <= 0i64 {
    return HrSplitName { stem: name.clone(), ext: "".to_string(), }
}
;
    return HrSplitName { stem: __substr(&name, 0i64, dot).clone(), ext: __substr(&name, __add(dot, 1i64), __len_s(&name)).clone(), }
}

fn hr_parse_int(mut s: String) -> i64 {
    if __len_s(&s) == 0i64 {
    return __neg(1i64)
}
;
    let mut start = 0i64;
    let mut neg = false;
    if __substr(&s, 0i64, 1i64) == "-".to_string() {
    neg = true;
    start = 1i64;
}
;
    if start >= __len_s(&s) {
    return __neg(1i64)
}
;
    let mut v = 0i64;
    let mut i = start.clone();
    while i < __len_s(&s) {
    let cp = s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    if cp < 48i64 || cp > 57i64 {
    return __neg(1i64)
}
;
    v = __add(__mul(v, 10i64), (__sub(cp, 48i64)));
    i = __add(i, 1i64);
}
    if neg {
    return __neg(v)
}
;
    return v.clone()
}

fn rc_with_insts(mut rc: RC, mut insts: Vec<RInst>) -> RC {
    return RC { pat: rc.pat.clone(), pos: rc.pos.clone(), insts: insts.clone(), holes: rc.holes.clone(), ngroups: rc.ngroups.clone(), ci: rc.ci.clone(), failed: rc.failed.clone(), err: rc.err.clone(), }
}

fn hr_re_emit(mut rc: RC, mut op: i64) -> RC {
    let mut insts = rc.insts.clone().clone();
    insts.push(RInst { op: op.clone(), cp: 0i64, x: 0i64, y: 0i64, cls: Vec::new(), neg: false, });
    return rc_with_insts(rc.clone(), insts.clone().clone())
}

fn rc_insert_split(mut rc: RC, mut at: i64, mut bx: i64, mut by: i64) -> RC {
    let mut insts = rc.insts.clone().clone();
    let mut i = 0i64;
    while i < ((insts).len() as i64) {
    let inst = insts[(i) as usize].clone().clone();
    if i != at {
    let mut nx = inst.x.clone().clone();
    let mut ny = inst.y.clone().clone();
    if inst.op.clone() == 3i64 || inst.op.clone() == 4i64 || inst.op.clone() == 8i64 {
    if nx > at {
    nx = __add(nx, 1i64);
}
;
    if ny > at && inst.op.clone() == 3i64 {
    ny = __add(ny, 1i64);
}
;
}
;
    insts[(i) as usize] = RInst { op: inst.op.clone(), cp: inst.cp.clone(), x: nx.clone(), y: ny.clone(), cls: inst.cls.clone(), neg: inst.neg.clone(), };
}
;
    i = __add(i, 1i64);
}
    let mut holes = rc.holes.clone().clone();
    let mut h = 0i64;
    while h < ((holes).len() as i64) {
    if holes[(h) as usize].clone() >= at {
    holes[(h) as usize] = __add(holes[(h) as usize].clone(), 1i64);
}
;
    h = __add(h, 1i64);
}
    insts.insert((at) as usize, RInst { op: 3i64, cp: 0i64, x: bx.clone(), y: by.clone(), cls: Vec::new(), neg: false, });
    return rc_with_insts(rc.clone(), insts.clone().clone())
}

fn rc_set_xy(mut rc: RC, mut idx: i64, mut x: i64, mut y: i64) -> RC {
    let mut insts = rc.insts.clone().clone();
    let inst = insts[(idx) as usize].clone().clone();
    insts[(idx) as usize] = RInst { op: inst.op.clone(), cp: inst.cp.clone(), x: x.clone(), y: y.clone(), cls: inst.cls.clone(), neg: inst.neg.clone(), };
    return rc_with_insts(rc.clone(), insts.clone().clone())
}

fn rc_set_cp(mut rc: RC, mut idx: i64, mut cp: i64) -> RC {
    let mut insts = rc.insts.clone().clone();
    let inst = insts[(idx) as usize].clone().clone();
    insts[(idx) as usize] = RInst { op: inst.op.clone(), cp: cp.clone(), x: inst.x.clone(), y: inst.y.clone(), cls: inst.cls.clone(), neg: inst.neg.clone(), };
    return rc_with_insts(rc.clone(), insts.clone().clone())
}

fn rc_set_class(mut rc: RC, mut idx: i64, mut cls: Vec<i64>, mut neg: bool) -> RC {
    let mut insts = rc.insts.clone().clone();
    let inst = insts[(idx) as usize].clone().clone();
    insts[(idx) as usize] = RInst { op: inst.op.clone(), cp: inst.cp.clone(), x: inst.x.clone(), y: inst.y.clone(), cls: cls.clone(), neg: neg.clone(), };
    return rc_with_insts(rc.clone(), insts.clone().clone())
}

fn rc_fail(mut rc: RC, mut msg: String) -> RC {
    let mut rc2 = rc.clone();
    if !(rc2.failed.clone()) {
    rc2.failed = true;
    rc2.err = msg.clone();
}
;
    return rc2.clone()
}

fn rc_peek(mut rc: RC) -> i64 {
    if rc.pos.clone() >= ((rc.pat).len() as i64) {
    return __neg(1i64)
}
;
    return rc.pat[(rc.pos.clone()) as usize].clone().clone()
}

fn rc_advance(mut rc: RC) -> RC {
    let mut rc2 = rc.clone();
    rc2.pos = __add(rc2.pos.clone(), 1i64);
    return rc2.clone()
}

fn rc_is_digit(mut cp: i64) -> bool {
    return cp >= 48i64 && cp <= 57i64
}

fn rc_push_class_escape(mut cls: Vec<i64>, mut cp: i64) -> Vec<i64> {
    let mut out = cls.clone().clone().clone();
    if cp == 100i64 || cp == 68i64 {
    out.push(48i64);
    out.push(57i64);
    return out.clone().clone().clone()
}
;
    if cp == 119i64 || cp == 87i64 {
    out.push(48i64);
    out.push(57i64);
    out.push(65i64);
    out.push(90i64);
    out.push(95i64);
    out.push(95i64);
    out.push(97i64);
    out.push(122i64);
    return out.clone().clone().clone()
}
;
    if cp == 115i64 || cp == 83i64 {
    out.push(9i64);
    out.push(13i64);
    out.push(32i64);
    out.push(32i64);
    return out.clone().clone().clone()
}
;
    return out.clone().clone().clone()
}

fn rc_parse_atom(mut rc: RC) -> RC {
    let mut rc2 = rc.clone();
    let c = rc_peek(rc2.clone());
    if c < 0i64 {
    return rc_fail(rc2.clone(), "意外的结尾".to_string())
}
;
    if c == 40i64 {
    rc2 = rc_advance(rc2.clone());
    let mut capturing = true;
    if rc_peek(rc2.clone()) == 63i64 {
    rc2 = rc_advance(rc2.clone());
    if rc_peek(rc2.clone()) == 58i64 {
    rc2 = rc_advance(rc2.clone());
    capturing = false;
} else {
    return rc_fail(rc2.clone(), "不支持的 (?…) 语法（前瞻/命名组）".to_string())
}
;
}
;
    let mut gid = __neg(1i64);
    if capturing {
    rc2.ngroups = __add(rc2.ngroups.clone(), 1i64);
    gid = rc2.ngroups.clone().clone();
    rc2 = hr_re_emit(rc2.clone(), 8i64);
    rc2 = rc_set_xy(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), 0i64, __mul(2i64, gid));
}
;
    rc2 = rc_parse_alt(rc2.clone());
    if rc2.failed.clone() {
    return rc2.clone()
}
;
    if rc_peek(rc2.clone()) != 41i64 {
    return rc_fail(rc2.clone(), "缺少右括号 )".to_string())
}
;
    rc2 = rc_advance(rc2.clone());
    if capturing {
    rc2 = hr_re_emit(rc2.clone(), 8i64);
    rc2 = rc_set_xy(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), 0i64, __add(__mul(2i64, gid), 1i64));
}
;
    return rc2.clone()
}
;
    if c == 91i64 {
    return rc_parse_class(rc2.clone())
}
;
    if c == 46i64 {
    rc2 = rc_advance(rc2.clone());
    return hr_re_emit(rc2.clone(), 2i64)
}
;
    if c == 94i64 {
    rc2 = rc_advance(rc2.clone());
    return hr_re_emit(rc2.clone(), 6i64)
}
;
    if c == 36i64 {
    rc2 = rc_advance(rc2.clone());
    return hr_re_emit(rc2.clone(), 7i64)
}
;
    if c == 92i64 {
    rc2 = rc_advance(rc2.clone());
    let e = rc_peek(rc2.clone());
    if e < 0i64 {
    return rc_fail(rc2.clone(), "结尾处的孤立反斜杠".to_string())
}
;
    rc2 = rc_advance(rc2.clone());
    if e == 100i64 || e == 68i64 || e == 119i64 || e == 87i64 || e == 115i64 || e == 83i64 {
    let mut cls: Vec<i64> = Vec::new();
    cls = rc_push_class_escape(cls.clone().clone(), e.clone());
    let neg = e == 68i64 || e == 87i64 || e == 83i64;
    rc2 = hr_re_emit(rc2.clone(), 1i64);
    rc2 = rc_set_class(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), cls.clone().clone(), neg.clone());
    return rc2.clone()
}
;
    let mut lit = e.clone();
    if e == 110i64 {
    lit = 10i64;
}
;
    if e == 116i64 {
    lit = 9i64;
}
;
    if e == 114i64 {
    lit = 13i64;
}
;
    rc2 = hr_re_emit(rc2.clone(), 0i64);
    rc2 = rc_set_cp(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), lit.clone());
    return rc2.clone()
}
;
    if c == 41i64 || c == 124i64 {
    return rc_fail(rc2.clone(), "意外的 ) 或 |".to_string())
}
;
    if c == 42i64 || c == 43i64 || c == 63i64 {
    return rc_fail(rc2.clone(), "量词缺少前置原子".to_string())
}
;
    rc2 = rc_advance(rc2.clone());
    rc2 = hr_re_emit(rc2.clone(), 0i64);
    rc2 = rc_set_cp(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), c.clone());
    return rc2.clone()
}

fn rc_parse_class(mut rc: RC) -> RC {
    let mut rc2 = rc.clone();
    rc2 = rc_advance(rc2.clone());
    let mut neg = false;
    if rc_peek(rc2.clone()) == 94i64 {
    neg = true;
    rc2 = rc_advance(rc2.clone());
}
;
    let mut cls: Vec<i64> = Vec::new();
    let mut first = true;
    loop {
    let c = rc_peek(rc2.clone());
    if c < 0i64 {
    return rc_fail(rc2.clone(), "字符类缺少右方括号 ]".to_string())
}
;
    if c == 93i64 && !(first) {
    rc2 = rc_advance(rc2.clone());
    break;
}
;
    first = false;
    let mut lo = __neg(1i64);
    if c == 92i64 {
    rc2 = rc_advance(rc2.clone());
    let e = rc_peek(rc2.clone());
    if e < 0i64 {
    return rc_fail(rc2.clone(), "字符类结尾的孤立反斜杠".to_string())
}
;
    rc2 = rc_advance(rc2.clone());
    if e == 68i64 || e == 87i64 || e == 83i64 {
    return rc_fail(rc2.clone(), "字符类内的 \\D \\W \\S 不支持，请改写为 [^...]".to_string())
}
;
    if e == 100i64 || e == 119i64 || e == 115i64 {
    cls = rc_push_class_escape(cls.clone().clone(), e.clone());
    lo = __neg(2i64);
} else {
    lo = e.clone();
    if e == 110i64 {
    lo = 10i64;
}
;
    if e == 116i64 {
    lo = 9i64;
}
;
    if e == 114i64 {
    lo = 13i64;
}
;
}
;
} else {
    lo = c.clone();
    rc2 = rc_advance(rc2.clone());
}
;
    if lo == __neg(2i64) {
    continue;
}
;
    if rc_peek(rc2.clone()) == 45i64 && __add(rc2.pos.clone(), 1i64) < ((rc2.pat).len() as i64) && rc2.pat[(__add(rc2.pos.clone(), 1i64)) as usize].clone() != 93i64 {
    rc2 = rc_advance(rc2.clone());
    let mut hi = rc_peek(rc2.clone());
    rc2 = rc_advance(rc2.clone());
    if hi == 92i64 {
    hi = rc_peek(rc2.clone());
    rc2 = rc_advance(rc2.clone());
    if hi == 110i64 {
    hi = 10i64;
}
;
    if hi == 116i64 {
    hi = 9i64;
}
;
    if hi == 114i64 {
    hi = 13i64;
}
;
}
;
    if hi < lo {
    return rc_fail(rc2.clone(), "字符类区间上下界颠倒".to_string())
}
;
    cls.push(lo.clone());
    { let __pv = (hi).clone(); __push(&mut cls, __pv) };
} else {
    cls.push(lo.clone());
    { let __pv = (lo).clone(); __push(&mut cls, __pv) };
}
;
}
    if rc2.ci.clone() {
    let mut extra: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((cls).len() as i64) {
    let lo = cls[(i) as usize].clone().clone();
    let hi = cls[(__add(i, 1i64)) as usize].clone().clone();
    let mut x0 = lo.clone();
    let mut x1 = hi.clone();
    if lo >= 97i64 && lo <= 122i64 {
    x0 = __sub(lo, 32i64);
}
;
    if hi >= 97i64 && hi <= 122i64 {
    x1 = __sub(hi, 32i64);
}
;
    if !((x0 == lo && x1 == hi)) {
    extra.push(x0.clone());
    { let __pv = (x1).clone(); __push(&mut extra, __pv) };
}
;
    i = __add(i, 2i64);
}
    let mut j = 0i64;
    while j < ((extra).len() as i64) {
    cls.push(extra[(j) as usize].clone().clone());
    j = __add(j, 1i64);
}
}
;
    rc2 = hr_re_emit(rc2.clone(), 1i64);
    rc2 = rc_set_class(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), cls.clone().clone(), neg.clone());
    return rc2.clone()
}

fn rc_parse_concat(mut rc: RC) -> RC {
    let mut rc2 = rc.clone();
    loop {
    let c = rc_peek(rc2.clone());
    if c < 0i64 || c == 41i64 || c == 124i64 {
    return rc2.clone()
}
;
    let a = ((rc2.insts).len() as i64);
    rc2 = rc_parse_atom(rc2.clone());
    if rc2.failed.clone() {
    return rc2.clone()
}
;
    loop {
    let q = rc_peek(rc2.clone());
    if q == 42i64 {
    rc2 = rc_advance(rc2.clone());
    let mut lazy = false;
    if rc_peek(rc2.clone()) == 63i64 {
    lazy = true;
    rc2 = rc_advance(rc2.clone());
}
;
    rc2 = rc_apply_star(rc2.clone(), a.clone(), lazy.clone());
} else if q == 43i64 {
    rc2 = rc_advance(rc2.clone());
    let mut lazy = false;
    if rc_peek(rc2.clone()) == 63i64 {
    lazy = true;
    rc2 = rc_advance(rc2.clone());
}
;
    rc2 = rc_apply_plus(rc2.clone(), a.clone(), lazy.clone());
} else if q == 63i64 {
    rc2 = rc_advance(rc2.clone());
    let mut lazy = false;
    if rc_peek(rc2.clone()) == 63i64 {
    lazy = true;
    rc2 = rc_advance(rc2.clone());
}
;
    rc2 = rc_apply_opt(rc2.clone(), a.clone(), lazy.clone());
} else if q == 123i64 {
    rc2 = rc_advance(rc2.clone());
    let mut nstr = "".to_string();
    while rc_is_digit(rc_peek(rc2.clone())) {
    nstr.push_str(&format!("{}", (__sub(rc_peek(rc2.clone()), 48i64)).__disp()));;
    rc2 = rc_advance(rc2.clone());
}
    if __len_s(&nstr) == 0i64 {
    return rc_fail(rc2.clone(), "{ 后缺少数字".to_string())
}
;
    let n = hr_parse_int(nstr.clone());
    let mut m = n.clone();
    let mut has_m = false;
    if rc_peek(rc2.clone()) == 44i64 {
    rc2 = rc_advance(rc2.clone());
    let mut mstr = "".to_string();
    while rc_is_digit(rc_peek(rc2.clone())) {
    mstr.push_str(&format!("{}", (__sub(rc_peek(rc2.clone()), 48i64)).__disp()));;
    rc2 = rc_advance(rc2.clone());
}
    if __len_s(&mstr) > 0i64 {
    m = hr_parse_int(mstr.clone());
    has_m = true;
} else {
    m = 99i64;
    has_m = true;
}
;
}
;
    if rc_peek(rc2.clone()) != 125i64 {
    return rc_fail(rc2.clone(), "缺少 }".to_string())
}
;
    rc2 = rc_advance(rc2.clone());
    if !(has_m) {
    has_m = true;
}
;
    if n < 0i64 || n > 99i64 || m < n || m > 99i64 {
    return rc_fail(rc2.clone(), "{n,m} 限定 0..99 且 n ≤ m".to_string())
}
;
    rc2 = rc_apply_repeat(rc2.clone(), a.clone(), n.clone(), m.clone(), has_m.clone());
} else {
    break;
}
;
}
}
    return RC::default();
}

fn rc_apply_star(mut rc: RC, mut a: i64, mut lazy: bool) -> RC {
    let mut rc2 = rc.clone();
    let old_len = ((rc2.insts).len() as i64);
    rc2 = rc_insert_split(rc2.clone(), a.clone(), __add(a, 1i64), __add(old_len, 2i64));
    rc2 = hr_re_emit(rc2.clone(), 4i64);
    rc2 = rc_set_xy(rc2.clone(), __sub(((rc2.insts).len() as i64), 1i64), a.clone(), 0i64);
    if lazy {
    let mut insts = rc2.insts.clone().clone();
    let sp = insts[(a) as usize].clone().clone();
    insts[(a) as usize] = RInst { op: 3i64, cp: sp.cp.clone(), x: sp.y.clone(), y: sp.x.clone(), cls: sp.cls.clone(), neg: sp.neg.clone(), };
    rc2 = rc_with_insts(rc2.clone(), insts.clone().clone());
}
;
    return rc2.clone()
}

fn rc_append_copy(mut rc: RC, mut copy: Vec<RInst>, mut delta: i64) -> RC {
    let mut insts = rc.insts.clone().clone();
    let mut j = 0i64;
    while j < ((copy).len() as i64) {
    let inst = copy[(j) as usize].clone().clone();
    let mut nx = inst.x.clone().clone();
    let mut ny = inst.y.clone().clone();
    if inst.op.clone() == 3i64 || inst.op.clone() == 4i64 {
    nx = __add(nx, delta);
    if inst.op.clone() == 3i64 {
    ny = __add(ny, delta);
}
;
}
;
    insts.push(RInst { op: inst.op.clone(), cp: inst.cp.clone(), x: nx.clone(), y: ny.clone(), cls: inst.cls.clone(), neg: inst.neg.clone(), });
    j = __add(j, 1i64);
}
    return rc_with_insts(rc.clone(), insts.clone().clone())
}

fn rc_snapshot(mut rc: RC, mut a: i64) -> Vec<RInst> {
    let mut copy: Vec<RInst> = Vec::new();
    let mut i = a.clone();
    while i < ((rc.insts).len() as i64) {
    let inst = rc.insts[(i) as usize].clone().clone();
    copy.push(RInst { op: inst.op.clone(), cp: inst.cp.clone(), x: inst.x.clone(), y: inst.y.clone(), cls: inst.cls.clone(), neg: inst.neg.clone(), });
    i = __add(i, 1i64);
}
    return copy.clone().clone().clone()
}

fn rc_apply_plus(mut rc: RC, mut a: i64, mut lazy: bool) -> RC {
    let mut rc2 = rc.clone();
    let mut copy = rc_snapshot(rc2.clone(), a.clone());
    let delta = __sub(((rc2.insts).len() as i64), a);
    rc2 = rc_append_copy(rc2.clone(), copy.clone().clone(), delta.clone());
    let a2 = __sub(((rc2.insts).len() as i64), ((copy).len() as i64));
    return rc_apply_star(rc2.clone(), a2.clone(), lazy.clone())
}

fn rc_apply_opt(mut rc: RC, mut a: i64, mut lazy: bool) -> RC {
    let mut rc2 = rc.clone();
    let old_len = ((rc2.insts).len() as i64);
    rc2 = rc_insert_split(rc2.clone(), a.clone(), __add(a, 1i64), __add(old_len, 1i64));
    if lazy {
    let mut insts = rc2.insts.clone().clone();
    let sp = insts[(a) as usize].clone().clone();
    insts[(a) as usize] = RInst { op: 3i64, cp: sp.cp.clone(), x: sp.y.clone(), y: sp.x.clone(), cls: sp.cls.clone(), neg: sp.neg.clone(), };
    rc2 = rc_with_insts(rc2.clone(), insts.clone().clone());
}
;
    return rc2.clone()
}

fn rc_apply_repeat(mut rc: RC, mut a: i64, mut n: i64, mut m: i64, mut has_m: bool) -> RC {
    let mut rc2 = rc.clone();
    let mut copy = rc_snapshot(rc2.clone(), a.clone());
    let mut k = 1i64;
    while k < n {
    let delta = __sub(((rc2.insts).len() as i64), a);
    rc2 = rc_append_copy(rc2.clone(), copy.clone().clone(), delta.clone());
    k = __add(k, 1i64);
}
    let mut opt = __sub(m, n);
    if !(has_m) {
    opt = __sub(99i64, n);
}
;
    while opt > 0i64 {
    let delta = __sub(((rc2.insts).len() as i64), a);
    rc2 = rc_append_copy(rc2.clone(), copy.clone().clone(), delta.clone());
    let a2 = __sub(((rc2.insts).len() as i64), ((copy).len() as i64));
    rc2 = rc_apply_opt(rc2.clone(), a2.clone(), false);
    opt = __sub(opt, 1i64);
}
    return rc2.clone()
}

fn rc_parse_alt(mut rc: RC) -> RC {
    let mut rc2 = rc.clone();
    let s0 = ((rc2.insts).len() as i64);
    rc2 = rc_parse_concat(rc2.clone());
    if rc2.failed.clone() {
    return rc2.clone()
}
;
    if rc_peek(rc2.clone()) != 124i64 {
    return rc2.clone()
}
;
    rc2 = rc_insert_split(rc2.clone(), s0.clone(), __add(s0, 1i64), 0i64);
    let mut sp = s0.clone();
    let mut holes_alt: Vec<i64> = Vec::new();
    while rc_peek(rc2.clone()) == 124i64 {
    rc2 = rc_advance(rc2.clone());
    let j = ((rc2.insts).len() as i64);
    rc2 = hr_re_emit(rc2.clone(), 4i64);
    holes_alt.push(j.clone());
    let sp2 = ((rc2.insts).len() as i64);
    rc2 = rc_parse_concat(rc2.clone());
    if rc2.failed.clone() {
    return rc2.clone()
}
;
    rc2 = rc_insert_split(rc2.clone(), sp2.clone(), __add(sp2, 1i64), 0i64);
    rc2 = rc_set_xy(rc2.clone(), sp.clone(), rc2.insts[(sp) as usize].clone().x.clone(), sp2.clone());
    sp = sp2.clone();
}
    let end = ((rc2.insts).len() as i64);
    rc2 = rc_set_xy(rc2.clone(), sp.clone(), rc2.insts[(sp) as usize].clone().x.clone(), end.clone());
    let mut h = 0i64;
    while h < ((holes_alt).len() as i64) {
    rc2 = rc_set_xy(rc2.clone(), holes_alt[(h) as usize].clone(), end.clone(), 0i64);
    h = __add(h, 1i64);
}
    return rc2.clone()
}

fn hr_re_compile(mut pattern: String, mut ci: bool) -> Result<RProg, String> {
    let mut pat: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < __len_s(&pattern) {
    pat.push(pattern.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0));
    i = __add(i, 1i64);
}
    let mut rc = RC { pat: pat.clone(), pos: 0i64, insts: Vec::new(), holes: Vec::new(), ngroups: 0i64, ci: ci.clone(), failed: false, err: "".to_string(), };
    rc = hr_re_emit(rc.clone(), 8i64);
    rc = rc_set_xy(rc.clone(), __sub(((rc.insts).len() as i64), 1i64), 0i64, 0i64);
    rc = rc_parse_alt(rc.clone());
    if rc.failed.clone() {
    return Err(rc.err.clone())
}
;
    if rc.pos.clone() < ((rc.pat).len() as i64) {
    return Err("存在未消费的字符（多余右括号？）".to_string())
}
;
    rc = hr_re_emit(rc.clone(), 8i64);
    rc = rc_set_xy(rc.clone(), __sub(((rc.insts).len() as i64), 1i64), 0i64, 1i64);
    rc = hr_re_emit(rc.clone(), 5i64);
    return Ok(RProg { insts: rc.insts.clone(), nslots: __mul(2i64, (__add(rc.ngroups.clone(), 1i64))), ci: ci.clone(), })
}

fn hr_re_fold(mut cp: i64, mut ci: bool) -> i64 {
    if ci && cp >= 65i64 && cp <= 90i64 {
    return __add(cp, 32i64)
}
;
    return cp.clone()
}

fn hr_re_class_hit(mut inst: RInst, mut cp: i64, mut ci: bool) -> bool {
    let c = hr_re_fold(cp.clone(), ci.clone());
    let mut hit = false;
    let mut i = 0i64;
    while i < ((inst.cls).len() as i64) {
    if c >= inst.cls[(i) as usize].clone() && c <= inst.cls[(__add(i, 1i64)) as usize].clone() {
    hit = true;
}
;
    i = __add(i, 2i64);
}
    if inst.neg.clone() {
    return !(hit)
}
;
    return hit.clone()
}

fn rc_add_all(mut st: RAdd, mut prog: RProg, mut start_pc: i64, mut pos: i64, mut caps0: Vec<i64>, mut chars: Vec<i64>, mut slen: i64) -> RAdd {
    let mut list = st.list.clone().clone();
    let mut visited = st.visited.clone().clone();
    let mut budget = st.budget.clone().clone();
    let mut stack: Vec<RThread> = Vec::new();
    stack.push(RThread { pc: start_pc.clone(), caps: caps0.clone(), });
    while ((stack).len() as i64) > 0i64 {
    if budget <= 0i64 {
    break;
}
;
    let th = stack[(__sub(((stack).len() as i64), 1i64)) as usize].clone().clone();
    let mut rest: Vec<RThread> = Vec::new();
    let mut r = 0i64;
    while r < __sub(((stack).len() as i64), 1i64) {
    rest.push(stack[(r) as usize].clone().clone());
    r = __add(r, 1i64);
}
    stack = rest.clone();
    let mut seen = false;
    let mut k = 0i64;
    while k < ((visited).len() as i64) {
    if visited[(k) as usize].clone() == th.pc.clone() {
    seen = true;
}
;
    k = __add(k, 1i64);
}
    if seen {
    continue;
}
;
    visited.push(th.pc.clone().clone());
    budget = __sub(budget, 1i64);
    let inst = prog.insts[(th.pc.clone()) as usize].clone().clone();
    if inst.op.clone() == 4i64 {
    stack.push(RThread { pc: inst.x.clone(), caps: th.caps.clone(), });
    continue;
}
;
    if inst.op.clone() == 3i64 {
    stack.push(RThread { pc: inst.y.clone(), caps: th.caps.clone(), });
    stack.push(RThread { pc: inst.x.clone(), caps: th.caps.clone(), });
    continue;
}
;
    if inst.op.clone() == 8i64 {
    let mut caps2: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((th.caps).len() as i64) {
    caps2.push(th.caps[(i) as usize].clone().clone());
    i = __add(i, 1i64);
}
    if inst.y.clone() < ((caps2).len() as i64) {
    caps2[(inst.y.clone()) as usize] = pos.clone();
}
;
    stack.push(RThread { pc: __add(th.pc.clone(), 1i64), caps: caps2.clone(), });
    continue;
}
;
    if inst.op.clone() == 6i64 {
    if pos == 0i64 {
    { let __pv = (RThread { pc: __add(th.pc.clone(), 1i64), caps: th.caps.clone(), }).clone(); __push(&mut stack, __pv) };
}
;
    continue;
}
;
    if inst.op.clone() == 7i64 {
    if pos == slen {
    { let __pv = (RThread { pc: __add(th.pc.clone(), 1i64), caps: th.caps.clone(), }).clone(); __push(&mut stack, __pv) };
}
;
    continue;
}
;
    { let __pv = (RThread { pc: th.pc.clone(), caps: th.caps.clone(), }).clone(); __push(&mut list, __pv) };
}
    return RAdd { list: list.clone(), visited: visited.clone(), budget: budget.clone(), }
}

fn hr_re_search(mut prog: RProg, mut s: String, mut pos0: i64) -> Result<Option<RMatch>, String> {
    let mut chars: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < __len_s(&s) {
    chars.push(s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0));
    i = __add(i, 1i64);
}
    let slen = ((chars).len() as i64);
    let mut caps0: Vec<i64> = Vec::new();
    let mut z = 0i64;
    while z < prog.nslots.clone() {
    caps0.push(__neg(1i64));
    z = __add(z, 1i64);
}
    let mut clist: Vec<RThread> = Vec::new();
    let mut nlist: Vec<RThread> = Vec::new();
    let mut matched = false;
    let mut m_start = __neg(1i64);
    let mut m_end = __neg(1i64);
    let mut m_caps: Vec<i64> = Vec::new();
    let mut budget = 20000i64;
    let mut pos = pos0.clone();
    while pos <= slen {
    if !(matched) {
    let mut addst = RAdd { list: clist.clone(), visited: Vec::new(), budget: budget.clone(), };
    addst = rc_add_all(addst.clone(), prog.clone(), 0i64, pos.clone(), caps0.clone().clone(), chars.clone().clone(), slen.clone());
    clist = addst.list.clone().clone();
    budget = addst.budget.clone().clone();
    if budget <= 0i64 {
    return Err("回溯预算耗尽（模式过复杂）".to_string())
}
;
}
;
    let mut t = 0i64;
    while t < ((clist).len() as i64) {
    let th = clist[(t) as usize].clone().clone();
    let inst = prog.insts[(th.pc.clone()) as usize].clone().clone();
    if inst.op.clone() == 5i64 {
    matched = true;
    m_start = th.caps[(0i64) as usize].clone().clone();
    m_end = th.caps[(1i64) as usize].clone().clone();
    m_caps = th.caps.clone().clone();
    break;
}
;
    let mut can_consume = false;
    if inst.op.clone() == 0i64 {
    if pos < slen {
    let hit = chars[(pos) as usize].clone() == inst.cp.clone() || (prog.ci.clone() && hr_re_fold(chars[(pos) as usize].clone(), true) == hr_re_fold(inst.cp.clone(), true));
    can_consume = hit.clone();
}
;
} else if inst.op.clone() == 1i64 {
    if pos < slen && hr_re_class_hit(inst.clone(), chars[(pos) as usize].clone(), prog.ci.clone()) {
    can_consume = true;
}
;
} else if inst.op.clone() == 2i64 {
    if pos < slen {
    can_consume = true;
}
;
}
;
    if can_consume {
    let mut stepst = RAdd { list: nlist.clone(), visited: Vec::new(), budget: budget.clone(), };
    stepst = rc_add_all(stepst.clone(), prog.clone(), __add(th.pc.clone(), 1i64), __add(pos, 1i64), th.caps.clone(), chars.clone().clone(), slen.clone());
    nlist = stepst.list.clone().clone();
    budget = stepst.budget.clone().clone();
}
;
    t = __add(t, 1i64);
}
    clist = nlist.clone();
    nlist = Vec::new();
    pos = __add(pos, 1i64);
}
    if !(matched) {
    return Ok(None.clone())
}
;
    let mut capstrs: Vec<String> = Vec::new();
    let mut gi = 0i64;
    while gi < __div(prog.nslots.clone(), 2i64) {
    let st = m_caps[(__mul(2i64, gi)) as usize].clone().clone();
    let en = m_caps[(__add(__mul(2i64, gi), 1i64)) as usize].clone().clone();
    if st >= 0i64 && en >= st {
    { let __pv = (__substr(&s, st, en)).clone(); __push(&mut capstrs, __pv) };
} else {
    { let __pv = ("".to_string()).clone(); __push(&mut capstrs, __pv) };
}
;
    gi = __add(gi, 1i64);
}
    return Ok(Some(RMatch { start: m_start.clone(), end: m_end.clone(), caps: capstrs.clone(), }))
}

fn hr_re_find(mut prog: RProg, mut s: String) -> Result<Option<RMatch>, String> {
    return hr_re_search(prog.clone(), s.clone(), 0i64)
}

fn hr_re_expand(mut m: RMatch, mut with: String) -> String {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&with) {
    let c = __substr(&with, i, __add(i, 1i64)).clone();
    if c == "$".to_string() && __add(i, 1i64) < __len_s(&with) {
    let nx = __substr(&with, __add(i, 1i64), __add(i, 2i64)).clone();
    if nx == "$".to_string() {
    out.push_str(&"$".to_string());;
    i = __add(i, 2i64);
    continue;
}
;
    let n = hr_parse_int(nx.clone());
    if n >= 0i64 && n < ((m.caps).len() as i64) {
    out.push_str(&m.caps[(n) as usize].clone());;
    i = __add(i, 2i64);
    continue;
}
;
}
;
    out.push_str(&c);;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_re_replace(mut prog: RProg, mut s: String, mut with: String, mut all: bool) -> Result<String, String> {
    let mut out = "".to_string();
    let mut pos = 0i64;
    let mut guard = 0i64;
    while guard < 10000i64 {
    guard = __add(guard, 1i64);
    if pos > __len_s(&s) {
    break;
}
;
    let r = hr_re_search(prog.clone(), __substr(&s, pos, __len_s(&s)).clone(), 0i64);
    let mut found = false;
    let mut mm = RMatch { start: 0i64, end: 0i64, caps: Vec::new(), };
    match (r).clone() { Ok(m) => {  match (m).clone() { Some(got) => {  found = true;
mm = got.clone(); }, None => {  found = false; }, }; }, Err(e) => {  return Err(e.clone()) }, };
    if !(found) {
    break;
}
;
    out.push_str(&__substr(&s, pos, __add(pos, mm.start.clone())));;
    out.push_str(&hr_re_expand(mm.clone(), with.clone()));;
    let mut adv = mm.end.clone().clone();
    if adv == 0i64 {
    adv = 1i64;
}
;
    pos = __add(pos, adv);
    if !(all) {
    return Ok(__strcat(&out, &__substr(&s, pos, __len_s(&s))))
}
;
}
    return Ok(__strcat(&out, &__substr(&s, pos, __len_s(&s))))
}

fn hr_fs_reserved_names() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push("CON".to_string());
    v.push("PRN".to_string());
    v.push("AUX".to_string());
    v.push("NUL".to_string());
    let mut i = 1i64;
    while i <= 9i64 {
    v.push(__strcat(&"COM".to_string(), &format!("{}", (i).__disp())));
    i = __add(i, 1i64);
}
    i = 1i64;
    while i <= 9i64 {
    v.push(__strcat(&"LPT".to_string(), &format!("{}", (i).__disp())));
    i = __add(i, 1i64);
}
    return v.clone().clone().clone()
}

fn hr_fs_preset(mut pname: String) -> HrFs {
    let key = hr_upper(pname.clone());
    if key == "EXT4".to_string() || key == "EXT".to_string() || key == "LINUX".to_string() {
    return HrFs { name: "ext4".to_string(), case_insensitive: false, illegal: "/".to_string(), reserved: Vec::new(), name_max: 255i64, len_unit: 1i64, path_max: 0i64, }
}
;
    if key == "FAT32".to_string() || key == "FAT".to_string() || key == "USB".to_string() {
    return HrFs { name: "FAT32".to_string(), case_insensitive: true, illegal: "<>:\"/\\|?*".to_string(), reserved: hr_fs_reserved_names(), name_max: 255i64, len_unit: 0i64, path_max: 260i64, }
}
;
    if key == "EXFAT".to_string() {
    return HrFs { name: "exFAT".to_string(), case_insensitive: true, illegal: "<>:\"/\\|?*".to_string(), reserved: Vec::new(), name_max: 255i64, len_unit: 0i64, path_max: 0i64, }
}
;
    return HrFs { name: "NTFS".to_string(), case_insensitive: true, illegal: "<>:\"/\\|?*".to_string(), reserved: hr_fs_reserved_names(), name_max: 255i64, len_unit: 0i64, path_max: 260i64, }
}

fn hr_fs_illegal_hit(mut fs: HrFs, mut name: String) -> i64 {
    let mut i = 0i64;
    while i < __len_s(&name) {
    let cp = name.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    let mut j = 0i64;
    while j < __len_s(&fs.illegal) {
    if cp == fs.illegal.chars().nth((j) as usize).map(|c| c as i64).unwrap_or(0) {
    return cp.clone()
}
;
    j = __add(j, 1i64);
}
    i = __add(i, 1i64);
}
    return __neg(1i64)
}

fn hr_fs_reserved_hit(mut fs: HrFs, mut stem: String) -> String {
    if !(fs.case_insensitive.clone()) {
    return "".to_string()
}
;
    let mut base = stem.clone().clone();
    while __len_s(&base) > 0i64 && __substr(&base, __sub(__len_s(&base), 1i64), __len_s(&base)) == ".".to_string() {
    base = __substr(&base, 0i64, __sub(__len_s(&base), 1i64)).clone();
}
    let mut i = 0i64;
    while i < ((fs.reserved).len() as i64) {
    if hr_eq_ci(base.clone(), fs.reserved[(i) as usize].clone()) {
    return fs.reserved[(i) as usize].clone().clone()
}
;
    i = __add(i, 1i64);
}
    return "".to_string()
}

fn hr_fs_name_len(mut fs: HrFs, mut name: String) -> i64 {
    if fs.len_unit.clone() == 1i64 {
    return hr_utf8_len(name.clone())
}
;
    let mut n = 0i64;
    let mut i = 0i64;
    while i < __len_s(&name) {
    let cp = name.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    if cp >= 65536i64 {
    n = __add(n, 2i64);
} else {
    n = __add(n, 1i64);
}
;
    i = __add(i, 1i64);
}
    return n.clone()
}

fn hr_fs_path_len(mut fs: HrFs, mut dir: String, mut name: String) -> i64 {
    let mut total = hr_fs_name_len(fs.clone(), name.clone());
    if __len_s(&dir) > 0i64 {
    total = __add(total, __add(1i64, hr_fs_name_len(fs.clone(), dir.clone())));
}
;
    return total.clone()
}

fn hr_fs_check_name(mut fs: HrFs, mut dir: String, mut name: String, mut stem: String) -> HrNameCheck {
    return HrNameCheck { bad_cp: hr_fs_illegal_hit(fs.clone(), name.clone()), reserved: hr_fs_reserved_hit(fs.clone(), stem.clone()), name_len: hr_fs_name_len(fs.clone(), name.clone()), path_len: hr_fs_path_len(fs.clone(), dir.clone(), name.clone()), }
}

fn hr_spans_add(mut spans: Vec<HrSpan>, mut op: i64, mut text: String) -> Vec<HrSpan> {
    let mut out = spans.clone().clone().clone();
    if ((out).len() as i64) > 0i64 {
    let last = out[(__sub(((out).len() as i64), 1i64)) as usize].clone().clone();
    if last.op.clone() == op {
    let mut tmp: Vec<HrSpan> = Vec::new();
    let mut i = 0i64;
    while i < __sub(((out).len() as i64), 1i64) {
    tmp.push(out[(i) as usize].clone().clone());
    i = __add(i, 1i64);
}
    tmp.push(HrSpan { op: op.clone(), text: __strcat(&last.text.clone(), &text), });
    return tmp.clone().clone().clone()
}
;
}
;
    out.push(HrSpan { op: op.clone(), text: text.clone(), });
    return out.clone().clone().clone()
}

fn hr_diff_lcs_table(mut a: String, mut b: String) -> Vec<i64> {
    let n = __len_s(&a);
    let m = __len_s(&b);
    let mut t: Vec<i64> = Vec::new();
    let total = __mul((__add(n, 1i64)), (__add(m, 1i64)));
    let mut z = 0i64;
    while z < total {
    t.push(0i64);
    z = __add(z, 1i64);
}
    let mut r = __sub(n, 1i64);
    while r >= 0i64 {
    let mut c = __sub(m, 1i64);
    while c >= 0i64 {
    let idx = __add(__mul(r, (__add(m, 1i64))), c);
    let down = t[(__add(__mul((__add(r, 1i64)), (__add(m, 1i64))), c)) as usize].clone().clone();
    let right = t[(__add(__add(__mul(r, (__add(m, 1i64))), c), 1i64)) as usize].clone().clone();
    let diag = t[(__add(__add(__mul((__add(r, 1i64)), (__add(m, 1i64))), c), 1i64)) as usize].clone().clone();
    if __substr(&a, r, __add(r, 1i64)) == __substr(&b, c, __add(c, 1i64)) {
    t[(idx) as usize] = __add(diag, 1i64);
} else {
    if down >= right {
    t[(idx) as usize] = down.clone();
} else {
    t[(idx) as usize] = right.clone();
}
;
}
;
    c = __sub(c, 1i64);
}
    r = __sub(r, 1i64);
}
    return t.clone().clone().clone()
}

fn hr_diff_at(mut t: Vec<i64>, mut m: i64, mut r: i64, mut c: i64) -> i64 {
    return t[(__add(__mul(r, (__add(m, 1i64))), c)) as usize].clone().clone()
}

fn hr_diff(mut a: String, mut b: String) -> Vec<HrSpan> {
    let mut spans: Vec<HrSpan> = Vec::new();
    if a == b {
    spans.push(HrSpan { op: 0i64, text: a.clone(), });
    return spans.clone().clone().clone()
}
;
    let n = __len_s(&a);
    let m = __len_s(&b);
    let mut t = hr_diff_lcs_table(a.clone(), b.clone());
    let mut r = 0i64;
    let mut c = 0i64;
    while r < n && c < m {
    if __substr(&a, r, __add(r, 1i64)) == __substr(&b, c, __add(c, 1i64)) {
    spans = hr_spans_add(spans.clone().clone(), 0i64, __substr(&a, r, __add(r, 1i64)).clone());
    r = __add(r, 1i64);
    c = __add(c, 1i64);
} else if hr_diff_at(t.clone().clone(), m.clone(), __add(r, 1i64), c.clone()) >= hr_diff_at(t.clone().clone(), m.clone(), r.clone(), __add(c, 1i64)) {
    spans = hr_spans_add(spans.clone().clone(), 2i64, __substr(&a, r, __add(r, 1i64)).clone());
    r = __add(r, 1i64);
} else {
    spans = hr_spans_add(spans.clone().clone(), 1i64, __substr(&b, c, __add(c, 1i64)).clone());
    c = __add(c, 1i64);
}
;
}
    while r < n {
    spans = hr_spans_add(spans.clone().clone(), 2i64, __substr(&a, r, __add(r, 1i64)).clone());
    r = __add(r, 1i64);
}
    while c < m {
    spans = hr_spans_add(spans.clone().clone(), 1i64, __substr(&b, c, __add(c, 1i64)).clone());
    c = __add(c, 1i64);
}
    return spans.clone().clone().clone()
}

fn hr_scan_default_options() -> HrScanOptions {
    return HrScanOptions { recursive: false, max_depth: __neg(1i64), include_files: true, include_dirs: false, include_hidden: false, }
}

fn hr_join_path(mut dir: String, mut name: String, mut sep: String) -> String {
    if __len_s(&dir) == 0i64 {
    return name.clone().clone()
}
;
    let last = __substr(&dir, __sub(__len_s(&dir), 1i64), __len_s(&dir)).clone();
    if last == "/".to_string() || last == "\\".to_string() {
    return __strcat(&dir, &name)
}
;
    return __strcat(&__strcat(&dir, &sep), &name)
}

fn hr_make_entry(mut dir: String, mut name: String, mut sep: String) -> HrEntry {
    let path = hr_join_path(dir.clone(), name.clone(), sep.clone());
    let sp = hr_split_name(name.clone());
    let mut isdir = __is_dir(&path);
    let mut size = __neg(1i64);
    let mut mtime = __neg(1i64);
    if !(isdir) {
    size = __file_size(&path);
    mtime = __file_mtime(&path);
}
;
    return HrEntry { path: path.clone(), dir: dir.clone(), name: name.clone(), stem: sp.stem.clone(), ext: sp.ext.clone(), is_dir: isdir.clone(), size: size.clone(), mtime: mtime.clone(), }
}

fn hr_is_hidden(mut name: String) -> bool {
    if __len_s(&name) == 0i64 {
    return false
}
;
    return __substr(&name, 0i64, 1i64) == ".".to_string()
}

fn hr_scan_dir(mut out: Vec<HrEntry>, mut dir: String, mut opt: HrScanOptions, mut sep: String, mut depth: i64) -> Vec<HrEntry> {
    let mut acc = out.clone().clone().clone();
    let mut names = __file_list(&dir);
    let mut i = 0i64;
    while i < ((names).len() as i64) {
    let nm = names[(i) as usize].clone().clone();
    if !(opt.include_hidden.clone()) && hr_is_hidden(nm.clone()) {
    i = __add(i, 1i64);
    continue;
}
;
    let e = hr_make_entry(dir.clone(), nm.clone(), sep.clone());
    if e.is_dir.clone() {
    if opt.include_dirs.clone() {
    { let __pv = (e).clone(); __push(&mut acc, __pv) };
}
;
    if opt.recursive.clone() && (opt.max_depth.clone() < 0i64 || __add(depth, 1i64) <= opt.max_depth.clone()) {
    acc = hr_scan_dir(acc.clone().clone(), e.path.clone(), opt.clone(), sep.clone(), __add(depth, 1i64));
}
;
} else {
    if opt.include_files.clone() {
    { let __pv = (e).clone(); __push(&mut acc, __pv) };
}
;
}
;
    i = __add(i, 1i64);
}
    return acc.clone().clone().clone()
}

fn hr_scan_roots(mut roots: Vec<String>, mut opt: HrScanOptions, mut sep: String) -> Vec<HrEntry> {
    let mut acc: Vec<HrEntry> = Vec::new();
    let mut i = 0i64;
    while i < ((roots).len() as i64) {
    let root = roots[(i) as usize].clone().clone();
    if __is_dir(&root) {
    acc = hr_scan_dir(acc.clone().clone(), root.clone(), opt.clone(), sep.clone(), 0i64);
} else {
    if __file_exists(&root) {
    let d = hr_dir_of(root.clone(), sep.clone());
    let nm = hr_base_of(root.clone(), sep.clone());
    { let __pv = (hr_make_entry(d.clone(), nm.clone(), sep.clone())).clone(); __push(&mut acc, __pv) };
}
;
}
;
    i = __add(i, 1i64);
}
    return acc.clone().clone().clone()
}

fn hr_dir_of(mut p: String, mut sep: String) -> String {
    let mut last = __neg(1i64);
    let mut i = 0i64;
    while i < __len_s(&p) {
    let c = __substr(&p, i, __add(i, 1i64)).clone();
    if c == "/".to_string() || c == "\\".to_string() {
    last = i.clone();
}
;
    i = __add(i, 1i64);
}
    if last < 0i64 {
    return "".to_string()
}
;
    return __substr(&p, 0i64, last).clone()
}

fn hr_base_of(mut p: String, mut sep: String) -> String {
    let mut last = __neg(1i64);
    let mut i = 0i64;
    while i < __len_s(&p) {
    let c = __substr(&p, i, __add(i, 1i64)).clone();
    if c == "/".to_string() || c == "\\".to_string() {
    last = i.clone();
}
;
    i = __add(i, 1i64);
}
    return __substr(&p, __add(last, 1i64), __len_s(&p)).clone()
}

fn hr_bstr(mut body: __Map<__Val>, mut key: String, mut dft: String) -> String {
    return format!("{}", (body.get(&key).cloned().unwrap_or(__Val::from(dft))).__disp())
}

fn hr_bbool(mut body: __Map<__Val>, mut key: String, mut dft: bool) -> bool {
    let s = format!("{}", (body.get(&key).cloned().unwrap_or(__Val::from(dft))).__disp());
    if s == "true".to_string() {
    return true
}
;
    if s == "false".to_string() {
    return false
}
;
    return dft.clone()
}

fn hr_bint(mut body: __Map<__Val>, mut key: String, mut dft: i64) -> i64 {
    let s = format!("{}", (body.get(&key).cloned().unwrap_or(__Val::from(dft))).__disp());
    let v = hr_parse_int(s.clone());
    if v == __neg(1i64) && s != "-1".to_string() {
    return dft.clone()
}
;
    return v.clone()
}

fn hr_words(mut s: String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    let cp = s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    if hr_is_word_cp(cp.clone()) {
    cur.push_str(&__substr(&s, i, __add(i, 1i64)));;
} else {
    if __len_s(&cur) > 0i64 {
    out.push(cur.clone());
    cur = "".to_string();
}
;
}
;
    i = __add(i, 1i64);
}
    if __len_s(&cur) > 0i64 {
    { let __pv = (cur).clone(); __push(&mut out, __pv) };
}
;
    return out.clone().clone().clone()
}

fn hr_capitalize(mut s: String) -> String {
    if __len_s(&s) == 0i64 {
    return s.clone().clone()
}
;
    let first = hr_upper(__substr(&s, 0i64, 1i64).clone());
    return __strcat(&first, &hr_lower(__substr(&s, 1i64, __len_s(&s)).clone()))
}

fn hr_apply_trim(mut s: String, mut body: __Map<__Val>) -> String {
    let mut out = s.clone().clone();
    let do_ws = hr_bbool(body.clone().clone(), "whitespace".to_string(), true);
    let collapse = hr_bbool(body.clone().clone(), "collapse_spaces".to_string(), false);
    let chars = hr_bstr(body.clone().clone(), "chars".to_string(), "".to_string());
    if do_ws {
    out = out.trim().to_string();
}
;
    if __len_s(&chars) > 0i64 {
    let mut i = 0i64;
    while i < __len_s(&chars) {
    let c = __substr(&chars, i, __add(i, 1i64)).clone();
    while __len_s(&out) > 0i64 && __substr(&out, 0i64, 1i64) == c {
    out = __substr(&out, 1i64, __len_s(&out)).clone();
}
    while __len_s(&out) > 0i64 && __substr(&out, __sub(__len_s(&out), 1i64), __len_s(&out)) == c {
    out = __substr(&out, 0i64, __sub(__len_s(&out), 1i64)).clone();
}
    i = __add(i, 1i64);
}
}
;
    if collapse {
    let mut acc = "".to_string();
    let mut prev_space = false;
    let mut i = 0i64;
    while i < __len_s(&out) {
    let c = __substr(&out, i, __add(i, 1i64)).clone();
    let is_sp = c == " ".to_string() || c == "\n".to_string();
    if is_sp {
    if !(prev_space) {
    acc.push_str(&" ".to_string());;
}
;
} else {
    acc.push_str(&c);;
}
;
    prev_space = is_sp.clone();
    i = __add(i, 1i64);
}
    out = acc.trim().to_string();
}
;
    return out.clone().clone()
}

fn hr_apply_sanitise(mut s: String, mut body: __Map<__Val>, mut fs: HrFs) -> String {
    let mut out = s.clone().clone();
    let do_illegal = hr_bbool(body.clone().clone(), "illegal".to_string(), true);
    let collapse = hr_bbool(body.clone().clone(), "collapse_spaces".to_string(), false);
    let trim_dots = hr_bbool(body.clone().clone(), "trim_dots_spaces".to_string(), false);
    let replacement = hr_bstr(body.clone().clone(), "replacement".to_string(), "_".to_string());
    if do_illegal {
    let mut acc = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&out) {
    let cp = out.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    let mut bad = false;
    let mut j = 0i64;
    while j < __len_s(&fs.illegal) {
    if cp == fs.illegal.chars().nth((j) as usize).map(|c| c as i64).unwrap_or(0) {
    bad = true;
}
;
    j = __add(j, 1i64);
}
    if bad {
    acc.push_str(&replacement);;
} else {
    acc.push_str(&__substr(&out, i, __add(i, 1i64)));;
}
;
    i = __add(i, 1i64);
}
    out = acc.clone();
}
;
    if collapse {
    let mut acc = "".to_string();
    let mut prev_space = false;
    let mut i = 0i64;
    while i < __len_s(&out) {
    let c = __substr(&out, i, __add(i, 1i64)).clone();
    let is_sp = c == " ".to_string();
    if is_sp {
    if !(prev_space) {
    acc.push_str(&" ".to_string());;
}
;
} else {
    acc.push_str(&c);;
}
;
    prev_space = is_sp.clone();
    i = __add(i, 1i64);
}
    out = acc.clone();
}
;
    if trim_dots {
    out = out.trim().to_string();
    while __len_s(&out) > 0i64 && (__substr(&out, __sub(__len_s(&out), 1i64), __len_s(&out)) == ".".to_string()) {
    out = __substr(&out, 0i64, __sub(__len_s(&out), 1i64)).clone();
}
    while __len_s(&out) > 0i64 && __substr(&out, 0i64, 1i64) == ".".to_string() {
    out = __substr(&out, 1i64, __len_s(&out)).clone();
}
}
;
    return out.clone().clone()
}

fn hr_apply_body(mut rule: HrRule, mut target: String, mut ctx: HrCtx) -> Result<String, String> {
    let mut s = target.clone().clone();
    let kind = rule.kind.clone().clone();
    let mut body = rule.body.clone().clone();
    if kind == "replace".to_string() {
    let find = hr_bstr(body.clone().clone(), "find".to_string(), "".to_string());
    let with = hr_bstr(body.clone().clone(), "with".to_string(), "".to_string());
    let regex = hr_bbool(body.clone().clone(), "regex".to_string(), false);
    let cs = hr_bbool(body.clone().clone(), "case_sensitive".to_string(), false);
    let all = hr_bbool(body.clone().clone(), "all".to_string(), true);
    if __len_s(&find) == 0i64 {
    return Ok(s.clone())
}
;
    if regex {
    let pr = hr_re_compile(find.clone(), !(cs));
    match (pr).clone() { Ok(prog) => {  return hr_re_replace(prog.clone(), s.clone(), with.clone(), all.clone()) }, Err(e) => {  return Err(__strcat(&"正则错误: ".to_string(), &e)) }, };
}
;
    let pr = hr_re_compile(hr_escape_re(find.clone()), !(cs));
    match (pr).clone() { Ok(prog) => {  return hr_re_replace(prog.clone(), s.clone(), with.clone(), all.clone()) }, Err(e) => {  return Err(__strcat(&"正则错误: ".to_string(), &e)) }, };
}
;
    if kind == "case".to_string() {
    return Ok(hr_apply_case(s.clone(), hr_bstr(body.clone().clone(), "style".to_string(), "lower".to_string())))
}
;
    if kind == "insert".to_string() {
    let text = hr_bstr(body.clone().clone(), "text".to_string(), "".to_string());
    let at = hr_bstr(body.clone().clone(), "at".to_string(), "suffix".to_string());
    let v = hr_expand_tokens(text.clone(), s.clone(), s.clone(), "".to_string(), ctx.clone());
    let mut ins = "".to_string();
    match (v).clone() { Ok(x) => {  ins = x.clone(); }, Err(e) => {  return Err(e.clone()) }, };
    if at == "prefix".to_string() {
    return Ok(__strcat(&ins, &s))
}
;
    if at == "index".to_string() {
    let idx = hr_bint(body.clone().clone(), "index".to_string(), 0i64);
    if idx < 0i64 {
    if __add(__len_s(&s), idx) < 0i64 {
    return Ok(__strcat(&ins, &s))
}
;
    let cut = __add(__len_s(&s), idx);
    return Ok(__strcat(&__strcat(&__substr(&s, 0i64, cut), &ins), &__substr(&s, cut, __len_s(&s))))
}
;
    if idx >= __len_s(&s) {
    return Ok(__strcat(&s, &ins))
}
;
    return Ok(__strcat(&__strcat(&__substr(&s, 0i64, idx), &ins), &__substr(&s, idx, __len_s(&s))))
}
;
    if at == "before".to_string() || at == "after".to_string() {
    let marker = hr_bstr(body.clone().clone(), "marker".to_string(), "".to_string());
    if __len_s(&marker) == 0i64 {
    return Err("插入标记为空".to_string())
}
;
    let all = hr_bbool(body.clone().clone(), "all".to_string(), false);
    if at == "before".to_string() {
    if all {
    return Ok(hr_replace_all(s.clone(), marker.clone(), __strcat(&ins, &marker)))
}
;
    return Ok(hr_replace_first(s.clone(), marker.clone(), __strcat(&ins, &marker)))
}
;
    if all {
    return Ok(hr_replace_all(s.clone(), marker.clone(), __strcat(&marker, &ins)))
}
;
    return Ok(hr_replace_first(s.clone(), marker.clone(), __strcat(&marker, &ins)))
}
;
    return Ok(__strcat(&s, &ins))
}
;
    if kind == "remove".to_string() {
    let what = hr_bstr(body.clone().clone(), "what".to_string(), "chars".to_string());
    if what == "chars".to_string() {
    let chars = hr_bstr(body.clone().clone(), "chars".to_string(), "".to_string());
    let mut acc = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    let c = __substr(&s, i, __add(i, 1i64)).clone();
    if chars.contains(&c) {
} else {
    acc.push_str(&c);;
}
;
    i = __add(i, 1i64);
}
    return Ok(acc.clone())
}
;
    if what == "word".to_string() {
    let word = hr_bstr(body.clone().clone(), "word".to_string(), "".to_string());
    let all = hr_bbool(body.clone().clone(), "all".to_string(), true);
    if __len_s(&word) == 0i64 {
    return Ok(s.clone())
}
;
    if all {
    return Ok(hr_replace_all(s.clone(), word.clone(), "".to_string()))
}
;
    return Ok(hr_replace_first(s.clone(), word.clone(), "".to_string()))
}
;
    if what == "range".to_string() {
    let from = hr_bint(body.clone().clone(), "from".to_string(), 0i64);
    let to = hr_bint(body.clone().clone(), "to".to_string(), 0i64);
    let mut f = from.clone();
    let mut t = to.clone();
    if f < 0i64 {
    f = __add(__add(__len_s(&s), f), 1i64);
}
;
    if t < 0i64 {
    t = __add(__add(__len_s(&s), t), 1i64);
}
;
    if f < 1i64 {
    f = 1i64;
}
;
    if t > __len_s(&s) {
    t = __len_s(&s);
}
;
    if t < f {
    return Ok(s.clone())
}
;
    return Ok(__strcat(&__substr(&s, 0i64, __sub(f, 1i64)), &__substr(&s, t, __len_s(&s))))
}
;
    if what == "digits".to_string() {
    let mut acc = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&s) {
    let cp = s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    if !((cp >= 48i64 && cp <= 57i64)) {
    acc.push_str(&__substr(&s, i, __add(i, 1i64)));;
}
;
    i = __add(i, 1i64);
}
    return Ok(acc.clone())
}
;
    if what == "duplicates".to_string() {
    let text = hr_bstr(body.clone().clone(), "text".to_string(), "".to_string());
    if __len_s(&text) == 0i64 {
    return Ok(s.clone())
}
;
    let mut doubled = __strcat(&text, &text);
    let mut out = s.clone().clone();
    let mut guard = 0i64;
    while out.contains(&doubled) && guard < 1000i64 {
    out = hr_replace_all(out.clone(), doubled.clone(), text.clone());
    doubled.push_str(&text);;
    guard = __add(guard, 1i64);
}
    return Ok(out.clone())
}
;
    return Ok(s.clone())
}
;
    if kind == "trim".to_string() {
    return Ok(hr_apply_trim(s.clone(), body.clone().clone()))
}
;
    if kind == "extension".to_string() {
    let mode = hr_bstr(body.clone().clone(), "mode".to_string(), "lower".to_string());
    if mode == "lower".to_string() {
    return Ok(hr_lower(s.clone()))
}
;
    if mode == "upper".to_string() {
    return Ok(hr_upper(s.clone()))
}
;
    if mode == "remove".to_string() {
    return Ok("".to_string())
}
;
    if mode == "set".to_string() {
    return Ok(hr_bstr(body.clone().clone(), "ext".to_string(), "".to_string()))
}
;
    if mode == "fill".to_string() {
    if __len_s(&s) == 0i64 {
    return Ok(hr_bstr(body.clone().clone(), "ext".to_string(), "".to_string()))
}
;
    return Ok(s.clone())
}
;
    return Ok(s.clone())
}
;
    if kind == "sanitise".to_string() {
    return Ok(hr_apply_sanitise(s.clone(), body.clone().clone(), ctx.fs.clone()))
}
;
    return Err(__strcat(&__strcat(&"规则类型 ".to_string(), &kind), &" 需要调用方处理".to_string()))
}

fn hr_protect_ok(mut protect: Vec<String>, mut old: String, mut new: String) -> bool {
    let mut i = 0i64;
    while i < ((protect).len() as i64) {
    let p = protect[(i) as usize].clone().clone();
    if __len_s(&p) == 0i64 {
    i = __add(i, 1i64);
    continue;
}
;
    let mut star = __neg(1i64);
    let mut j = 0i64;
    while j < __len_s(&p) {
    if __substr(&p, j, __add(j, 1i64)) == "*".to_string() {
    star = j.clone();
}
;
    j = __add(j, 1i64);
}
    if star < 0i64 {
    if !(old.contains(&p)) {
    i = __add(i, 1i64);
    continue;
}
;
    if !(new.contains(&p)) {
    return false
}
;
} else {
    let pre = __substr(&p, 0i64, star).clone();
    let suf = __substr(&p, __add(star, 1i64), __len_s(&p)).clone();
    if __len_s(&pre) > 0i64 && !(old.contains(&pre)) {
    i = __add(i, 1i64);
    continue;
}
;
    if __len_s(&suf) > 0i64 && !(old.contains(&suf)) {
    i = __add(i, 1i64);
    continue;
}
;
    if __len_s(&pre) > 0i64 && !(new.contains(&pre)) {
    return false
}
;
    if __len_s(&suf) > 0i64 && !(new.contains(&suf)) {
    return false
}
;
}
;
    i = __add(i, 1i64);
}
    return true
}

fn hr_load_csv_map(mut path: String) -> Result<HrCsvMap, String> {
    let content = __read_file(&path);
    if __len_s(&content) >= 17i64 && __substr(&content, 0i64, 17i64) == "[read_file error:".to_string() {
    return Err(__strcat(&"CSV 文件无法读取: ".to_string(), &path))
}
;
    let mut keys: Vec<String> = Vec::new();
    let mut values: Vec<String> = Vec::new();
    let mut line_start = 0i64;
    let mut i = 0i64;
    while i <= __len_s(&content) {
    let at_end = i == __len_s(&content);
    if at_end || __substr(&content, i, __add(i, 1i64)) == "\n".to_string() {
    let mut line = __substr(&content, line_start, i).clone();
    if __len_s(&line) > 0i64 && __substr(&line, __sub(__len_s(&line), 1i64), __len_s(&line)) == "\r".to_string() {
    line = __substr(&line, 0i64, __sub(__len_s(&line), 1i64)).clone();
}
;
    if __len_s(&line) > 0i64 {
    let mut comma = __neg(1i64);
    let mut j = 0i64;
    while j < __len_s(&line) {
    if __substr(&line, j, __add(j, 1i64)) == ",".to_string() {
    comma = j.clone();
}
;
    j = __add(j, 1i64);
}
    if comma >= 0i64 {
    keys.push(__substr(&line, 0i64, comma).clone());
    { let __pv = (__substr(&line, __add(comma, 1i64), __len_s(&line))).clone(); __push(&mut values, __pv) };
}
;
}
;
    line_start = __add(i, 1i64);
}
;
    i = __add(i, 1i64);
}
    return Ok(HrCsvMap { keys: keys.clone(), values: values.clone(), })
}

fn hr_eval_token(mut key: String, mut fmt: String, mut name: String, mut stem: String, mut ext: String, mut ctx: HrCtx) -> Result<String, String> {
    if key == "name".to_string() {
    return Ok(name.clone())
}
;
    if key == "stem".to_string() {
    return Ok(stem.clone())
}
;
    if key == "ext".to_string() {
    return Ok(ext.clone())
}
;
    if key == "parent".to_string() {
    let mut last = __neg(1i64);
    let mut i = 0i64;
    while i < __len_s(&ctx.dir) {
    let c = __substr(&ctx.dir, i, __add(i, 1i64)).clone();
    if c == "/".to_string() || c == "\\".to_string() {
    last = i.clone();
}
;
    i = __add(i, 1i64);
}
    return Ok(__substr(&ctx.dir, __add(last, 1i64), __len_s(&ctx.dir)).clone())
}
;
    if key == "counter".to_string() {
    if __len_s(&fmt) > 0i64 {
    let w = hr_parse_int(fmt.clone());
    if w > 0i64 {
    return Ok(hr_pad_int(ctx.index.clone(), w.clone()))
}
;
}
;
    return Ok(format!("{}", (ctx.index.clone()).__disp()))
}
;
    if key == "n".to_string() {
    let range = fmt.clone().clone();
    let mut dots = __neg(1i64);
    let mut i = 0i64;
    while __add(i, 1i64) < __len_s(&range) {
    if __substr(&range, i, __add(i, 2i64)) == "..".to_string() {
    dots = i.clone();
    i = __len_s(&range);
} else {
    i = __add(i, 1i64);
}
;
}
    if dots < 0i64 {
    return Err("%n 需要 a..b 格式".to_string())
}
;
    let a = hr_parse_int(__substr(&range, 0i64, dots).clone());
    let b = hr_parse_int(__substr(&range, __add(dots, 2i64), __len_s(&range)).clone());
    if a <= 0i64 || b < a {
    return Err("%n 区间非法".to_string())
}
;
    if b > __len_s(&name) {
    return Err("%n 区间越界".to_string())
}
;
    return Ok(__substr(&name, __sub(a, 1i64), b).clone())
}
;
    if key == "size".to_string() {
    let path = hr_join_path(ctx.dir.clone(), name.clone(), ctx.sep.clone());
    let sz = __file_size(&path);
    if sz < 0i64 {
    return Err("无法读取文件大小".to_string())
}
;
    return Ok(format!("{}", (sz).__disp()))
}
;
    if key == "mtime".to_string() {
    let path = hr_join_path(ctx.dir.clone(), name.clone(), ctx.sep.clone());
    let mt = __file_mtime(&path);
    if mt < 0i64 {
    return Err("无法读取修改时间".to_string())
}
;
    return Ok(hr_fmt_epoch(mt.clone(), fmt.clone()))
}
;
    if key == "hash".to_string() {
    let path = hr_join_path(ctx.dir.clone(), name.clone(), ctx.sep.clone());
    if fmt == "crc32".to_string() {
    let mut b = __read_bytes(&path);
    if ((b).len() as i64) == 0i64 {
    return Err("无法读取文件内容".to_string())
}
;
    return Ok(hr_crc32_bytes(b.clone().clone()))
}
;
    return Err(__strcat(&"未知哈希算法: ".to_string(), &fmt))
}
;
    if key == "exif".to_string() {
    let path = hr_join_path(ctx.dir.clone(), name.clone(), ctx.sep.clone());
    let r = hr_exif_get(path.clone(), fmt.clone());
    match (r).clone() { Some(v) => {  return Ok(v.clone()) }, None => {  return Err(__strcat(&"EXIF 缺值: ".to_string(), &fmt)) }, };
}
;
    if key == "id3".to_string() {
    let path = hr_join_path(ctx.dir.clone(), name.clone(), ctx.sep.clone());
    let r = hr_id3_get(path.clone(), fmt.clone());
    match (r).clone() { Some(v) => {  return Ok(v.clone()) }, None => {  return Err(__strcat(&"ID3 缺值: ".to_string(), &fmt)) }, };
}
;
    return Err(format!("未知 token %{}%", (key).__disp()))
}

fn hr_pad2(mut n: i64) -> String {
    if n < 10i64 {
    return __strcat(&"0".to_string(), &format!("{}", (n).__disp()))
}
;
    return format!("{}", (n).__disp())
}

fn hr_epoch_parts(mut secs: i64) -> __Map<__Val> {
    let mut z = __div(secs, 86400i64);
    let rem = __rem(secs, 86400i64);
    let H = __div(rem, 3600i64);
    let M = __div((__rem(rem, 3600i64)), 60i64);
    let S = __rem(rem, 60i64);
    z = __add(z, 719468i64);
    let era = __div(z, 146097i64);
    let doe = __sub(z, __mul(era, 146097i64));
    let yoe = __div((__sub(__add(__sub(doe, __div(doe, 1460i64)), __div(doe, 36524i64)), __div(doe, 146096i64))), 365i64);
    let mut y = __add(yoe, __mul(era, 400i64));
    let doy = __sub(doe, (__sub(__add(__mul(365i64, yoe), __div(yoe, 4i64)), __div(yoe, 100i64))));
    let mp = __div((__add(__mul(5i64, doy), 2i64)), 153i64);
    let d = __add(__sub(doy, __div((__add(__mul(153i64, mp), 2i64)), 5i64)), 1i64);
    let mut m = __add(mp, 3i64);
    if mp >= 10i64 {
    m = __sub(mp, 9i64);
}
;
    if m <= 2i64 {
    y = __add(y, 1i64);
}
;
    let mut out = __Map::new();
    out.insert("y".to_string().clone(), (y).clone());
    out.insert("m".to_string().clone(), (m).clone());
    out.insert("d".to_string().clone(), (d).clone());
    out.insert("H".to_string().clone(), (H).clone());
    out.insert("M".to_string().clone(), (M).clone());
    out.insert("S".to_string().clone(), (S).clone());
    return __m_dyn(out.clone().clone().clone())
}

fn hr_fmt_epoch(mut secs: i64, mut fmt: String) -> String {
    let mut p = hr_epoch_parts(secs.clone());
    let y = p.get(&"y".to_string()).cloned().unwrap_or(__Val::from(0i64));
    let mo = p.get(&"m".to_string()).cloned().unwrap_or(__Val::from(1i64));
    let d = p.get(&"d".to_string()).cloned().unwrap_or(__Val::from(1i64));
    let H = p.get(&"H".to_string()).cloned().unwrap_or(__Val::from(0i64));
    let M = p.get(&"M".to_string()).cloned().unwrap_or(__Val::from(0i64));
    let S = p.get(&"S".to_string()).cloned().unwrap_or(__Val::from(0i64));
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&fmt) {
    let c = __substr(&fmt, i, __add(i, 1i64)).clone();
    if c == "Y".to_string() {
    let mut ys = format!("{}", (y).__disp());
    while __len_s(&ys) < 4i64 {
    ys = __strcat(&"0".to_string(), &ys);
}
    out.push_str(&ys);;
} else if c == "m".to_string() {
    out.push_str(&hr_pad2(__ck_i(mo.clone())));;
} else if c == "d".to_string() {
    out.push_str(&hr_pad2(__ck_i(d.clone())));;
} else if c == "H".to_string() {
    out.push_str(&hr_pad2(__ck_i(H.clone())));;
} else if c == "M".to_string() {
    out.push_str(&hr_pad2(__ck_i(M.clone())));;
} else if c == "S".to_string() {
    out.push_str(&hr_pad2(__ck_i(S.clone())));;
} else {
    out.push_str(&c);;
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}

fn hr_crc32_bytes(mut b: Vec<i64>) -> String {
    let mut table: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < 256i64 {
    let mut c = i.clone();
    let mut k = 0i64;
    while k < 8i64 {
    if __rem(c, 2i64) == 1i64 {
    c = hr_xor32(3988292384i64, __div(c, 2i64));
} else {
    c = __div(c, 2i64);
}
;
    k = __add(k, 1i64);
}
    table.push(c.clone());
    i = __add(i, 1i64);
}
    let mut crc = 4294967295i64;
    let mut j = 0i64;
    while j < ((b).len() as i64) {
    let idx = hr_xor32(__rem(crc, 256i64), __rem(b[(j) as usize].clone(), 256i64));
    crc = __div(crc, 256i64);
    crc = hr_xor32(crc.clone(), table[(idx) as usize].clone());
    j = __add(j, 1i64);
}
    let v = hr_xor32(crc.clone(), 4294967295i64);
    let mut hex = "0123456789abcdef".to_string();
    let mut out = "".to_string();
    let mut shift = 28i64;
    while shift >= 0i64 {
    let d = __rem((__div(v, hr_pow2(shift.clone()))), 16i64);
    out.push_str(&__substr(&hex, d, __add(d, 1i64)));;
    shift = __sub(shift, 4i64);
}
    return out.clone().clone()
}

fn hr_expand_tokens(mut template: String, mut name: String, mut stem: String, mut ext: String, mut ctx: HrCtx) -> Result<String, String> {
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < __len_s(&template) {
    let c = __substr(&template, i, __add(i, 1i64)).clone();
    if c == "%".to_string() {
    let mut j = __add(i, 1i64);
    let mut close = __neg(1i64);
    while j < __len_s(&template) {
    if __substr(&template, j, __add(j, 1i64)) == "%".to_string() {
    close = j.clone();
}
;
    j = __add(j, 1i64);
    if close >= 0i64 {
    j = __len_s(&template);
}
;
}
    if close < 0i64 {
    return Err("token 缺少闭合 %".to_string())
}
;
    let inner = __substr(&template, __add(i, 1i64), close).clone();
    let mut colon = __neg(1i64);
    let mut k = 0i64;
    while k < __len_s(&inner) {
    if __substr(&inner, k, __add(k, 1i64)) == ":".to_string() {
    colon = k.clone();
    k = __len_s(&inner);
} else {
    k = __add(k, 1i64);
}
;
}
    let mut key = inner.clone().clone();
    let mut fmt = "".to_string();
    if colon >= 0i64 {
    key = __substr(&inner, 0i64, colon).clone();
    fmt = __substr(&inner, __add(colon, 1i64), __len_s(&inner)).clone();
}
;
    let v = hr_eval_token(key.clone(), fmt.clone(), name.clone(), stem.clone(), ext.clone(), ctx.clone());
    let mut vv = "".to_string();
    match (v).clone() { Ok(x) => {  vv = x.clone(); }, Err(e) => {  return Err(e.clone()) }, };
    out.push_str(&vv);;
    i = __add(close, 1i64);
} else {
    out.push_str(&c);;
    i = __add(i, 1i64);
}
;
}
    return Ok(out.clone())
}

fn hr_xor32(mut a: i64, mut b: i64) -> i64 {
    let mut out = 0i64;
    let mut p = 1i64;
    let mut i = 0i64;
    while i < 32i64 {
    let ba = __rem((__div(a, p)), 2i64);
    let bb = __rem((__div(b, p)), 2i64);
    if ba != bb {
    out = __add(out, p);
}
;
    p = __mul(p, 2i64);
    i = __add(i, 1i64);
}
    return out.clone()
}

fn hr_crc32(mut s: String) -> String {
    let mut table: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < 256i64 {
    let mut c = i.clone();
    let mut k = 0i64;
    while k < 8i64 {
    if __rem(c, 2i64) == 1i64 {
    c = hr_xor32(3988292384i64, __div(c, 2i64));
} else {
    c = __div(c, 2i64);
}
;
    k = __add(k, 1i64);
}
    table.push(c.clone());
    i = __add(i, 1i64);
}
    let mut crc = 4294967295i64;
    let mut j = 0i64;
    while j < __len_s(&s) {
    let idx = hr_xor32(__rem(crc, 256i64), __rem(s.chars().nth((j) as usize).map(|c| c as i64).unwrap_or(0), 256i64));
    crc = __div(crc, 256i64);
    crc = hr_xor32(crc.clone(), table[(idx) as usize].clone());
    j = __add(j, 1i64);
}
    let v = hr_xor32(crc.clone(), 4294967295i64);
    let mut hex = "0123456789abcdef".to_string();
    let mut out = "".to_string();
    let mut shift = 28i64;
    while shift >= 0i64 {
    let d = __rem((__div(v, hr_pow2(shift.clone()))), 16i64);
    out.push_str(&__substr(&hex, d, __add(d, 1i64)));;
    shift = __sub(shift, 4i64);
}
    return out.clone().clone()
}

fn hr_pow2(mut e: i64) -> i64 {
    let mut v = 1i64;
    let mut i = 0i64;
    while i < e {
    v = __mul(v, 2i64);
    i = __add(i, 1i64);
}
    return v.clone()
}

fn hr_is_word_cp(mut cp: i64) -> bool {
    return (cp >= 48i64 && cp <= 57i64) || (cp >= 65i64 && cp <= 90i64) || (cp >= 97i64 && cp <= 122i64) || cp >= 128i64
}

fn hr_apply_case(mut s: String, mut style: String) -> String {
    if style == "upper".to_string() {
    return hr_upper(s.clone())
}
;
    if style == "title".to_string() {
    let mut out = "".to_string();
    let mut i = 0i64;
    let mut prev_word = false;
    while i < __len_s(&s) {
    let cp = s.chars().nth((i) as usize).map(|c| c as i64).unwrap_or(0);
    let cw = hr_is_word_cp(cp.clone());
    if cw && !(prev_word) {
    out.push_str(&hr_upper(__substr(&s, i, __add(i, 1i64)).clone()));;
} else {
    out.push_str(&__substr(&s, i, __add(i, 1i64)));;
}
;
    prev_word = cw.clone();
    i = __add(i, 1i64);
}
    return out.clone().clone()
}
;
    if style == "sentence".to_string() {
    if __len_s(&s) == 0i64 {
    return s.clone().clone()
}
;
    return __strcat(&hr_upper(__substr(&s, 0i64, 1i64).clone()), &hr_lower(__substr(&s, 1i64, __len_s(&s)).clone()))
}
;
    if style == "camel".to_string() || style == "pascal".to_string() || style == "snake".to_string() || style == "kebab".to_string() {
    let mut words = hr_words(s.clone());
    let mut out = "".to_string();
    let mut i = 0i64;
    while i < ((words).len() as i64) {
    let w = hr_lower(words[(i) as usize].clone());
    if style == "snake".to_string() {
    if i > 0i64 {
    out.push_str(&"_".to_string());;
}
;
    out.push_str(&w);;
} else if style == "kebab".to_string() {
    if i > 0i64 {
    out.push_str(&"-".to_string());;
}
;
    out.push_str(&w);;
} else if style == "camel".to_string() {
    if i == 0i64 {
    out.push_str(&w);;
} else {
    out.push_str(&hr_capitalize(w.clone()));;
}
;
} else {
    out.push_str(&hr_capitalize(w.clone()));;
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone()
}
;
    return hr_lower(s.clone())
}

fn hr_number_counters(mut entries: Vec<HrEntry>, mut body: __Map<__Val>) -> Vec<i64> {
    let sort = hr_bstr(body.clone().clone(), "sort".to_string(), "scan".to_string());
    let desc = hr_bbool(body.clone().clone(), "descending".to_string(), false);
    let reset = hr_bbool(body.clone().clone(), "reset_per_folder".to_string(), false);
    let start = hr_bint(body.clone().clone(), "start".to_string(), 1i64);
    let step = hr_bint(body.clone().clone(), "step".to_string(), 1i64);
    let mut order: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < ((entries).len() as i64) {
    order.push(i.clone());
    i = __add(i, 1i64);
}
    let mut a = 0i64;
    while a < ((order).len() as i64) {
    let mut b = __add(a, 1i64);
    let mut best = a.clone();
    while b < ((order).len() as i64) {
    let x = order[(b) as usize].clone().clone();
    let y = order[(best) as usize].clone().clone();
    let mut less = false;
    if sort == "name".to_string() {
    less = entries[(x) as usize].clone().name.clone() < entries[(y) as usize].clone().name.clone();
} else if sort == "size".to_string() {
    less = entries[(x) as usize].clone().size.clone() < entries[(y) as usize].clone().size.clone();
} else if sort == "mtime".to_string() {
    less = entries[(x) as usize].clone().mtime.clone() < entries[(y) as usize].clone().mtime.clone();
}
;
    if less {
    best = b.clone();
}
;
    b = __add(b, 1i64);
}
    let tmp = order[(a) as usize].clone().clone();
    let mut t2 = order.clone().clone().clone();
    t2[(a) as usize] = order[(best) as usize].clone().clone();
    t2[(best) as usize] = tmp.clone();
    order = t2.clone();
    a = __add(a, 1i64);
}
    if desc {
    let mut rev: Vec<i64> = Vec::new();
    let mut q = __sub(((order).len() as i64), 1i64);
    while q >= 0i64 {
    rev.push(order[(q) as usize].clone().clone());
    q = __sub(q, 1i64);
}
    order = rev.clone();
}
;
    let mut counters: Vec<i64> = Vec::new();
    let mut z = 0i64;
    while z < ((entries).len() as i64) {
    counters.push(0i64);
    z = __add(z, 1i64);
}
    let mut idx = 0i64;
    let mut k = 0i64;
    while k < ((order).len() as i64) {
    let ei = order[(k) as usize].clone().clone();
    if reset && k > 0i64 {
    if entries[(ei) as usize].clone().dir.clone() != entries[(order[(__sub(k, 1i64)) as usize].clone()) as usize].clone().dir.clone() {
    idx = 0i64;
}
;
}
;
    counters[(ei) as usize] = __add(start, __mul(idx, step));
    idx = __add(idx, 1i64);
    k = __add(k, 1i64);
}
    return counters.clone().clone().clone()
}

fn hr_apply_rule_to_name(mut rule: HrRule, mut name: String, mut ctx: HrCtx, mut counter: i64) -> Result<String, String> {
    let mut rc2 = ctx.clone();
    rc2.index = counter.clone();
    rc2.folder_index = counter.clone();
    let sp = hr_split_name(name.clone());
    let kind = rule.kind.clone().clone();
    if kind == "jscript".to_string() {
    return Ok(name.clone())
}
;
    if kind == "template".to_string() {
    let tpl = hr_bstr(rule.body.clone(), "template".to_string(), "".to_string());
    if __len_s(&tpl) == 0i64 {
    return Ok(name.clone())
}
;
    return hr_expand_tokens(tpl.clone(), name.clone(), sp.stem.clone(), sp.ext.clone(), rc2.clone())
}
;
    if kind == "csv_map".to_string() || kind == "move_into".to_string() {
    return Ok(name.clone())
}
;
    if kind == "script".to_string() {
    return Ok(name.clone())
}
;
    if kind == "number".to_string() {
    let pad = hr_bint(rule.body.clone(), "pad".to_string(), 1i64);
    let text = hr_pad_int(counter.clone(), pad.clone());
    let at = hr_bstr(rule.body.clone(), "at".to_string(), "suffix".to_string());
    if at == "prefix".to_string() {
    return Ok(__strcat(&text, &name))
}
;
    if at == "index".to_string() {
    let idx = hr_bint(rule.body.clone(), "index".to_string(), 0i64);
    if idx >= __len_s(&name) {
    return Ok(__strcat(&name, &text))
}
;
    if idx < 0i64 {
    let cut = __add(__len_s(&name), idx);
    if cut < 0i64 {
    return Ok(__strcat(&text, &name))
}
;
    return Ok(__strcat(&__strcat(&__substr(&name, 0i64, cut), &text), &__substr(&name, cut, __len_s(&name))))
}
;
    return Ok(__strcat(&__strcat(&__substr(&name, 0i64, idx), &text), &__substr(&name, idx, __len_s(&name))))
}
;
    let spn = hr_split_name(name.clone());
    if __len_s(&spn.ext) > 0i64 {
    return Ok(__strcat(&__strcat(&__strcat(&spn.stem.clone(), &text), &".".to_string()), &spn.ext.clone()))
}
;
    return Ok(__strcat(&name, &text))
}
;
    let mut new_stem = sp.stem.clone().clone();
    let mut new_ext = sp.ext.clone().clone();
    if rule.scope_stem.clone() {
    let r = hr_apply_body(rule.clone(), sp.stem.clone(), rc2.clone());
    match (r).clone() { Ok(v) => {  new_stem = v.clone(); }, Err(e) => {  return Err(e.clone()) }, };
}
;
    if rule.scope_ext.clone() {
    let r2 = hr_apply_body(rule.clone(), sp.ext.clone(), rc2.clone());
    match (r2).clone() { Ok(v) => {  new_ext = v.clone(); }, Err(e) => {  return Err(e.clone()) }, };
}
;
    if __len_s(&new_ext) > 0i64 {
    return Ok(__strcat(&__strcat(&new_stem, &".".to_string()), &new_ext))
}
;
    return Ok(new_stem.clone())
}

fn hr_build_plan(mut entries: Vec<HrEntry>, mut rules: Vec<HrRule>, mut fs: HrFs, mut sep: String) -> Vec<HrPlanRow> {
    let mut none: Vec<i64> = Vec::new();
    return hr_build_plan_x(entries.clone().clone(), rules.clone().clone(), fs.clone(), sep.clone(), none.clone().clone())
}

fn hr_build_plan_x(mut entries: Vec<HrEntry>, mut rules: Vec<HrRule>, mut fs: HrFs, mut sep: String, mut excluded: Vec<i64>) -> Vec<HrPlanRow> {
    let mut no_ov: __Map<__Val> = __Map::<__Val>::new();
    return hr_build_plan_ov(entries.clone().clone(), rules.clone().clone(), fs.clone(), sep.clone(), excluded.clone().clone(), no_ov.clone().clone())
}

fn hr_build_plan_ov(mut entries: Vec<HrEntry>, mut rules: Vec<HrRule>, mut fs: HrFs, mut sep: String, mut excluded: Vec<i64>, mut overrides: __Map<__Val>) -> Vec<HrPlanRow> {
    let mut no_names: Vec<String> = Vec::new();
    let mut names = hr_plan_apply_rules(entries.clone().clone(), rules.clone().clone(), fs.clone(), sep.clone(), no_names.clone().clone(), no_names.clone().clone());
    return hr_plan_assemble(entries.clone().clone(), names.clone().clone(), fs.clone(), sep.clone(), excluded.clone().clone(), overrides.clone().clone())
}

fn hr_plan_apply_rules(mut entries: Vec<HrEntry>, mut rules: Vec<HrRule>, mut fs: HrFs, mut sep: String, mut starts: Vec<String>, mut start_dirs: Vec<String>) -> Vec<HrPlanName> {
    let mut num_counters: Vec<Vec<i64>> = Vec::new();
    let mut ri = 0i64;
    while ri < ((rules).len() as i64) {
    if rules[(ri) as usize].clone().kind.clone() == "number".to_string() {
    { let __pv = (hr_number_counters(entries.clone().clone(), rules[(ri) as usize].clone().body.clone())).clone(); __push(&mut num_counters, __pv) };
} else {
    { let __pv = (Vec::new()).clone(); __push(&mut num_counters, __pv) };
}
;
    ri = __add(ri, 1i64);
}
    let mut csv_tables: Vec<HrCsvMap> = Vec::new();
    let mut csv_ok: Vec<bool> = Vec::new();
    ri = 0i64;
    while ri < ((rules).len() as i64) {
    if rules[(ri) as usize].clone().kind.clone() == "csv_map".to_string() {
    let path = hr_bstr(rules[(ri) as usize].clone().body.clone(), "path".to_string(), "".to_string());
    let r = hr_load_csv_map(path.clone());
    let mut tbl = HrCsvMap { keys: Vec::new(), values: Vec::new(), };
    let mut ok = false;
    match (r).clone() { Ok(m) => {  tbl = m.clone();
ok = true; }, Err(e) => {  ok = false; }, };
    csv_tables.push(tbl.clone());
    { let __pv = (ok).clone(); __push(&mut csv_ok, __pv) };
} else {
    csv_tables.push(HrCsvMap { keys: Vec::new(), values: Vec::new(), });
    { let __pv = (false).clone(); __push(&mut csv_ok, __pv) };
}
;
    ri = __add(ri, 1i64);
}
    let mut script_tables: Vec<Vec<String>> = Vec::new();
    ri = 0i64;
    while ri < ((rules).len() as i64) {
    if rules[(ri) as usize].clone().kind.clone() == "script".to_string() && rules[(ri) as usize].clone().enabled.clone() {
    let cfg2 = hr_script_cfg(rules[(ri) as usize].clone().body.clone());
    let mut tbl: Vec<String> = Vec::new();
    if __len_s(&cfg2.script_path) > 0i64 {
    let mut names: Vec<String> = Vec::new();
    let mut dirs: Vec<String> = Vec::new();
    let mut exts: Vec<String> = Vec::new();
    let mut idxs: Vec<i64> = Vec::new();
    let mut ei = 0i64;
    while ei < ((entries).len() as i64) {
    let e2 = entries[(ei) as usize].clone().clone();
    let spn2 = hr_split_name(e2.name.clone());
    names.push(e2.name.clone().clone());
    dirs.push(e2.dir.clone().clone());
    exts.push(spn2.ext.clone().clone());
    idxs.push(__add(ei, 1i64));
    ei = __add(ei, 1i64);
}
    let r2 = hr_script_batch(cfg2.clone(), names.clone().clone(), dirs.clone().clone(), exts.clone().clone(), idxs.clone().clone());
    match (r2).clone() { Ok(v) => {  tbl = v.clone(); }, Err(e) => {  tbl = Vec::new(); }, };
}
;
    { let __pv = (tbl.clone()).clone(); __push(&mut script_tables, __pv) };
} else {
    { let __pv = (Vec::new()).clone(); __push(&mut script_tables, __pv) };
}
;
    ri = __add(ri, 1i64);
}
    let mut out: Vec<HrPlanName> = Vec::new();
    let mut i = 0i64;
    while i < ((entries).len() as i64) {
    let e = entries[(i) as usize].clone().clone();
    let mut name = e.name.clone().clone();
    if ((starts).len() as i64) > i {
    if __len_s(&starts[(i) as usize]) > 0i64 {
    name = starts[(i) as usize].clone().clone();
}
;
}
;
    let mut to_dir = e.dir.clone().clone();
    if ((start_dirs).len() as i64) > i {
    if __len_s(&start_dirs[(i) as usize]) > 0i64 {
    to_dir = start_dirs[(i) as usize].clone().clone();
}
;
}
;
    let mut row_err = "".to_string();
    let mut row_err_rule = "".to_string();
    ri = 0i64;
    while ri < ((rules).len() as i64) {
    let rule = rules[(ri) as usize].clone().clone();
    if !(rule.enabled.clone()) {
    ri = __add(ri, 1i64);
    continue;
}
;
    if rule.kind.clone() == "script".to_string() {
    if ((script_tables[(ri) as usize]).len() as i64) > i {
    let v = script_tables[(ri) as usize][(i) as usize].clone().clone();
    if __len_s(&v) > 0i64 {
    name = v.clone();
}
;
}
;
    ri = __add(ri, 1i64);
    continue;
}
;
    let mut ctx = HrCtx { index: 0i64, folder_index: 0i64, dir: e.dir.clone(), sep: sep.clone(), fs: fs.clone(), };
    let mut counter = __add(i, 1i64);
    if ((num_counters[(ri) as usize]).len() as i64) > i {
    counter = num_counters[(ri) as usize][(i) as usize].clone().clone();
}
;
    ctx.index = counter.clone();
    ctx.folder_index = counter.clone();
    let r = hr_apply_rule_to_name(rule.clone(), name.clone(), ctx.clone(), counter.clone());
    let mut nn = "".to_string();
    match (r).clone() { Ok(v) => {  nn = v.clone(); }, Err(e2) => {  row_err = e2.clone();
row_err_rule = rule.kind.clone().clone();
ri = ((rules).len() as i64);
continue; }, };
    if rule.kind.clone() == "move_into".to_string() {
    let tpl = hr_bstr(rule.body.clone(), "template".to_string(), "".to_string());
    let mut sub = "".to_string();
    let mut sp = hr_split_name(name.clone());
    let v = hr_expand_tokens(tpl.clone(), name.clone(), sp.stem.clone(), sp.ext.clone(), ctx.clone());
    match (v).clone() { Ok(x) => {  sub = x.clone(); }, Err(e3) => {  row_err = e3.clone();
row_err_rule = "move_into".to_string();
ri = ((rules).len() as i64);
continue; }, };
    if __substr(&sub, 0i64, 1i64) == "/".to_string() || __substr(&sub, 0i64, 1i64) == "\\".to_string() {
    row_err = "move_into 模板不允许绝对路径".to_string();
    row_err_rule = "move_into".to_string();
    ri = ((rules).len() as i64);
    continue;
}
;
    if sub.contains(&"..".to_string()) {
    row_err = "move_into 模板不允许 ..".to_string();
    row_err_rule = "move_into".to_string();
    ri = ((rules).len() as i64);
    continue;
}
;
    to_dir = hr_join_path(e.dir.clone(), sub.clone(), sep.clone());
}
;
    if rule.kind.clone() == "csv_map".to_string() {
    if !(csv_ok[(ri) as usize].clone()) {
    row_err = "CSV 文件无法读取".to_string();
    row_err_rule = "csv_map".to_string();
    ri = ((rules).len() as i64);
    continue;
}
;
    let full = hr_bbool(rule.body.clone(), "match_full_name".to_string(), false);
    let key = hr_bstr(rule.body.clone(), "_key".to_string(), "".to_string());
    let mut look = name.clone().clone();
    if full {
    look = hr_join_path(e.dir.clone(), name.clone(), sep.clone());
}
;
    let mut found = "".to_string();
    let mut t = 0i64;
    while t < ((csv_tables[(ri) as usize].keys).len() as i64) {
    let k2 = csv_tables[(ri) as usize].keys[(t) as usize].clone().clone();
    let mut hit = k2 == look;
    if fs.case_insensitive.clone() && !(full) {
    hit = hr_eq_ci(k2.clone(), look.clone());
}
;
    if hit {
    found = csv_tables[(ri) as usize].values[(t) as usize].clone().clone();
    t = ((csv_tables[(ri) as usize].keys).len() as i64);
} else {
    t = __add(t, 1i64);
}
;
}
    if __len_s(&found) > 0i64 {
    nn = found.clone();
} else {
    nn = name.clone();
}
;
}
;
    if ((rule.protect).len() as i64) > 0i64 {
    if !(hr_protect_ok(rule.protect.clone(), name.clone(), nn.clone())) {
    row_err = "保护名单被破坏".to_string();
    row_err_rule = rule.kind.clone().clone();
    ri = ((rules).len() as i64);
    continue;
}
;
}
;
    name = nn.clone();
    ri = __add(ri, 1i64);
}
    out.push(HrPlanName { name: name.clone(), to_dir: to_dir.clone(), err: row_err.clone(), err_rule: row_err_rule.clone(), });
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_plan_assemble(mut entries: Vec<HrEntry>, mut names: Vec<HrPlanName>, mut fs: HrFs, mut sep: String, mut excluded: Vec<i64>, mut overrides: __Map<__Val>) -> Vec<HrPlanRow> {
    let mut rows: Vec<HrPlanRow> = Vec::new();
    let mut i = 0i64;
    while i < ((entries).len() as i64) {
    let e = entries[(i) as usize].clone().clone();
    let mut name = e.name.clone().clone();
    let mut to_dir = e.dir.clone().clone();
    let mut row_err = "".to_string();
    let mut row_err_rule = "".to_string();
    if ((names).len() as i64) > i {
    name = names[(i) as usize].clone().name.clone().clone();
    to_dir = names[(i) as usize].clone().to_dir.clone().clone();
    row_err = names[(i) as usize].clone().err.clone().clone();
    row_err_rule = names[(i) as usize].clone().err_rule.clone().clone();
}
;
    let mut override_to = "".to_string();
    let ov = overrides.get(&e.path.clone()).cloned();
    match (ov).clone() { Some(v) => {  let vv = format!("{}", (v).__disp());
if __len_s(&vv) > 0i64 && vv != name {
    name = vv.clone();
    override_to = vv.clone();
}
; }, None => {   }, };
    let mut status = "ok".to_string();
    let mut detail = "".to_string();
    let mut two_phase = false;
    let mut moved = to_dir != e.dir.clone();
    if __len_s(&row_err) > 0i64 {
    status = "invalid".to_string();
    detail = row_err.clone();
} else if name == e.name.clone() && !(moved) {
    status = "unchanged".to_string();
} else {
    let sp2 = hr_split_name(name.clone());
    let chk = hr_fs_check_name(fs.clone(), to_dir.clone(), name.clone(), sp2.stem.clone());
    if chk.bad_cp.clone() >= 0i64 {
    status = "invalid".to_string();
    detail = __strcat(&"非法字符: ".to_string(), &hr_cp_display(chk.bad_cp.clone()));
} else if __len_s(&chk.reserved) > 0i64 {
    status = "reserved".to_string();
    detail = __strcat(&"系统保留名: ".to_string(), &chk.reserved.clone());
} else if chk.name_len.clone() > fs.name_max.clone() {
    status = "too_long".to_string();
    detail = format!("名称过长: {} > {}", (chk.name_len.clone()).__disp(), (fs.name_max.clone()).__disp());
} else if fs.path_max.clone() > 0i64 && chk.path_len.clone() > fs.path_max.clone() {
    status = "too_long".to_string();
    detail = format!("路径过长: {} > {}", (chk.path_len.clone()).__disp(), (fs.path_max.clone()).__disp());
} else if fs.case_insensitive.clone() && hr_eq_ci(name.clone(), e.name.clone()) && name != e.name.clone() {
    two_phase = true;
}
;
}
;
    let mut diff = hr_diff(e.name.clone(), name.clone());
    rows.push(HrPlanRow { index: i.clone(), entry_path: e.path.clone(), entry_dir: e.dir.clone(), from_name: e.name.clone(), to_name: name.clone(), override_to: override_to.clone(), to_dir: to_dir.clone(), status: status.clone(), detail: detail.clone(), two_phase: two_phase.clone(), moved: moved.clone(), included: true, size: e.size.clone(), mtime: e.mtime.clone(), diff: diff.clone(), });
    i = __add(i, 1i64);
}
    rows = hr_plan_mark_occupied(rows.clone().clone(), fs.clone(), sep.clone(), excluded.clone().clone());
    let mut keys: Vec<String> = Vec::new();
    let mut key_rows: Vec<Vec<i64>> = Vec::new();
    let mut i2 = 0i64;
    while i2 < ((rows).len() as i64) {
    let row = rows[(i2) as usize].clone().clone();
    let mut is_excluded = false;
    let mut ei = 0i64;
    while ei < ((excluded).len() as i64) {
    if excluded[(ei) as usize].clone() == row.index.clone() {
    is_excluded = true;
}
;
    ei = __add(ei, 1i64);
}
    if row.included.clone() && !(is_excluded) && row.status.clone() == "ok".to_string() {
    let mut k = row.to_dir.clone().clone();
    if __len_s(&k) > 0i64 {
    k.push_str(&"|".to_string());;
}
;
    if fs.case_insensitive.clone() {
    k.push_str(&hr_lower(row.to_name.clone()));;
} else {
    k.push_str(&row.to_name.clone());;
}
;
    let mut g = __neg(1i64);
    let mut j = 0i64;
    while j < ((keys).len() as i64) {
    if keys[(j) as usize].clone() == k {
    g = j.clone();
}
;
    j = __add(j, 1i64);
}
    if g < 0i64 {
    keys.push(k.clone());
    let mut first: Vec<i64> = Vec::new();
    first.push(i2.clone());
    { let __pv = (first.clone()).clone(); __push(&mut key_rows, __pv) };
} else {
    let mut grp = key_rows[(g) as usize].clone().clone();
    grp.push(i2.clone());
    key_rows[(g) as usize] = grp.clone();
}
;
}
;
    i2 = __add(i2, 1i64);
}
    let mut xi = 0i64;
    while xi < ((rows).len() as i64) {
    let mut x_hit = false;
    let mut xj = 0i64;
    while xj < ((excluded).len() as i64) {
    if excluded[(xj) as usize].clone() == rows[(xi) as usize].clone().index.clone() {
    x_hit = true;
}
;
    xj = __add(xj, 1i64);
}
    if x_hit {
    let r0 = rows[(xi) as usize].clone().clone();
    rows[(xi) as usize] = HrPlanRow { index: r0.index.clone(), entry_path: r0.entry_path.clone(), entry_dir: r0.entry_dir.clone(), from_name: r0.from_name.clone(), to_name: r0.to_name.clone(), override_to: r0.override_to.clone(), to_dir: r0.to_dir.clone(), status: "skipped".to_string(), detail: "已排除".to_string(), two_phase: r0.two_phase.clone(), moved: r0.moved.clone(), included: false, size: r0.size.clone(), mtime: r0.mtime.clone(), diff: r0.diff.clone(), };
}
;
    xi = __add(xi, 1i64);
}
    let mut g2 = 0i64;
    while g2 < ((key_rows).len() as i64) {
    if ((key_rows[(g2) as usize]).len() as i64) > 1i64 {
    let mut j2 = 0i64;
    while j2 < ((key_rows[(g2) as usize]).len() as i64) {
    let ri2 = key_rows[(g2) as usize][(j2) as usize].clone().clone();
    let row2 = rows[(ri2) as usize].clone().clone();
    rows[(ri2) as usize] = HrPlanRow { index: row2.index.clone(), entry_path: row2.entry_path.clone(), entry_dir: row2.entry_dir.clone(), from_name: row2.from_name.clone(), to_name: row2.to_name.clone(), override_to: row2.override_to.clone(), to_dir: row2.to_dir.clone(), status: "collision".to_string(), detail: "命名冲突".to_string(), two_phase: row2.two_phase.clone(), moved: row2.moved.clone(), included: row2.included.clone(), size: row2.size.clone(), mtime: row2.mtime.clone(), diff: row2.diff.clone(), };
    j2 = __add(j2, 1i64);
}
}
;
    g2 = __add(g2, 1i64);
}
    return rows.clone().clone().clone()
}

fn hr_plan_mark_occupied(mut rows: Vec<HrPlanRow>, mut fs: HrFs, mut sep: String, mut excluded: Vec<i64>) -> Vec<HrPlanRow> {
    let mut movers = __Map::new();
    let mut i = 0i64;
    while i < ((rows).len() as i64) {
    let r = rows[(i) as usize].clone().clone();
    let mut is_ex = false;
    let mut ei = 0i64;
    while ei < ((excluded).len() as i64) {
    if excluded[(ei) as usize].clone() == r.index.clone() {
    is_ex = true;
}
;
    ei = __add(ei, 1i64);
}
    if !(is_ex) && r.included.clone() && r.status.clone() == "ok".to_string() {
    let mut p = hr_join_path(r.entry_dir.clone(), r.from_name.clone(), sep.clone());
    if fs.case_insensitive.clone() {
    p = hr_lower(p.clone());
}
;
    movers.insert(p.clone(), ("1".to_string()).clone());
}
;
    i = __add(i, 1i64);
}
    let mut out: Vec<HrPlanRow> = Vec::new();
    let mut j = 0i64;
    while j < ((rows).len() as i64) {
    let r = rows[(j) as usize].clone().clone();
    let mut bad = false;
    if r.status.clone() == "ok".to_string() {
    let from_path = hr_join_path(r.entry_dir.clone(), r.from_name.clone(), sep.clone());
    let to_path = hr_join_path(r.to_dir.clone(), r.to_name.clone(), sep.clone());
    if to_path != from_path {
    let mut occupied = __file_exists(&to_path) || __is_dir(&to_path);
    if occupied {
    let mut key = to_path.clone().clone();
    let mut self_key = from_path.clone().clone();
    if fs.case_insensitive.clone() {
    key = hr_lower(key.clone());
    self_key = hr_lower(self_key.clone());
}
;
    if self_key == key {
    occupied = false;
} else {
    let hit = movers.get(&key).cloned().unwrap_or("".to_string());
    if ((hit).len() as i64) > 0i64 {
    occupied = false;
}
;
}
;
}
;
    if occupied {
    bad = true;
}
;
}
;
}
;
    if bad {
    { let __pv = (HrPlanRow { index: r.index.clone(), entry_path: r.entry_path.clone(), entry_dir: r.entry_dir.clone(), from_name: r.from_name.clone(), to_name: r.to_name.clone(), override_to: r.override_to.clone(), to_dir: r.to_dir.clone(), status: "collision".to_string(), detail: "目标已存在（未参与本次改名）".to_string(), two_phase: r.two_phase.clone(), moved: r.moved.clone(), included: r.included.clone(), size: r.size.clone(), mtime: r.mtime.clone(), diff: r.diff.clone(), }).clone(); __push(&mut out, __pv) };
} else {
    { let __pv = (r).clone(); __push(&mut out, __pv) };
}
;
    j = __add(j, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_cp_display(mut cp: i64) -> String {
    return format!("U+{}", (cp).__disp())
}

fn hr_journal_make(mut id: String, mut created: i64, mut path: String, mut rows: Vec<HrJournalRow>) -> HrJournal {
    return HrJournal { id: id.clone(), created: created.clone(), path: path.clone(), rows: rows.clone(), }
}

fn hr_journal_serialize(mut j: HrJournal) -> String {
    let mut out = "".to_string();
    let mut head: __Map<__Val> = __Map::new();
    head.insert("t".to_string().clone(), ("head".to_string()).into());
    head.insert("id".to_string().clone(), (j.id.clone()).into());
    head.insert("created".to_string().clone(), (j.created.clone()).into());
    head.insert("app".to_string().clone(), ("hyacine-rename/1.0".to_string()).into());
    out = __strcat(&__strcat(&out, &__json_encode_val(&(__Val::M(head.clone())).into())), &"\n".to_string());
    let mut i = 0i64;
    while i < ((j.rows).len() as i64) {
    let r = j.rows[(i) as usize].clone().clone();
    let mut m: __Map<__Val> = __Map::new();
    m.insert("t".to_string().clone(), ("row".to_string()).into());
    m.insert("i".to_string().clone(), (i).into());
    m.insert("from".to_string().clone(), (r.from_path.clone()).into());
    m.insert("to".to_string().clone(), (r.to_path.clone()).into());
    m.insert("two_phase".to_string().clone(), (r.two_phase.clone()).into());
    m.insert("size".to_string().clone(), (r.size.clone()).into());
    m.insert("mtime".to_string().clone(), (r.mtime.clone()).into());
    m.insert("st".to_string().clone(), (r.status.clone()).into());
    out = __strcat(&__strcat(&out, &__json_encode_val(&(__Val::M(m.clone())).into())), &"\n".to_string());
    i = __add(i, 1i64);
}
    let mut end: __Map<__Val> = __Map::new();
    end.insert("t".to_string().clone(), ("end".to_string()).into());
    end.insert("renamed".to_string().clone(), (0i64).into());
    out = __strcat(&__strcat(&out, &__json_encode_val(&(__Val::M(end.clone())).into())), &"\n".to_string());
    return out.clone().clone()
}

fn hr_journal_save(mut j: HrJournal) -> bool {
    return __write_file(&j.path.clone(), &hr_journal_serialize(j.clone()))
}

fn hr_journal_save_atomic(mut j: HrJournal) -> bool {
    let tmp = __strcat(&j.path.clone(), &".tmp".to_string());
    if !(__write_file(&tmp, &hr_journal_serialize(j.clone()))) {
    return false
}
;
    if __file_rename(&tmp, &j.path.clone()) {
    return true
}
;
    return __write_file(&j.path.clone(), &hr_journal_serialize(j.clone()))
}

fn hr_journal_load(mut path: String) -> Result<HrJournal, String> {
    let content = __read_file(&path);
    if __len_s(&content) >= 17i64 && __substr(&content, 0i64, 17i64) == "[read_file error:".to_string() {
    return Err(__strcat(&"日志文件无法读取: ".to_string(), &path))
}
;
    let mut id = "".to_string();
    let mut created = 0i64;
    let mut rows: Vec<HrJournalRow> = Vec::new();
    let mut line_start = 0i64;
    let mut i = 0i64;
    while i <= __len_s(&content) {
    let at_end = i == __len_s(&content);
    if at_end || __substr(&content, i, __add(i, 1i64)) == "\n".to_string() {
    let mut line = __substr(&content, line_start, i).clone();
    if __len_s(&line) > 0i64 && __substr(&line, __sub(__len_s(&line), 1i64), __len_s(&line)) == "\n".to_string() {
    line = __substr(&line, 0i64, __sub(__len_s(&line), 1i64)).clone();
}
;
    if __len_s(&line) > 0i64 {
    let obj = __json_decode(&line);
    let t = format!("{}", (__val_or_v(__val_get(&obj, &"t".to_string()), __Val::from("".to_string()))).__disp());
    if t == "head".to_string() {
    id = format!("{}", (__val_or_v(__val_get(&obj, &"id".to_string()), __Val::from("".to_string()))).__disp());
    let c = format!("{}", (__val_or_v(__val_get(&obj, &"created".to_string()), __Val::from("0".to_string()))).__disp());
    created = hr_parse_int(c.clone());
} else if t == "row".to_string() {
    let f = format!("{}", (__val_or_v(__val_get(&obj, &"from".to_string()), __Val::from("".to_string()))).__disp());
    let to = format!("{}", (__val_or_v(__val_get(&obj, &"to".to_string()), __Val::from("".to_string()))).__disp());
    let tp = format!("{}", (__val_or_v(__val_get(&obj, &"two_phase".to_string()), __Val::from("false".to_string()))).__disp());
    let sz = hr_parse_int(format!("{}", (__val_or_v(__val_get(&obj, &"size".to_string()), __Val::from("0".to_string()))).__disp()));
    let mt = hr_parse_int(format!("{}", (__val_or_v(__val_get(&obj, &"mtime".to_string()), __Val::from("0".to_string()))).__disp()));
    let st = format!("{}", (__val_or_v(__val_get(&obj, &"st".to_string()), __Val::from("done".to_string()))).__disp());
    { let __pv = (HrJournalRow { from_path: f.clone(), to_path: to.clone(), two_phase: tp == "true".to_string(), size: sz.clone(), mtime: mt.clone(), status: st.clone(), }).clone(); __push(&mut rows, __pv) };
}
;
}
;
    line_start = __add(i, 1i64);
}
;
    i = __add(i, 1i64);
}
    if __len_s(&id) == 0i64 {
    return Err("日志缺少 head 行".to_string())
}
;
    return Ok(HrJournal { id: id.clone(), created: created.clone(), path: path.clone(), rows: rows.clone(), })
}

fn hr_journal_rows_from_plan(mut rows: Vec<HrPlanRow>) -> Vec<HrJournalRow> {
    let mut out: Vec<HrJournalRow> = Vec::new();
    let mut i = 0i64;
    while i < ((rows).len() as i64) {
    let r = rows[(i) as usize].clone().clone();
    if r.included.clone() && r.status.clone() == "ok".to_string() {
    let to_path = hr_join_path(r.to_dir.clone(), r.to_name.clone(), "\\".to_string());
    { let __pv = (HrJournalRow { from_path: r.entry_path.clone(), to_path: to_path.clone(), two_phase: r.two_phase.clone(), size: r.size.clone(), mtime: r.mtime.clone(), status: "pending".to_string(), }).clone(); __push(&mut out, __pv) };
}
;
    i = __add(i, 1i64);
}
    return out.clone().clone().clone()
}

fn hr_exec_log_push(mut st: HrExecStats, mut line: String) -> HrExecStats {
    let mut st2 = st.clone();
    st2.log = __strcat(&__strcat(&st2.log.clone(), &line), &"\n".to_string());
    return st2.clone()
}

fn hr_exec_fold(mut p: String) -> String {
    return hr_lower(p.clone())
}

fn hr_exec_tmp_name(mut from_path: String) -> String {
    let mut n = 0i64;
    while n < 1000i64 {
    let mut cand = __strcat(&from_path, &"~hr$".to_string());
    if n > 0i64 {
    cand = __strcat(&from_path, &format!("~hr${}$", (n).__disp()));
}
;
    if !(__file_exists(&cand)) && !(__is_dir(&cand)) {
    return cand.clone().clone()
}
;
    n = __add(n, 1i64);
}
    return __strcat(&from_path, &"~hr$".to_string())
}

fn hr_exec_volume(mut p: String) -> String {
    if __len_s(&p) >= 2i64 {
    if __substr(&p, 1i64, 2i64) == ":".to_string() {
    return hr_lower(__substr(&p, 0i64, 2i64).clone())
}
;
}
;
    return "".to_string()
}

fn hr_exec_same_volume(mut a: String, mut b: String) -> bool {
    let va = hr_exec_volume(a.clone());
    let vb = hr_exec_volume(b.clone());
    if __len_s(&va) == 0i64 || __len_s(&vb) == 0i64 {
    return true
}
;
    return va == vb
}

fn hr_exec_row(mut r: HrJournalRow, mut status: String) -> HrJournalRow {
    return HrJournalRow { from_path: r.from_path.clone(), to_path: r.to_path.clone(), two_phase: r.two_phase.clone(), size: r.size.clone(), mtime: r.mtime.clone(), status: status.clone(), }
}

fn hr_exec_apply(mut j: HrJournal) -> Result<HrExecOutcome, String> {
    let mut st = HrExecStats { renamed: 0i64, failed: 0i64, skipped: 0i64, two_phase: 0i64, log: "".to_string(), };
    let mut src = __Map::new();
    let mut i = 0i64;
    while i < ((j.rows).len() as i64) {
    let r = j.rows[(i) as usize].clone().clone();
    if r.status.clone() == "pending".to_string() && __file_exists(&r.from_path.clone()) {
    src.insert(hr_exec_fold(r.from_path.clone()).clone(), ("1".to_string()).clone());
}
;
    i = __add(i, 1i64);
}
    let mut rows1: Vec<HrJournalRow> = Vec::new();
    i = 0i64;
    while i < ((j.rows).len() as i64) {
    let r = j.rows[(i) as usize].clone().clone();
    let mut status = r.status.clone().clone();
    if status == "pending".to_string() {
    if !(__file_exists(&r.from_path.clone())) {
    status = "failed".to_string();
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：源不存在 {}", (i).__disp(), (r.from_path.clone()).__disp()));
} else {
    let from_f = hr_exec_fold(r.from_path.clone());
    let to_f = hr_exec_fold(r.to_path.clone());
    let mut blocked = false;
    if from_f != to_f {
    if __file_exists(&r.to_path.clone()) {
    let hit = src.get(&to_f).cloned().unwrap_or("".to_string());
    if ((hit).len() as i64) > 0i64 {
    blocked = true;
}
;
}
;
} else if r.from_path.clone() != r.to_path.clone() {
    blocked = true;
}
;
    if blocked {
    status = "blocked".to_string();
} else if !(hr_exec_same_volume(r.from_path.clone(), r.to_path.clone())) {
    status = "failed".to_string();
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：跨卷移动需先复制 {} → {}", (i).__disp(), (r.from_path.clone()).__disp(), (r.to_path.clone()).__disp()));
} else if __file_exists(&r.to_path.clone()) && from_f != to_f {
    status = "failed".to_string();
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：目标在执行期间出现，拒绝覆盖 {}", (i).__disp(), (r.to_path.clone()).__disp()));
} else {
    let mut dst_dir = hr_dir_of2(r.to_path.clone());
    let mut ok = true;
    if __len_s(&dst_dir) > 0i64 && !(__is_dir(&dst_dir)) {
    if !(__dir_create(&dst_dir)) {
    ok = false;
}
;
}
;
    if ok {
    ok = __file_rename(&r.from_path.clone(), &r.to_path.clone());
}
;
    if ok {
    status = "done".to_string();
    st.renamed = __add(st.renamed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] ✓ {} → {}", (i).__disp(), (r.from_path.clone()).__disp(), (r.to_path.clone()).__disp()));
} else {
    status = "failed".to_string();
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：{} → {}", (i).__disp(), (r.from_path.clone()).__disp(), (r.to_path.clone()).__disp()));
}
;
}
;
}
;
}
;
    rows1.push(hr_exec_row(r.clone(), status.clone()));
    i = __add(i, 1i64);
}
    let jp1 = HrJournal { id: j.id.clone(), created: j.created.clone(), path: j.path.clone(), rows: rows1.clone(), };
    let _ = hr_journal_save_atomic(jp1.clone());
    let mut tmp_of = __Map::new();
    let mut rows2: Vec<HrJournalRow> = Vec::new();
    i = 0i64;
    while i < ((j.rows).len() as i64) {
    let r = rows1[(i) as usize].clone().clone();
    let mut status = r.status.clone().clone();
    if status == "blocked".to_string() {
    let mut dst_dir = hr_dir_of2(r.to_path.clone());
    let mut ok = true;
    if __len_s(&dst_dir) > 0i64 && !(__is_dir(&dst_dir)) {
    if !(__dir_create(&dst_dir)) {
    ok = false;
}
;
}
;
    let mut tmp = "".to_string();
    if ok {
    tmp = hr_exec_tmp_name(r.from_path.clone());
    ok = __file_rename(&r.from_path.clone(), &tmp);
}
;
    if ok {
    tmp_of.insert(format!("{}", (i).__disp()).clone(), (tmp.clone()).clone());
    status = "staged".to_string();
} else {
    status = "failed".to_string();
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：暂存 {}", (i).__disp(), (r.from_path.clone()).__disp()));
}
;
}
;
    rows2.push(hr_exec_row(r.clone(), status.clone()));
    i = __add(i, 1i64);
}
    let jp2 = HrJournal { id: j.id.clone(), created: j.created.clone(), path: j.path.clone(), rows: rows2.clone(), };
    let _ = hr_journal_save_atomic(jp2.clone());
    let mut rows3: Vec<HrJournalRow> = Vec::new();
    i = 0i64;
    while i < ((j.rows).len() as i64) {
    let r = rows2[(i) as usize].clone().clone();
    let mut status = r.status.clone().clone();
    if status == "staged".to_string() {
    let tmp = tmp_of.get(&format!("{}", (i).__disp())).cloned().unwrap_or("".to_string());
    let mut ok = ((tmp).len() as i64) > 0i64;
    if ok {
    ok = __file_rename(&tmp, &r.to_path.clone());
}
;
    if ok {
    status = "done".to_string();
    st.renamed = __add(st.renamed.clone(), 1i64);
    st.two_phase = __add(st.two_phase.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] ✓ {} → {}（经临时名）", (i).__disp(), (r.from_path.clone()).__disp(), (r.to_path.clone()).__disp()));
} else {
    let mut rolled = false;
    if ((tmp).len() as i64) > 0i64 && __file_exists(&tmp) {
    rolled = __file_rename(&tmp, &r.from_path.clone());
}
;
    status = "failed".to_string();
    st.failed = __add(st.failed.clone(), 1i64);
    if rolled {
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：{} → {}（已回滚）", (i).__disp(), (r.from_path.clone()).__disp(), (r.to_path.clone()).__disp()));
} else {
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败且回滚未完成：文件现在位于 {}，请手动改回 {}", (i).__disp(), (tmp).__disp(), (r.from_path.clone()).__disp()));
}
;
}
;
}
;
    rows3.push(hr_exec_row(r.clone(), status.clone()));
    i = __add(i, 1i64);
}
    let j2 = HrJournal { id: j.id.clone(), created: j.created.clone(), path: j.path.clone(), rows: rows3.clone(), };
    return Ok(HrExecOutcome { stats: st.clone(), journal: j2.clone(), })
}

fn hr_dir_of2(mut p: String) -> String {
    let mut last = __neg(1i64);
    let mut i = 0i64;
    while i < __len_s(&p) {
    let c = __substr(&p, i, __add(i, 1i64)).clone();
    if c == "/".to_string() || c == "\\".to_string() {
    last = i.clone();
}
;
    i = __add(i, 1i64);
}
    if last < 0i64 {
    return "".to_string()
}
;
    return __substr(&p, 0i64, last).clone()
}

fn hr_exec_undo(mut j: HrJournal) -> Result<HrExecOutcome, String> {
    let mut st = HrExecStats { renamed: 0i64, failed: 0i64, skipped: 0i64, two_phase: 0i64, log: "".to_string(), };
    let mut out: Vec<HrJournalRow> = Vec::new();
    let mut c = 0i64;
    while c < ((j.rows).len() as i64) {
    out.push(j.rows[(c) as usize].clone().clone());
    c = __add(c, 1i64);
}
    let mut undo_from = __Map::new();
    let mut undo_to = __Map::new();
    let mut z = 0i64;
    while z < ((j.rows).len() as i64) {
    if j.rows[(z) as usize].clone().status.clone() == "done".to_string() {
    undo_from.insert(hr_exec_fold(j.rows[(z) as usize].clone().from_path.clone()).clone(), ("1".to_string()).clone());
    undo_to.insert(hr_exec_fold(j.rows[(z) as usize].clone().to_path.clone()).clone(), ("1".to_string()).clone());
}
;
    z = __add(z, 1i64);
}
    let mut tmp_of = __Map::new();
    let mut k = ((j.rows).len() as i64);
    while k > 0i64 {
    k = __sub(k, 1i64);
    let r = j.rows[(k) as usize].clone().clone();
    if r.status.clone() != "done".to_string() {
    continue;
}
;
    if !(__file_exists(&r.to_path.clone())) {
    st.skipped = __add(st.skipped.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 跳过：目标不存在 {}", (k).__disp(), (r.to_path.clone()).__disp()));
    continue;
}
;
    if r.size.clone() >= 0i64 {
    if __file_size(&r.to_path.clone()) != r.size.clone() {
    st.skipped = __add(st.skipped.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 跳过：目标已被修改（大小变化）{}", (k).__disp(), (r.to_path.clone()).__disp()));
    continue;
}
;
}
;
    if r.mtime.clone() >= 0i64 {
    if __file_mtime(&r.to_path.clone()) != r.mtime.clone() {
    st.skipped = __add(st.skipped.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 跳过：目标已被修改（时间变化）{}", (k).__disp(), (r.to_path.clone()).__disp()));
    continue;
}
;
}
;
    let mut from_occluded = r.from_path.clone() != r.to_path.clone() && __file_exists(&r.from_path.clone());
    if from_occluded {
    let fellow = undo_from.get(&hr_exec_fold(r.from_path.clone())).cloned().unwrap_or("".to_string());
    if ((fellow).len() as i64) == 0i64 {
    st.skipped = __add(st.skipped.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 跳过：原位置已有其他文件 {}", (k).__disp(), (r.from_path.clone()).__disp()));
    continue;
}
;
    let tmp = hr_exec_tmp_name(r.to_path.clone());
    if __file_rename(&r.to_path.clone(), &tmp) {
    tmp_of.insert(format!("{}", (k).__disp()).clone(), (tmp.clone()).clone());
    out[(k) as usize] = hr_exec_row(r.clone(), "staged".to_string());
} else {
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：暂存 {}", (k).__disp(), (r.to_path.clone()).__disp()));
}
;
    continue;
}
;
    let mut ok = true;
    if hr_exec_fold(r.from_path.clone()) == hr_exec_fold(r.to_path.clone()) && r.from_path.clone() != r.to_path.clone() {
    let tmp = hr_exec_tmp_name(r.to_path.clone());
    ok = __file_rename(&r.to_path.clone(), &tmp);
    if ok {
    ok = __file_rename(&tmp, &r.from_path.clone());
}
;
    if ok {
    st.two_phase = __add(st.two_phase.clone(), 1i64);
}
;
} else {
    let mut dst_dir = hr_dir_of2(r.from_path.clone());
    if __len_s(&dst_dir) > 0i64 && !(__is_dir(&dst_dir)) {
    if !(__dir_create(&dst_dir)) {
    ok = false;
}
;
}
;
    if ok {
    ok = __file_rename(&r.to_path.clone(), &r.from_path.clone());
}
;
}
;
    if ok {
    st.renamed = __add(st.renamed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] ✓ 还原 {} → {}", (k).__disp(), (r.to_path.clone()).__disp(), (r.from_path.clone()).__disp()));
    out[(k) as usize] = hr_exec_row(r.clone(), "undone".to_string());
} else {
    st.failed = __add(st.failed.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：还原 {}", (k).__disp(), (r.to_path.clone()).__disp()));
}
;
}
    k = 0i64;
    while k < ((j.rows).len() as i64) {
    let r = out[(k) as usize].clone().clone();
    if r.status.clone() == "staged".to_string() {
    let tmp = tmp_of.get(&format!("{}", (k).__disp())).cloned().unwrap_or("".to_string());
    let mut ok = ((tmp).len() as i64) > 0i64 && !(__file_exists(&r.from_path.clone()));
    if ok {
    ok = __file_rename(&tmp, &r.from_path.clone());
}
;
    if ok {
    st.renamed = __add(st.renamed.clone(), 1i64);
    st.two_phase = __add(st.two_phase.clone(), 1i64);
    st = hr_exec_log_push(st.clone(), format!("[{}] ✓ 还原 {} → {}（经临时名）", (k).__disp(), (r.to_path.clone()).__disp(), (r.from_path.clone()).__disp()));
    out[(k) as usize] = hr_exec_row(r.clone(), "undone".to_string());
} else {
    let mut back = false;
    if ((tmp).len() as i64) > 0i64 && __file_exists(&tmp) {
    back = __file_rename(&tmp, &r.to_path.clone());
}
;
    st.failed = __add(st.failed.clone(), 1i64);
    if back {
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败：还原 {}（已退回）", (k).__disp(), (r.to_path.clone()).__disp()));
} else {
    st = hr_exec_log_push(st.clone(), format!("[{}] 失败且退回未完成：文件现在位于 {}，请手动改回 {}", (k).__disp(), (tmp).__disp(), (r.to_path.clone()).__disp()));
}
;
}
;
}
;
    k = __add(k, 1i64);
}
    let j2 = HrJournal { id: j.id.clone(), created: j.created.clone(), path: j.path.clone(), rows: out.clone(), };
    return Ok(HrExecOutcome { stats: st.clone(), journal: j2.clone(), })
}

fn hr_rules_from_val(mut arr: Vec<__Map<__Val>>) -> Vec<HrRule> {
    let mut rules: Vec<HrRule> = Vec::new();
    let mut i = 0i64;
    while i < ((arr).len() as i64) {
    let mut item = arr[(i) as usize].clone().clone();
    let mut m: __Map<__Val> = __Map::new();
    m = item.clone();
    let kind = format!("{}", (m.get(&"kind".to_string()).cloned().unwrap_or(__Val::from("".to_string()))).__disp());
    let enabled_s = format!("{}", (m.get(&"enabled".to_string()).cloned().unwrap_or(__Val::from("true".to_string()))).__disp());
    let mut scope_stem = true;
    let mut scope_ext = false;
    let scope_v = m.get(&"scope".to_string()).cloned().unwrap_or(__Val::from(__Map::<__Val>::new()));
    let mut scope_m = __Map::new();
    scope_m = __ck_m(scope_v.clone());
    scope_stem = format!("{}", (scope_m.get(&"stem".to_string()).cloned().unwrap_or(__Val::from("true".to_string()))).__disp()) == "true".to_string();
    scope_ext = format!("{}", (scope_m.get(&"ext".to_string()).cloned().unwrap_or(__Val::from("false".to_string()))).__disp()) == "true".to_string();
    let mut protect: Vec<String> = Vec::new();
    let pv = m.get(&"protect".to_string()).cloned().unwrap_or(__Val::from(Vec::<__Val>::new()));
    let mut pi = 0i64;
    while pi < __val_len(&pv) {
    protect.push(format!("{}", (__val_idx(&pv, pi).clone()).__disp()));
    pi = __add(pi, 1i64);
}
    let body_v = m.get(&"body".to_string()).cloned().unwrap_or(__Val::from(__Map::<__Val>::new()));
    let mut body = __Map::new();
    body = __ck_m(body_v.clone());
    let mut rid = format!("{}", (m.get(&"id".to_string()).cloned().unwrap_or(__Val::from("".to_string()))).__disp());
    if __len_s(&rid) == 0i64 {
    rid = __strcat(&"r".to_string(), &format!("{}", (i).__disp()));
}
;
    rules.push(HrRule { id: rid.clone(), kind: kind.clone(), enabled: enabled_s == "true".to_string(), scope_stem: scope_stem.clone(), scope_ext: scope_ext.clone(), protect: protect.clone(), body: body.clone(), });
    i = __add(i, 1i64);
}
    return rules.clone().clone().clone()
}

fn hr_cli_load_rules(mut path: String) -> Result<Vec<HrRule>, String> {
    let mut rules: Vec<HrRule> = Vec::new();
    if __len_s(&path) == 0i64 {
    return Ok(rules.clone().clone())
}
;
    let content = __read_file(&path);
    if __len_s(&content) >= 17i64 && __substr(&content, 0i64, 17i64) == "[read_file error:".to_string() {
    return Err(__strcat(&"规则文件无法读取: ".to_string(), &path))
}
;
    let obj = __json_decode(&content);
    let arr = __val_or_v(__val_get(&obj, &"rules".to_string()), __Val::from(Vec::<__Val>::new()));
    return Ok(hr_rules_from_val(__ck_vec(arr.clone(), __ck_m)))
}

fn hr_cli_flag(mut args: Vec<String>, mut name: String, mut dft: String) -> String {
    let mut i = 0i64;
    while i < ((args).len() as i64) {
    if args[(i) as usize].clone() == name && __add(i, 1i64) < ((args).len() as i64) {
    return args[(__add(i, 1i64)) as usize].clone().clone()
}
;
    i = __add(i, 1i64);
}
    return dft.clone().clone()
}

fn hr_cli_has(mut args: Vec<String>, mut name: String) -> bool {
    let mut i = 0i64;
    while i < ((args).len() as i64) {
    if args[(i) as usize].clone() == name {
    return true
}
;
    i = __add(i, 1i64);
}
    return false
}

fn hr_cli_scan_opt(mut args: Vec<String>) -> HrScanOptions {
    let mut opt = hr_scan_default_options();
    if hr_cli_has(args.clone().clone(), "--recursive".to_string()) {
    opt.recursive = true;
}
;
    return opt.clone()
}

fn hr_print_plan(mut rows: Vec<HrPlanRow>) {
    let mut i = 0i64;
    let mut ok_n = 0i64;
    let mut other = 0i64;
    while i < ((rows).len() as i64) {
    let r = rows[(i) as usize].clone().clone();
    println!("{}", (format!("[{}] {} {} → {} {}", (i).__disp(), (r.status.clone()).__disp(), (r.from_name.clone()).__disp(), (r.to_name.clone()).__disp(), (r.detail.clone()).__disp())).__disp());
    if r.status.clone() == "ok".to_string() {
    ok_n = __add(ok_n, 1i64);
} else {
    other = __add(other, 1i64);
}
;
    i = __add(i, 1i64);
}
    println!("{}", (format!("—— 共 {} 项：{} 可执行，{} 需注意", (((rows).len() as i64)).__disp(), (ok_n).__disp(), (other).__disp())).__disp());
}

fn hr_cli_main(mut args: Vec<String>) -> i64 {
    if ((args).len() as i64) == 0i64 {
    println!("{}", ("用法: hr plan|rename|undo|verify <参数...>".to_string()).__disp());
    return 2i64
}
;
    let cmd = args[(0i64) as usize].clone().clone();
    if cmd == "plan".to_string() || cmd == "rename".to_string() {
    if ((args).len() as i64) < 2i64 {
    println!("{}", ("缺少根目录".to_string()).__disp());
    return 2i64
}
;
    let mut roots: Vec<String> = Vec::new();
    roots.push(args[(1i64) as usize].clone().clone());
    let rules_path = hr_cli_flag(args.clone().clone(), "--rules".to_string(), "".to_string());
    let profile = hr_cli_flag(args.clone().clone(), "--profile".to_string(), "NTFS".to_string());
    let sep = hr_cli_flag(args.clone().clone(), "--sep".to_string(), "\\".to_string());
    let journal_path = hr_cli_flag(args.clone().clone(), "--journal".to_string(), "hyacine-journal.jsonl".to_string());
    let opt = hr_cli_scan_opt(args.clone().clone());
    let rr = hr_cli_load_rules(rules_path.clone());
    let mut rules: Vec<HrRule> = Vec::new();
    match (rr).clone() { Ok(r) => {  rules = r.clone(); }, Err(e) => {  println!("{}", (__strcat(&"规则加载失败: ".to_string(), &e)).__disp());
return 1i64 }, };
    let fs = hr_fs_preset(profile.clone());
    let mut entries = hr_scan_roots(roots.clone().clone(), opt.clone(), sep.clone());
    if ((entries).len() as i64) == 0i64 {
    println!("{}", ("未找到任何条目".to_string()).__disp());
    return 1i64
}
;
    let mut rows = hr_build_plan(entries.clone().clone(), rules.clone().clone(), fs.clone(), sep.clone());
    hr_print_plan(rows.clone().clone());
    if cmd == "plan".to_string() {
    return 0i64
}
;
    let mut jrows = hr_journal_rows_from_plan(rows.clone().clone());
    if ((jrows).len() as i64) == 0i64 {
    println!("{}", ("无可执行项".to_string()).__disp());
    return 1i64
}
;
    let jid = format!("{}", (__now()).__disp());
    let j = hr_journal_make(jid.clone(), __now(), journal_path.clone(), jrows.clone().clone());
    if !(hr_journal_save(j.clone())) {
    println!("{}", ("日志写入失败，已中止（未执行任何重命名）".to_string()).__disp());
    return 1i64
}
;
    let st = hr_exec_apply(j.clone());
    let mut stats = HrExecStats { renamed: 0i64, failed: 0i64, skipped: 0i64, two_phase: 0i64, log: "".to_string(), };
    match (st).clone() { Ok(s) => {  stats = s.stats.clone().clone();
let _ = hr_journal_save_atomic(s.journal.clone()); }, Err(e) => {  println!("{}", (__strcat(&"执行错误: ".to_string(), &e)).__disp());
return 1i64 }, };
    println!("{}", (stats.log.clone()).__disp());
    println!("{}", (format!("—— 完成：重命名 {}，失败 {}，两阶段 {}", (stats.renamed.clone()).__disp(), (stats.failed.clone()).__disp(), (stats.two_phase.clone()).__disp())).__disp());
    println!("{}", (format!("日志: {}（hr undo {} 可撤销）", (journal_path).__disp(), (journal_path).__disp())).__disp());
    if stats.failed.clone() > 0i64 {
    return 1i64
}
;
    return 0i64
}
;
    if cmd == "undo".to_string() || cmd == "verify".to_string() {
    if ((args).len() as i64) < 2i64 {
    println!("{}", ("缺少日志路径".to_string()).__disp());
    return 2i64
}
;
    let lr = hr_journal_load(args[(1i64) as usize].clone());
    let mut j = hr_journal_make("".to_string(), 0i64, args[(1i64) as usize].clone(), Vec::new());
    match (lr).clone() { Ok(j2) => {  j = j2.clone(); }, Err(e) => {  println!("{}", (__strcat(&"日志读取失败: ".to_string(), &e)).__disp());
return 1i64 }, };
    if cmd == "verify".to_string() {
    let mut i = 0i64;
    let mut issues = 0i64;
    while i < ((j.rows).len() as i64) {
    let r = j.rows[(i) as usize].clone().clone();
    if !(__file_exists(&r.to_path.clone())) {
    println!("{}", (format!("[{}] 缺失: {}", (i).__disp(), (r.to_path.clone()).__disp())).__disp());
    issues = __add(issues, 1i64);
} else if r.size.clone() >= 0i64 && __file_size(&r.to_path.clone()) != r.size.clone() {
    println!("{}", (format!("[{}] 大小变化: {}", (i).__disp(), (r.to_path.clone()).__disp())).__disp());
    issues = __add(issues, 1i64);
}
;
    i = __add(i, 1i64);
}
    println!("{}", (format!("—— 核对完成：{} 项异常", (issues).__disp())).__disp());
    if issues > 0i64 {
    return 1i64
}
;
    return 0i64
}
;
    let st = hr_exec_undo(j.clone());
    let mut stats = HrExecStats { renamed: 0i64, failed: 0i64, skipped: 0i64, two_phase: 0i64, log: "".to_string(), };
    match (st).clone() { Ok(s) => {  stats = s.stats.clone().clone();
let _ = hr_journal_save_atomic(s.journal.clone()); }, Err(e) => {  println!("{}", (__strcat(&"撤销错误: ".to_string(), &e)).__disp());
return 1i64 }, };
    println!("{}", (stats.log.clone()).__disp());
    println!("{}", (format!("—— 撤销完成：还原 {}，跳过 {}，失败 {}", (stats.renamed.clone()).__disp(), (stats.skipped.clone()).__disp(), (stats.failed.clone()).__disp())).__disp());
    if stats.failed.clone() > 0i64 {
    return 1i64
}
;
    return 0i64
}
;
    println!("{}", (__strcat(&"未知命令: ".to_string(), &cmd)).__disp());
    return 2i64
}

fn main() {
    {
        let mut args: Vec<String> = Vec::new();
        let mut i = 0i64;
        while i < ((__cli_args()).len() as i64) {
    if __cli_args()[(i) as usize].clone() != "--".to_string() {
    { let __pv = (__cli_args()[(i) as usize].clone()).clone(); __push(&mut args, __pv) };
}
;
    i = __add(i, 1i64);
}
        let code = hr_cli_main(args.clone().clone());
        if code != 0i64 {
    println!("{}", (format!("(exit {})", (code).__disp())).__disp());
}
;
    }
    __go_join_all();
}

