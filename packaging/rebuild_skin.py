# rebuild_skin.py —— 从原设计稿重建集成皮肤（应用全部宿主集成 + UX 修订补丁）
# 用法: python rebuild_skin.py <原设计稿路径> <输出路径>
import io, re, sys

src_path, out_path = sys.argv[1], sys.argv[2]
s = io.open(src_path, encoding="utf-8").read()

# ── P1 csv_map 参数键：csv_file → path（引擎实际键名）──
s = s.replace("csv_map:[['csv_file','CSV 文件路径','text']],",
              "csv_map:[['path','CSV 文件路径（旧名,新名 两列）','text']],")

# ── P2 逐行勾选解锁：宿主已支持 select_indices ──
old_sel = ("function selectedAction(cmd){const selected=session.selected||[];if(!selected.length){toast('当前没有选中的项目','warn');return;}"
           "if(customSelection){const chosen=new Set(selected);const matching=Object.keys(STATUS).filter(st=>{const rows=session.rows.filter(r=>r.status===st);"
           "return rows.length>0&&rows.every(r=>chosen.has(r.index));});const expected=new Set(session.rows.filter(r=>matching.includes(r.status)).map(r=>r.index));"
           "if(expected.size!==chosen.size||Array.from(expected).some(i=>!chosen.has(i))){toast('当前选择不是完整状态组。宿主契约尚不支持任意行索引，请按状态选择，或扩展 select.indices。','error');return;}"
           "if(!post({cmd:'select',mode:'status',statuses:matching}))return;customSelection=false;}"
           "if(!post({cmd}))return;renderAll();}")
new_sel = ("function selectedAction(cmd){const selected=session.selected||[];if(!selected.length){toast('当前没有选中的项目','warn');return;}"
           "if(customSelection){if(!post({cmd:'select_indices',indices:selected}))return;}"
           "if(!post({cmd}))return;renderAll();}")
assert old_sel in s, "P2 selectedAction anchor missing"
s = s.replace(old_sel, new_sel)

# ── P3 预览空态卡去按钮组（与顶栏重复）──
s = re.sub(r'<div class="empty-actions">[\s\S]*?</div>', '', s, count=1)

# ── P4 规则组空态去「新建规则」按钮（规则组头已有「添加规则」）──
s = s.replace('<button class="btn btn-rose btn-sm" data-action="add-rule"><svg><use href="#i-plus"/></svg>新建规则</button>', '')

# ── P5 工具栏：添加目录/添加文件（原生选择器），移除「扫描预览」（选完自动扫）──
old_tb = ('   <button class="btn" data-action="add-root"><svg><use href="#i-plus"/></svg>添加目录</button>\n'
          '   <button class="btn btn-primary" data-action="scan"><svg><use href="#i-scan"/></svg>扫描预览</button>\n')
new_tb = ('   <button class="btn" data-action="add-dir-picker"><svg><use href="#i-folder"/></svg>添加目录</button>\n'
          '   <button class="btn" data-action="add-file-picker"><svg><use href="#i-file"/></svg>添加文件</button>\n')
assert old_tb in s, "P5 toolbar anchor missing"
s = s.replace(old_tb, new_tb)
old_case = "case'add-root':addRoot();break;"
assert old_case in s, "P5 dispatcher anchor missing"
s = s.replace(old_case,
              "case'add-root':addRoot();break;"
              "case'add-dir-picker':post({cmd:'pick_folder',target:'roots'});break;"
              "case'add-file-picker':post({cmd:'pick_files',target:'files'});break;")

