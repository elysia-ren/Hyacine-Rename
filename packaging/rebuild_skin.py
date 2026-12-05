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
         "if(incoming.rows)evalJsRules();")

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
 "session.rules=next;const sent=post({cmd:'set_rules',rules:next});closeModal();renderRules();evalJsRules();")

# ── P17 JS 规则运行时 + 双语试跑 ──
old_ts_line = next(l for l in s.split('\n') if l.startswith("function testScript(){"))
new_ts = r'''function jsFactory(source){return new Function(source+'\n;return function(ctx){return rename(ctx);};')();}
function evalJsRules(){const rules=(session.rules||[]).filter(r=>r.kind==='jscript'&&r.enabled!==false);const rows=session.rows||[];const set={};let errs=0;
 for(const r of rules){let fn=null;try{fn=jsFactory(String((r.params&&r.params.source)||''));}catch(e){errs++;toast('JS 规则语法错误：'+e.message,'error');continue;}
  rows.forEach(row=>{if(row.included===false||row.status==='excluded')return;let name=null;
   try{name=fn({name:row.from_name,ext:(row.from_name.split('.').pop()||''),dir:row.entry_dir,index:(row.index+1)});}catch(e){errs++;return;}
   if(typeof name==='string'&&name.length&&name!==row.from_name)set[row.index]=name;});}
 const prev=window.__jsOverrides||{};const clear=[];for(const k in prev)if(!(k in set))clear.push(Number(k));
 const changed=Object.keys(set).some(k=>prev[k]!==set[k]);const removed=clear.some(k=>(k in prev));
 window.__jsOverrides=set;
 if(changed||removed)post({cmd:'set_js_overrides',set:set,clear:clear});return errs;}
function testScript(){const kind=editingRule&&editingRule.kind;const box=$('#scriptTestOut');const code=$('#ruleFormBody [name="source"]')?.value||'';
 const samples=[{name:'IMG_1001.jpg',ext:'jpg',dir:'D:/photos',index:1},{name:'report.pdf',ext:'pdf',dir:'D:/docs',index:2},{name:' IMG_ 2.PNG ',ext:'PNG',dir:'D:/photos',index:3}];
 if(kind==='jscript'){let fn=null;try{fn=jsFactory(code);}catch(e){if(box){box.style.display='block';box.className='notice error';box.textContent='JS 语法错误：'+e.message;}toast('JS 语法错误：'+e.message,'error');return;}
  const lines=[];let ok=0;for(const sp of samples){let out='';try{const v=fn(Object.assign({},sp));out=(typeof v==='string')?v:String(v);}catch(e){out='(运行错误: '+e.message+')';}
   const hit=out&&out!==sp.name;if(hit)ok++;lines.push((hit?'✓ ':'· ')+sp.name+' → '+out);}
  if(box){box.style.display='block';box.className='notice '+(ok?'success':'info');box.textContent='本地样例试跑：\n'+lines.join('\n');}
  toast('JS 试跑完成（'+ok+'/3 生效）',ok?'success':'warn');return;}
 const sig=/fn\s+rename\s*\(\s*ctx\s*:\s*Map\s*\)\s*->\s*String/.test(code);let depth=0,balanced=true;for(const c of code){if(c==='{')depth++;if(c==='}')depth--;if(depth<0)balanced=false;}balanced=balanced&&depth===0;
 if(!(sig&&balanced)){const why=!sig?'缺少 fn rename(ctx: Map) -> String 函数签名':'花括号未配对';
  if(box){box.style.display='block';box.className='notice error';box.textContent=why;}toast(why,'error');return;}
 if(box){box.style.display='block';box.className='notice info';box.textContent='结构检查通过；已交宿主 Aine 引擎对 3 个样例真实批跑…';}
 if(!post({cmd:'script_test',source:code}))return;}'''
s = s.replace(old_ts_line, new_ts, 1)

# ── P18 AI 抽屉生成目标加「JS 脚本」──
old_radio = '<input type="radio" name="aiTarget" value="script">Aine 脚本</label></div>'
assert old_radio in s, "P18 radio anchor missing"
s = s.replace(old_radio,
 '<input type="radio" name="aiTarget" value="script">Aine 脚本</label><label class="checkline"><input type="radio" name="aiTarget" value="jscript">JS 脚本</label></div>')