# ── P6 __engineEvent 补全宿主事件分支（catalog 分类型 / picked / script_test / ai_test / settings / journal）──
old_ev = "else if(msg.event==='error'){"
assert old_ev in s, "P6 error branch missing"
s = s.replace(old_ev,
 "else if(msg.event==='catalog'){"
 "if(msg.kind==='vendors'){const box=$('#vendorList');if(!box)return;"
 "box.innerHTML=(msg.orgs||[]).map(v=>`<button class=\"view-chip\" data-org=\"${esc(v.org)}\" title=\"${v.count} 个模型\">${esc(v.org)} <span style=\"opacity:.55\">${v.count}</span></button>`).join('')||'<span class=\"hint\">目录为空</span>';}"
 "else if(msg.kind==='models'){const box=$('#modelList');if(!box)return;"
 "box.innerHTML=(msg.models||[]).map(m=>`<button class=\"view-chip\" data-model=\"${esc(m.id)}\" title=\"${esc(m.org||'')}\">${esc(m.name||m.id)}</button>`).join('')||'<span class=\"hint\">该厂商无目录模型，可直接填写模型 ID</span>';}"
 "else{const box=$('#catalogHits');if(!box)return;"
 "box.innerHTML=(msg.hits||[]).map(h=>`<button class=\"view-chip\" data-model=\"${esc(h.id)}\" title=\"${esc(h.org||'')}\">${esc(h.name||h.id)}</button>`).join('')||'<span style=\"color:var(--muted);font-size:10px\">无匹配模型</span>';"
 "box.querySelectorAll('[data-model]').forEach(b=>b.addEventListener('click',()=>{const el=$('#aiModel');if(el)el.value=b.dataset.model;toast('已选择模型 '+b.dataset.model,'success');}));}}"
 "else if(msg.event==='presets'){const box=$('#vendorList');if(!box)return;"
 "window.__presets=msg.groups||[];"
 "box.innerHTML=(window.__presets).map(g=>`<div class=\"section-caption\" style=\"margin:4px 0 2px\">${esc(g.title)}</div>`+g.vendors.map(v=>`<button class=\"view-chip\" data-pid=\"${esc(v.id)}\" title=\"${esc(v.key_url||'')}\">${v.badge?'['+esc(v.badge)+'] ':''}${esc(v.name)}</button>`).join('')).join('');}"
 "else if(msg.event==='ai_models'){const box=$('#modelList');if(!box)return;"
 "if(msg.ok){box.innerHTML='<div class=\"section-caption\" style=\"margin:2px 0\">在线模型（厂商实时拉取）</div>'+(msg.models||[]).map(m=>`<button class=\"view-chip\" data-model=\"${esc(m.id)}\" title=\"${esc(m.name||m.id)}\">${esc(m.name||m.id)}</button>`).join('')||'<span class=\"hint\">该服务未返回模型</span>';"
 "box.querySelectorAll('[data-model]').forEach(b=>b.addEventListener('click',()=>{const el=$('#aiModel');if(el)el.value=b.dataset.model;toast('已选择模型 '+b.dataset.model,'success');}));}"
 "else{if(box)box.innerHTML='<span class=\"hint\">拉取失败：'+esc((msg.error||'').slice(0,80))+'</span>';toast('在线拉取失败：'+(msg.error||''),'error');}}"
 "else if(msg.event==='script_test_js'){const box=$('#scriptTestOut');const rows=msg.rows||[];"
 "if(msg.ok===false){if(box){box.style.display='block';box.className='notice error';box.textContent='试跑失败：'+(msg.error||'');}toast('JS 试跑失败','error');}"
 "else{const lines=rows.map(r=>(r.ok?'✓ ':'· ')+r.from+' → '+r.to);"
 "if(box){box.style.display='block';box.className='notice info';box.textContent='宿主试跑：\\n'+lines.join('\\n');}"
 "toast('JS 试跑完成','success');}}"
 "else if(msg.event==='picked'){"
 "if(msg.target==='roots'){const inp=document.getElementById('rootInput');if(inp)inp.value=msg.path||'';addRoot();}"
 "else if(msg.target==='files'){(msg.paths||[]).forEach(p=>{if(!roots.includes(p))roots.push(p);});$('#rootCount').textContent=roots.length+' 项';renderRootChips();if(roots.length)scan();}"
 "else{const el=document.getElementById(msg.target);if(el){el.value=msg.path||'';el.dispatchEvent(new Event('change',{bubbles:true}));}}}"
 "else if(msg.event==='script_test'){const box=$('#scriptTestOut');const rows=msg.rows||[];"
 "const lines=rows.map(r=>(r.ok?'✓ ':'✗ ')+r.from+' → '+(r.to||'(空)'));"
 "if(box){box.style.display='block';box.className='notice '+(rows.length&&rows.every(r=>r.ok)?'success':'warn');box.textContent='宿主试跑（3 个样例）：\\n'+lines.join('\\n');}"
 "toast('Aine 试跑完成','success');}"
 "else if(msg.event==='ai_test'){const out=$('#aiTestOut');"
 "if(out){out.textContent=(msg.ok?'✓ ':'✗ ')+(msg.message||'');out.style.color=msg.ok?'':'var(--danger,#e5484d)';}"
 "toast((msg.ok?'':'测试失败：')+(msg.message||''),msg.ok?'success':'error');}"
 "else if(msg.event==='settings'){if(msg.settings)window.__settings=msg.settings;}"
 "else if(msg.event==='journal'){if(msg.ok===false)toast('日志读取失败：'+(msg.error||''),'error');}"
 + old_ev, 1)

# ── P7 添加目录后自动扫描 ──
old_ar = "function addRoot(){const val=$('#rootInput').value.trim();if(!val){$('#rootInput').focus();toast('请输入文件夹路径','warn');return;}if(!roots.includes(val))roots.push(val);$('#rootInput').value='';$('#rootCount').textContent=roots.length+' 个目录';renderRootChips();toast('已添加目录路径');}"
assert old_ar in s, "P7 addRoot anchor missing"
s = s.replace(old_ar,
 "function addRoot(){const val=$('#rootInput').value.trim();if(!val){$('#rootInput').focus();toast('请输入文件夹路径','warn');return;}"
 "if(!roots.includes(val))roots.push(val);$('#rootInput').value='';$('#rootCount').textContent=roots.length+' 项';renderRootChips();"
 "if(roots.length)scan();}")

# ── P8 设置页重写：照 Umber 示例（厂商列表 + 详情），去演示模式，加测试连接 ──
lines = s.split('\n')
start = next(i for i, l in enumerate(lines) if l.startswith("function settings(){"))
new_fn = r'''function settings(){
  const st = window.__settings || {};
  openSimple('设置','模型服务（模型目录随包提供；凭据只保存在本机）',
   `<div style="display:flex;gap:12px;align-items:stretch;min-height:270px">
      <div style="width:210px;flex:none;display:flex;flex-direction:column;gap:6px;min-height:0">
        <input class="control" id="vendorSearch" placeholder="搜索厂商…" style="flex:none">
        <div id="vendorList" class="view-list" style="flex:1;overflow:auto;margin:0"></div>
      </div>
      <div style="flex:1;min-width:0;display:flex;flex-direction:column;gap:8px">
        <div class="field"><label>模型 ID（点左侧厂商查看目录模型）</label><input class="control" id="aiModel" value="${esc(st.model_id||'deepseek-chat')}" placeholder="deepseek-chat"></div>
        <div class="form-grid"><div class="field"><label>协议</label><select class="control" id="aiProtocol"><option>openai_chat</option><option>anthropic_messages</option><option>gemini</option></select></div>
        <div class="field"><label>API 凭据（Key，仅存本机）</label><input class="control" id="aiKey" type="password" value="${esc(st.api_key||'')}" placeholder="sk-…"></div></div>
        <div class="field"><label>API 部署地址<small>选厂商自动带出，可手改</small></label><input class="control" id="aiEndpoint" value="${esc(st.endpoint_url||'')}" placeholder="https://api.deepseek.com/v1"></div>
        <div id="modelList" class="view-list" style="max-height:120px;overflow:auto;margin:0"></div>
        <div style="display:flex;gap:8px;align-items:center">
          <button type="button" class="btn btn-sm" id="aiDiscoverBtn">拉取在线模型</button>
          <button type="button" class="btn btn-sm" id="aiKeyUrlBtn" style="display:none">获取 API Key</button>
          <button type="button" class="btn btn-sm" id="aiTestBtn">测试连接</button>
          <span id="aiTestOut" class="hint" style="flex:1"></span>
        </div>
        <div class="notice info">目录中的厂商与模型来自随包模型知识（models.dev / litellm 快照）。填齐部署地址、模型、Key 即可真实生成；凭据保存在本机 %LOCALAPPDATA%\Hyacine Rename\settings.json，不上传。</div>
      </div>
    </div>`,
   ()=>{
     window.__settings = {
       endpoint_url: $('#aiEndpoint').value.trim(),
       model_id: $('#aiModel').value.trim() || 'deepseek-chat',
       protocol: $('#aiProtocol') ? $('#aiProtocol').value : 'openai_chat',
       api_key: $('#aiKey').value,
       demo: false
     };
     if(!post({cmd:'settings_save', settings:window.__settings})) return false;
     toast('设置已保存','success');
   },
   '测试连接会发送一次最小请求；真实部署将消耗极少量额度');
  $('#aiProtocol').value = st.protocol || 'openai_chat';
  window.__keyUrl = st.key_url || '';
  const keyBtn = document.getElementById('aiKeyUrlBtn');
  if (keyBtn) {
    keyBtn.style.display = window.__keyUrl ? '' : 'none';
    keyBtn.addEventListener('click', () => { if (window.__keyUrl) post({ cmd: 'open_url', url: window.__keyUrl }); });
  }
  function applyPreset(pid) {
    const g = (window.__presets || []).find(g => (g.vendors || []).some(v => v.id === pid));
    const v = g && g.vendors.find(v => v.id === pid);
    if (!v) return;
    $$('#vendorList .view-chip').forEach(x => x.classList.toggle('active', x.dataset.pid === pid));
    window.__keyUrl = v.key_url || '';
    if (keyBtn) keyBtn.style.display = window.__keyUrl ? '' : 'none';
    const offs = v.offerings || [];
    const cur = $('#aiProtocol').value;
    const pick = offs.find(o => o.protocol === cur) || offs.find(o => o.protocol === 'openai_chat') || offs[0];
    if (pick) {
      $('#aiEndpoint').value = pick.endpoint;
      $('#aiProtocol').value = pick.protocol;
    }
    post({ cmd: 'catalog_models', providers: v.catalog_provider_ids || [] });
  }
  $('#vendorList').addEventListener('click', e => {
    const b = e.target.closest('[data-pid]');
    if (b) applyPreset(b.dataset.pid);
  });
  $('#modelList').addEventListener('click', e => {
    const b = e.target.closest('[data-model]');
    if (!b) return;
    $('#aiModel').value = b.dataset.model;
    toast('已选择模型 ' + b.dataset.model, 'success');
  });
  $('#vendorSearch').addEventListener('input', () => {
    const q = $('#vendorSearch').value.trim().toLowerCase();
    $$('#vendorList .view-chip').forEach(x => { x.style.display = (!q || (x.textContent || '').toLowerCase().includes(q)) ? '' : 'none'; });
    $$('#vendorList .section-caption').forEach(x => { x.style.display = q ? 'none' : ''; });
  });
  const discBtn = document.getElementById('aiDiscoverBtn');
  if (discBtn) discBtn.addEventListener('click', () => {
    window.__settings = { endpoint_url: $('#aiEndpoint').value.trim(), model_id: $('#aiModel').value.trim() || 'deepseek-chat',
      protocol: $('#aiProtocol').value, api_key: $('#aiKey').value, demo: false };
    if (!post({ cmd: 'settings_save', settings: window.__settings })) return;
    const box = $('#modelList');
    if (box) box.innerHTML = '<span class="hint">在线拉取中…</span>';
    post({ cmd: 'ai_discover' });
  });
  $('#aiTestBtn').addEventListener('click', () => {
    window.__settings = { endpoint_url: $('#aiEndpoint').value.trim(), model_id: $('#aiModel').value.trim() || 'deepseek-chat',
      protocol: $('#aiProtocol').value, api_key: $('#aiKey').value, demo: false };
    if (!post({ cmd: 'settings_save', settings: window.__settings })) return;
    const out = $('#aiTestOut'); if (out) out.textContent = '测试中…';
    post({ cmd: 'ai_test' });
  });
  post({ cmd: 'vendor_presets' });
  post({ cmd: 'catalog_models', providers: [] });
}
window.__uiOpenSettings = function(){ settings(); };
'''
lines[start:start+1] = new_fn.split('\n')
s = '\n'.join(lines)