# ── P19 Profile 对话框去「文件系统档案」（内部细节，用户不需要选）──
old_pfs = '<div class="field"><label>文件系统档案</label><select class="control" id="profileFs"><option>NTFS</option><option>EXT4</option><option>FAT32</option></select></div>'
assert old_pfs in s, "P19 profile fs anchor missing"
s = s.replace(old_pfs, '')
old_pfs2 = "if(!post({cmd:'profile_save',name,description:$('#profileDescription').value,fs:$('#profileFs').value,recursive:$('#profileRecursive').checked}))return false;"
assert old_pfs2 in s, "P19 profile save anchor missing"
s = s.replace(old_pfs2, "if(!post({cmd:'profile_save',name,description:$('#profileDescription').value,fs:session.profile||'NTFS',recursive:!!session.scan_opt.recursive}))return false;")
old_pfs3 = "$('#profileFs').value=session.profile;$('#profileRecursive').checked=!!session.scan_opt.recursive;"
assert old_pfs3 in s, "P19 profile tail anchor missing"
s = s.replace(old_pfs3, "$('#profileRecursive').checked=!!session.scan_opt.recursive;")

# ── P20 AI 轮次闭环：短期上下文多轮迭代 + 脚本目标直开编辑器 + 落地/反馈 ──
old_ag_line = next(l for l in s.split('\n') if l.startswith("function aiGenerate(){"))
new_ag = r'''let aiRound=null;
function aiGenerate(){if(isGenerating){toast('AI 正在生成，请勿重复提交','warn');return;}const prompt=$('#aiPrompt').value.trim();if(!prompt){toast('先描述你想要的命名方式','warn');$('#aiPrompt').focus();return;}const target=$('input[name="aiTarget"]:checked').value;
 if(!aiRound||aiRound.target!==target||aiRound.ask!==prompt){aiRound={target:target,ask:prompt,history:[]};}
 $('#aiError').style.display='none';$('#aiThinking').classList.add('show');$('#aiConversation').classList.add('show');$('#aiConversation').insertAdjacentHTML('beforeend',`<div class="ai-bubble user">${esc(prompt)}</div>`);
 isGenerating=true;const btn=$('[data-action="ai-generate"]');if(btn)btn.disabled=true;
 if(!post({cmd:'ai_generate',prompt,target,round:aiRound})){isGenerating=false;$('#aiThinking').classList.remove('show');if(btn)btn.disabled=false;$('#aiError').textContent='当前未连接宿主，无法提交 AI 生成请求。';$('#aiError').style.display='block';}}
function aiFeedbackOpen(){const box=$('#aiFeedbackBox');if(box){box.style.display='block';const n=$('#aiFeedbackNote');if(n)n.focus();}}
function aiFeedbackSend(){if(!aiRound||isGenerating)return;const noteEl=$('#aiFeedbackNote');const note=noteEl?noteEl.value.trim():'';
 const preview=(session.rows||[]).slice(0,8).map(r=>({from:r.from_name,to:r.to_name,status:r.status}));
 aiRound.history.push({kind:'feedback',text:note,preview:preview});
 const box=$('#aiFeedbackBox');if(box)box.style.display='none';if(noteEl)noteEl.value='';
 $('#aiConversation').insertAdjacentHTML('beforeend',`<div class="ai-bubble user">${esc('（反馈调整）'+(note||'按预览结果再调整'))}</div>`);
 isGenerating=true;$('#aiThinking').classList.add('show');const btn=$('[data-action="ai-generate"]');if(btn)btn.disabled=true;
 if(!post({cmd:'ai_generate',prompt:aiRound.ask,target:aiRound.target,round:aiRound})){isGenerating=false;$('#aiThinking').classList.remove('show');if(btn)btn.disabled=false;}}
function aiRoundDone(){aiRound=null;$('#aiConversation').innerHTML='';$('#aiConversation').classList.remove('show');$('#aiError').style.display='none';closeDrawer();toast('规则已落地，本对话轮结束','success');}'''
s = s.replace(old_ag_line, new_ag, 1)