# ── P9 state 事件回填设置快照 ──
old_m = "if(incoming.profile)session.profile=incoming.profile;"
assert old_m in s, "P9 merge anchor missing"
s = s.replace(old_m, old_m + "if(incoming.settings)window.__settings=incoming.settings;")

# ── P11 execution 内嵌字段修复 + JS 规则随行重算 ──
old_x = "if(incoming.settings)window.__settings=incoming.settings;"
assert old_x in s, "P11 anchor missing"
s = s.replace(old_x,
 old_x + "if(msg.ai_ok)aiGenerateDone(msg);"
         "if(msg.execution){session.last={...session.last,...msg.execution};isApplying=false;isUndoing=false;renderExecution();}"
         "")

# ── P12 规则弹窗：试跑按钮兼容 JS/Aine + 试跑输出框 ──
old_btn = "${kind==='script'?'<div class=\"field\"><button type=\"button\" class=\"btn btn-sm\" id=\"scriptTestBtn\">试跑 · 基础结构检查</button></div>':''}"
assert old_btn in s, "P12 test button anchor missing"
s = s.replace(old_btn,
 "${(kind==='script'||kind==='jscript')?'<div class=\"field\"><button type=\"button\" class=\"btn btn-sm\" id=\"scriptTestBtn\">'+(kind==='jscript'?'试跑 · 本地样例':'试跑 · 基础结构检查')+'</button><div id=\"scriptTestOut\" class=\"notice\" style=\"display:none;margin-top:8px;white-space:pre-wrap\"></div></div>':''}")
old_hint = "const script=kind==='script';"
assert old_hint in s, "P12 hint var anchor missing"
s = s.replace(old_hint, "const script=kind==='script',isJs=kind==='jscript';")
old_h2 = "${script?'Aine 源码规则':'规则顺序决定应用顺序'}"
assert old_h2 in s, "P12 hint text anchor missing"
s = s.replace(old_h2, "${isJs?'JavaScript 源码规则：本地执行，输出完整目标名':script?'Aine 源码规则':'规则顺序决定应用顺序'}")

# ── P13 扫描范围：去文件系统档案三选项；最大深度→子目录层级（正整数，留空不限）──
old_fs = re.search(r'\s*<div class="fs-switch" role="group" aria-label="文件系统档案">[\s\S]*?</div>', s)
assert old_fs, "P13 fs-switch anchor missing"
s = s.replace(old_fs.group(0), '', 1)
old_dw = '<span class="depth-wrap">最大深度 <input id="maxDepth" type="number" value="-1" min="-1" aria-label="最大扫描深度"></span>'
assert old_dw in s, "P13 depth anchor missing"
s = s.replace(old_dw,
 '<span class="depth-wrap" title="仅递归时生效：只向下进入 N 层子文件夹；留空=不限">子目录层级 <input id="maxDepth" type="number" value="" min="1" max="99" placeholder="不限" aria-label="子目录层级"></span>')
old_cs = "function currentScan(){let depth=Number($('#maxDepth').value);if(!Number.isInteger(depth)||depth< -1)depth=-1;$('#maxDepth').value=String(depth);return{recursive:$('#recursive').checked,max_depth:depth,include_files:$('#includeFiles').checked,include_dirs:$('#includeDirs').checked,include_hidden:$('#includeHidden').checked,profile:session.profile};}"
assert old_cs in s, "P13 currentScan anchor missing"
s = s.replace(old_cs,
 "function currentScan(){let depth=Number($('#maxDepth').value);if(!Number.isInteger(depth)||depth<1)depth=-1;if(depth>99)depth=99;$('#maxDepth').value=depth>0?String(depth):'';return{recursive:$('#recursive').checked,max_depth:depth,include_files:$('#includeFiles').checked,include_dirs:$('#includeDirs').checked,include_hidden:$('#includeHidden').checked,profile:session.profile};}")
old_sy = "function syncScanFromState(){const o=session.scan_opt||{};$('#recursive').checked=o.recursive!==false;$('#maxDepth').value=o.max_depth??-1;$('#includeFiles').checked=o.include_files!==false;$('#includeDirs').checked=!!o.include_dirs;$('#includeHidden').checked=!!o.include_hidden;$$('[data-fs]').forEach(b=>b.classList.toggle('active',b.dataset.fs===session.profile));}"
assert old_sy in s, "P13 sync anchor missing"
s = s.replace(old_sy,
 "function syncScanFromState(){const o=session.scan_opt||{};$('#recursive').checked=o.recursive!==false;$('#maxDepth').value=(typeof o.max_depth==='number'&&o.max_depth>0)?String(o.max_depth):'';$('#includeFiles').checked=o.include_files!==false;$('#includeDirs').checked=!!o.include_dirs;$('#includeHidden').checked=!!o.include_hidden;}")
# 空态与帮助文案去「扫描预览/文件系统档案」
s = s.replace('添加一个或多个目录，设置扫描范围后点击“扫描预览”。所有改名结果都会先在这里检查，不会直接修改文件。',
              '添加目录或文件（可多选）后会自动扫描。所有改名结果都会先在这里检查，不会直接修改文件。')
s = s.replace('添加一个或多个目录，选择文件系统档案与扫描范围。',
              '添加目录或文件（支持多选），按需调整递归与子目录层级。')
s = s.replace('扫描后检查每一项的目标名称、状态与详情。', '扫描完成后检查每一项的目标名称、状态与详情。')