old_ar_line = next(l for l in s.split('\n') if l.startswith("function aiResult(msg){"))
new_ar = r'''function aiGenerateDone(msg){isGenerating=false;$('#aiThinking').classList.remove('show');const btn=$('[data-action="ai-generate"]');if(btn)btn.disabled=false;
 $('#aiError').style.display='none';$('#aiConversation').classList.add('show');$('#aiConversation').insertAdjacentHTML('beforeend',`<div class="ai-bubble">${esc(msg.message||'生成结果已返回，已自动填入规则组。')}</div>`);
 if(aiRound&&msg.target)aiRound.target=msg.target;
 if(msg.target==='script'||msg.target==='jscript'){const rule=(session.rules||[]).find(x=>x.id==='ai-script'||x.id==='ai-jscript');if(rule)openRuleModal(clone(rule));}
 $('#aiRoundOps')?.remove();$('#aiFeedbackBox')?.remove();
 $('#aiConversation').insertAdjacentHTML('beforeend','<div id="aiRoundOps" style="display:flex;gap:8px;margin-top:8px"><button class="btn btn-sm btn-primary" id="aiRoundDoneBtn">就这样，规则已落地</button><button class="btn btn-sm" id="aiFeedbackBtn">反馈调整…</button></div><div id="aiFeedbackBox" style="display:none;margin-top:8px"><textarea id="aiFeedbackNote" class="control textarea" rows="2" placeholder="补充说明（可留空）：哪里不对、想要什么效果…"></textarea><button class="btn btn-sm" id="aiFeedbackSendBtn" style="margin-top:6px">发送反馈并重新生成</button></div>');
 const d=$('#aiRoundDoneBtn');if(d)d.addEventListener('click',aiRoundDone);
 const f=$('#aiFeedbackBtn');if(f)f.addEventListener('click',aiFeedbackOpen);
 const fs=$('#aiFeedbackSendBtn');if(fs)fs.addEventListener('click',aiFeedbackSend);
 toast('AI 已返回并自动填入规则组','success');}
function aiResult(msg){if(msg.ok){aiGenerateDone(msg);return;}isGenerating=false;$('#aiThinking').classList.remove('show');const btn=$('[data-action="ai-generate"]');if(btn)btn.disabled=false;
 const e=msg.error||'AI 生成失败';$('#aiError').textContent=e;$('#aiError').style.display='block';const low=e.toLowerCase();if(e.includes('NOT_CONFIGURED')||low.includes('credential')||low.includes('deployment'))$('#aiError').textContent=e+' · 请检查 AI 部署地址与凭据设置。';else if(low.includes('sidecar'))$('#aiError').textContent=e+' · 侧车未就绪，AI 入口暂不可用。';}'''
s = s.replace(old_ar_line, new_ar, 1)


# ── P21 顶栏：去"本地文件处理"小字；AI 助手移到 帮助/设置 之后（最右，防误点设置）──
old21 = "   <span class=\"top-hint\">本地文件处理 · 不上传文件</span>\n"
assert old21 in s, "P21 hint anchor missing"
s = s.replace(old21, "", 1)
old21b = ("   <button class=\"btn btn-rose btn-sm top-ai-btn\" data-action=\"ai-open\"><svg><use href=\"#i-spark\"/></svg>AI 助手</button>\n"
          "   <button class=\"icon-btn\" title=\"规则与模板帮助\" data-action=\"help\" aria-label=\"规则与模板帮助\"><svg><use href=\"#i-book\"/></svg></button>\n"
          "   <button class=\"icon-btn\" title=\"设置\" data-action=\"settings\" aria-label=\"设置\"><svg><use href=\"#i-settings\"/></svg></button>\n")
new21b = ("   <button class=\"icon-btn\" title=\"规则与模板帮助\" data-action=\"help\" aria-label=\"规则与模板帮助\"><svg><use href=\"#i-book\"/></svg></button>\n"
          "   <button class=\"icon-btn\" title=\"设置\" data-action=\"settings\" aria-label=\"设置\"><svg><use href=\"#i-settings\"/></svg></button>\n"
          "   <button class=\"btn btn-rose btn-sm top-ai-btn\" data-action=\"ai-open\"><svg><use href=\"#i-spark\"/></svg>AI 助手</button>\n")
assert old21b in s, "P21 topbar anchor missing"
s = s.replace(old21b, new21b, 1)

# ── P22 去 "Rename workspace" 徽标 ──
old22 = "<span class=\"page-kicker\"><i class=\"dot\"></i> Rename workspace</span>"
assert old22 in s, "P22 anchor missing"
s = s.replace(old22, "", 1)

# ── P23 去 扫描范围行右侧小字 ──
old23 = "  <span class=\"scan-note\">档案会影响非法字符、保留名与长度校验</span>\n"
assert old23 in s, "P23 anchor missing"
s = s.replace(old23, "", 1)

# ── P24 去 改名计划副标题（HTML + JS 回填）──
old24 = "<p id=\"previewCaption\">扫描文件夹后，这里会列出每一项的改名前后结果</p>"
assert old24 in s, "P24 html anchor missing"
s = s.replace(old24, "", 1)
old24b = re.search(r" \$\('#previewCaption'\)\.textContent=[^\n]+\n", s)
assert old24b, "P24 js anchor missing"
s = s.replace(old24b.group(0), "", 1)

# ── P25 去独奏（按钮 + 菜单项 + renderAll 引用）──
old25 = "<button class=\"btn btn-sm\" data-action=\"restore-solo\" id=\"restoreSoloBtn\" disabled>恢复独奏</button>"
assert old25 in s, "P25 solo button anchor missing"
s = s.replace(old25, "", 1)
old25b = "$('#restoreSoloBtn').disabled=!soloActive;"
assert old25b in s, "P25 renderAll anchor missing"
s = s.replace(old25b, "", 1)
old25c = "<button class=\"btn btn-sm btn-rose\" data-simple-op=\"solo\">独奏所选</button>"
assert old25c in s, "P25 menu anchor missing"
s = s.replace(old25c, "", 1)
old25d = "<div class=\"field-hint\" style=\"margin-top:10px\">独奏会暂时只保留所选规则启用；恢复后所有规则恢复启用。</div>"
assert old25d in s, "P25 menu hint anchor missing"
s = s.replace(old25d, "", 1)

# ── P26 删除 规则组 Profile 区（整块面板）+ 所有 JS 引用 ──
old26 = re.search(r'   <section class="panel rule-type-card">[\s\S]*?</section>\n', s)
assert old26, "P26 section anchor missing"
s = s.replace(old26.group(0), "", 1)
old26b = "$('#profileLoadBtn').disabled=!$('#profileSelect').value;"
assert old26b in s, "P26 renderAll anchor missing"
s = s.replace(old26b, "", 1)
old26c = ("const ps=$('#profileSelect'),pv=ps.value;"
          "ps.innerHTML='<option value=\"\">选择已保存配置</option>'+session.profiles.map(v=>`<option value=\"${esc(v)}\">${esc(v)}</option>`).join('');"
          "if(session.profiles.includes(pv))ps.value=pv;"
          "$('#profileLoadBtn').disabled=!ps.value;")
assert old26c in s, "P26 renderViews anchor missing"
s = s.replace(old26c, "", 1)
old26d = "if(e.target.matches('#profileSelect'))$('#profileLoadBtn').disabled=!e.target.value;"
assert old26d in s, "P26 change anchor missing"
s = s.replace(old26d, "", 1)

# ── P27 子目录层级输入加宽（"不限"不再压字）──
old27 = ".depth-wrap input{width:46px;"
assert old27 in s, "P27 css anchor missing"
s = s.replace(old27, ".depth-wrap input{width:64px;", 1)