# ── P14 移除「快速添加」胶囊区（与规则组「添加规则」重复）；保留 Profile 行 ──
m = re.search(r'<div class="type-heading"><strong>快速添加</strong>[\s\S]*?</div><div class="profile-caption">', s)
assert m, "P14 quick-add anchor missing"
s = s.replace(m.group(0), '<div class="profile-caption">', 1)

# ── P15 KIND/PARAMS 增加 JS 脚本 ──
old_kind = "csv_map:'CSV 映射',script:'Aine 脚本'};"
assert old_kind in s, "P15 KIND anchor missing"
s = s.replace(old_kind, "csv_map:'CSV 映射',script:'Aine 脚本',jscript:'JS 脚本'};")
old_pp = " script:[['source','Aine 源码','code']]"
assert old_pp in s, "P15 PARAMS anchor missing"
s = s.replace(old_pp, " script:[['source','Aine 源码','code']],\n jscript:[['source','JavaScript 源码（function rename(ctx) 返回新文件名）','code']]")

# ── P16 saveRule：JS 规则校验；宿主规则组剔除 jscript；保存后本地求值覆盖 ──
old_js = "if(r.kind==='script'&&!r.params.source){toast('请先编写 Aine 源码','warn');return;}"
assert old_js in s, "P16 saveRule anchor missing"
s = s.replace(old_js, old_js + "if(r.kind==='jscript'&&!r.params.source){toast('请先编写 JavaScript 源码','warn');return;}")
old_post = "session.rules=next;const sent=post({cmd:'set_rules',rules:next});closeModal();renderRules();"
assert old_post in s, "P16 set_rules anchor missing"
s = s.replace(old_post,
 "session.rules=next;const sent=post({cmd:'set_rules',rules:next});closeModal();renderRules();")

# ── P17 JS 规则试跑：提交宿主沙箱（页面不再 new Function）──
old_ts_line = next(l for l in s.split('\n') if l.startswith("function testScript(){"))
new_ts = ("function testScript(){const box=$('#scriptTestOut');const code=$('#ruleFormBody [name=\"source\"]')?.value||'';\n"
          " if(!code.trim()){if(box){box.style.display='block';box.className='notice error';box.textContent='请先编写脚本';}return;}\n"
          " if(box){box.style.display='block';box.className='notice info';box.textContent='宿主沙箱试跑中…（3 个样例，最多 5 秒）';}\n"
          " if(!post({cmd:'script_test_js',source:code})){if(box){box.className='notice error';box.textContent='未连接宿主';}}}")
s = s.replace(old_ts_line, new_ts, 1)

# 脚本试跑事件分支（宿主已不再发 script_test）删除
old33h = re.search(r'"else if\(msg\.event===\'script_test\'\)\{[\s\S]*?"toast\(\'Aine 试跑完成\',\'success\'\);\}"\n', s)
if old33h:
    s = s.replace(old33h.group(0), '', 1)


# ── P34 清 Aine 残留：抽屉提示语 + script_test 事件分支 ──
old34a = "AI 只负责生成规则或 Aine 脚本。生成结果会先进入规则组，确认无误后仍需你手动执行改名。"
assert old34a in s, "P34 notice anchor missing"
s = s.replace(old34a, "AI 只负责生成规则或 JS 脚本。生成结果会先进入规则组，确认无误后仍需你手动执行改名。", 1)

# script_test 事件块：从 "else if(msg.event==='script_test'){" 到紧随其后的 toast('Aine 试跑完成','success');}" 整段删除
start34 = s.find("else if(msg.event==='script_test'){")
if start34 >= 0:
    end34 = s.find("toast('Aine 试跑完成','success');}", start34)
    assert end34 > 0, "P34 script_test tail missing"
    end34 += len("toast('Aine 试跑完成','success');}")
    s = s[:start34] + s[end34:]

# ── P35 code 输入框占位符/提示语改为中性文案（Aine 已移除）──
s = s.replace('// 在这里编写 Aine 规则', '// 在这里编写脚本逻辑')
s = s.replace('试跑会在本地做基础结构检查；实际执行由宿主的 Aine 引擎完成。', '试跑会在本地用 3 个样例执行一次，检查语法与输出。')

io.open(out_path, "w", encoding="utf-8", newline="\n").write(s)
print("skin rebuilt:", out_path, len(s.encode('utf-8')), "bytes")