# ── P28 规则行鼠标拖动排序 ──
old28 = "`<div class=\"rule-item ${activeRule===r.id?'active':''}\" data-rule-id=\"${esc(r.id)}\">"
assert old28 in s, "P28 item anchor missing"
s = s.replace(old28, "`<div class=\"rule-item ${activeRule===r.id?'active':''}\" draggable=\"true\" data-rule-id=\"${esc(r.id)}\">", 1)
old28b = "document.addEventListener('change',e=>{"
assert old28b in s, "P28 change anchor missing"
drag_js = (
    "(function(){const rl=document.getElementById('ruleList');if(!rl)return;let dragId=null;\n"
    "rl.addEventListener('dragstart',e=>{const it=e.target.closest('.rule-item');if(!it)return;dragId=it.dataset.ruleId;if(e.dataTransfer){e.dataTransfer.effectAllowed='move';try{e.dataTransfer.setData('text/plain',dragId);}catch(_){}}});\n"
    "rl.addEventListener('dragover',e=>{if(dragId)e.preventDefault();});\n"
    "rl.addEventListener('drop',e=>{e.preventDefault();const it=e.target.closest('.rule-item');if(!it||!dragId)return;const to=it.dataset.ruleId;if(to===dragId)return;\n"
    " const ids=session.rules.map(r=>r.id);const from=ids.indexOf(dragId);const ti=ids.indexOf(to);if(from<0||ti<0)return;\n"
    " ids.splice(ti,0,ids.splice(from,1)[0]);dragId=null;post({cmd:'reorder_rules',order:ids});});})();\n"
)
s = s.replace(old28b, drag_js + old28b, 1)


# ── P29 清除独奏/Profile 残留死代码（UI 已删，避免读空元素）──
old29a = "case'restore-solo':ruleOp('restore',[],true);break;"
assert old29a in s, "P29 case anchor missing"
s = s.replace(old29a, "", 1)
old29b = re.search(r"function loadProfile\(\)\{[^\n]*\}\n", s)
assert old29b, "P29 loadProfile anchor missing"
s = s.replace(old29b.group(0), "", 1)


# ── P30 移除根目录后重扫或清空（此前只删数组，表格残留旧数据）──
old30a = "case'remove-root':roots.splice(idx,1);renderRootChips();$('#rootCount').textContent=roots.length+' 个目录';break;"
assert old30a in s, "P30 remove-root anchor missing"
s = s.replace(old30a,
  "case'remove-root':roots.splice(idx,1);renderRootChips();$('#rootCount').textContent=roots.length+' 项';"
  "if(roots.length)scan();else post({cmd:'clear'});break;", 1)

# ── P31 删除 当前视图/保存视图/删除 三个无用控件 ──
old31 = re.search(r'\s*<select class="select-compact" id="savedViewSelect"[\s\S]*?data-action="remove-view"[^>]*>.*?</button>', s)
assert old31, "P31 view controls anchor missing"
s = s.replace(old31.group(0), "", 1)
# 清理相关 JS 引用
for frag in ["$('#removeViewBtn').disabled=!$('#savedViewSelect').value;",
             "$('#removeViewBtn').disabled=!sel.value;",
             "if(e.target.matches('#savedViewSelect'))$('#removeViewBtn').disabled=!e.target.value;"]:
    s = s.replace(frag, "")
old31b = re.search(r"const sel=\$\(\'#savedViewSelect\'\),current=sel\.value;sel\.innerHTML=[^\n]*?;if\(session\.views\.some\(v=>v\.name===current\)\)sel\.value=current;", s)
if old31b:
    s = s.replace(old31b.group(0), "")

# ── P32 列宽：名称列按比例填满，去掉写死的 max-width ──
reps32 = [
 ('<th>当前名称</th>', '<th style="width:34%">当前名称</th>'),
 ('<th>新名称</th>', '<th style="width:30%">新名称</th>'),
 ('.file-name{max-width:215px;', '.file-name{max-width:none;'),
 ('.file-path{font-size:9px;color:#aaa7b2;margin-top:3px;max-width:215px;', '.file-path{font-size:9px;color:#aaa7b2;margin-top:3px;max-width:none;'),
 ('.to-name{font-size:10px;color:#3e8c88;font-weight:650;max-width:210px;', '.to-name{font-size:10px;color:#3e8c88;font-weight:650;max-width:none;'),
 ('.to-dir{font-size:9px;color:#aaa7b2;max-width:135px;', '.to-dir{font-size:9px;color:#aaa7b2;max-width:none;'),
 ('.status-detail{max-width:155px;', '.status-detail{max-width:none;'),
]
for a, b in reps32:
    assert a in s, "P32 anchor missing: " + a[:40]
    s = s.replace(a, b, 1)


# ── P33 移除 Aine 脚本规则（只保留 JS 脚本）──
old33a = "csv_map:'CSV 映射',script:'Aine 脚本',jscript:'JS 脚本'};"
assert old33a in s, "P33 KIND anchor missing"
s = s.replace(old33a, "csv_map:'CSV 映射',jscript:'JS 脚本'};", 1)

old33b = " script:[['source','Aine 源码','code']],\n jscript:[['source','JavaScript 源码（function rename(ctx) 返回新文件名）','code']]"
assert old33b in s, "P33 PARAMS anchor missing"
s = s.replace(old33b, " jscript:[['source','JavaScript 源码（function rename(ctx) 返回新文件名）','code']]", 1)

old33c = '<label class="checkline"><input type="radio" name="aiTarget" value="script">Aine 脚本</label>'
assert old33c in s, "P33 radio anchor missing"
s = s.replace(old33c, "", 1)

old33d = "${(kind==='script'||kind==='jscript')?'<div class=\"field\"><button type=\"button\" class=\"btn btn-sm\" id=\"scriptTestBtn\">'+(kind==='jscript'?'试跑 · 本地样例':'试跑 · 基础结构检查')+'</button><div id=\"scriptTestOut\" class=\"notice\" style=\"display:none;margin-top:8px;white-space:pre-wrap\"></div></div>':''}"
assert old33d in s, "P33 test button anchor missing"
s = s.replace(old33d,
  "${kind==='jscript'?'<div class=\"field\"><button type=\"button\" class=\"btn btn-sm\" id=\"scriptTestBtn\">试跑 · 本地样例</button><div id=\"scriptTestOut\" class=\"notice\" style=\"display:none;margin-top:8px;white-space:pre-wrap\"></div></div>':''}", 1)

old33e = "${isJs?'JavaScript 源码规则：本地执行，输出完整目标名':script?'Aine 源码规则':'规则顺序决定应用顺序'}"
assert old33e in s, "P33 hint anchor missing"
s = s.replace(old33e, "${isJs?'JavaScript 源码规则：本地执行，输出完整目标名':'规则顺序决定应用顺序'}", 1)

old33f = "if(r.kind==='script'&&!r.params.source){toast('请先编写 Aine 源码','warn');return;}"
assert old33f in s, "P33 saveRule anchor missing"
s = s.replace(old33f, "", 1)

# 试跑函数去掉 Aine 分支（只保留 JS 本地样例）
old33g = re.search(r"function testScript\(\)\{const kind=editingRule&&editingRule\.kind;.*?if\(!post\(\{cmd:'script_test',source:code\}\)\)return;\}", s, re.S)
assert old33g, "P33 testScript anchor missing"
new_ts = ("function testScript(){const kind=editingRule&&editingRule.kind;const box=$('#scriptTestOut');const code=$('#ruleFormBody [name=\"source\"]')?.value||'';\n"
 " const samples=[{name:'IMG_1001.jpg',ext:'jpg',dir:'D:/photos',index:1},{name:'report.pdf',ext:'pdf',dir:'D:/docs',index:2},{name:' IMG_ 2.PNG ',ext:'PNG',dir:'D:/photos',index:3}];\n"
 " if(kind!=='jscript'){return;}\n"
 " let fn=null;try{fn=jsFactory(code);}catch(e){if(box){box.style.display='block';box.className='notice error';box.textContent='JS 语法错误：'+e.message;}toast('JS 语法错误：'+e.message,'error');return;}\n"
 " const lines=[];let ok=0;for(const sp of samples){let out='';try{const v=fn(Object.assign({},sp));out=(typeof v==='string')?v:String(v);}catch(e){out='(运行错误: '+e.message+')';}\n"
 "  const hit=out&&out!==sp.name;if(hit)ok++;lines.push((hit?'✓ ':'· ')+sp.name+' → '+out);}\n"
 " if(box){box.style.display='block';box.className='notice '+(ok?'success':'info');box.textContent='本地样例试跑：\\n'+lines.join('\\n');}\n"
 " toast('JS 试跑完成（'+ok+'/3 生效）',ok?'success':'warn');}")
s = s.replace(old33g.group(0), new_ts, 1)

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
