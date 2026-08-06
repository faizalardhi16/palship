//! Dashboard — embedded dark UI HTML (v0.2.0, Jenkins Blue Ocean style).
//!
//! v0.2.0: horizontal pipeline segments per build (green/red/yellow/gray),
//! clickable stage segments → live logs, WebSocket realtime.

pub const HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Palship — CI/CD</title>
<style>
:root {
  --bg: #08080f;
  --surface: #0d0d1a;
  --surface2: #12122a;
  --border: rgba(120,120,180,0.15);
  --text: #e2e8f0;
  --muted: #8b8fa8;
  --accent: #6366f1;
  --accent2: #7c3aed;
  --green: #22c55e;
  --yellow: #f59e0b;
  --red: #ef4444;
  --gray: #3f3f5a;
  --cyan: #06b6d4;
}
* { margin:0; padding:0; box-sizing:border-box; }
body { background:var(--bg); color:var(--text); font-family:'Inter',system-ui,sans-serif; min-height:100vh; }
body::before {
  content:''; position:fixed; inset:0; z-index:-1;
  background:
    radial-gradient(600px 300px at 10% -10%, rgba(99,102,241,0.12), transparent 70%),
    radial-gradient(500px 300px at 100% 0%, rgba(124,58,237,0.10), transparent 70%);
}
#app { max-width: 1200px; margin: 0 auto; padding: 24px 32px 60px; }

/* Header */
header { display:flex; align-items:center; gap:16px; padding:20px 0 28px; }
header h1 {
  font-size:24px; font-weight:800; letter-spacing:-0.5px;
  background:linear-gradient(135deg,#818cf8,#c084fc);
  -webkit-background-clip:text; -webkit-text-fill-color:transparent;
}
header .badge {
  font-size:11px; padding:4px 12px; border-radius:20px;
  background:rgba(99,102,241,0.12); color:#a5b4fc; border:1px solid rgba(99,102,241,0.3);
}
header .status-dot { width:10px; height:10px; border-radius:50%; background:var(--green); animation:pulse 2s infinite; }
@keyframes pulse { 0%,100%{opacity:1} 50%{opacity:.35} }
header .spacer { flex:1; }
.btn-primary {
  height:44px; padding:0 24px; border:none; border-radius:12px; cursor:pointer;
  background:linear-gradient(135deg,#6366f1,#7c3aed); color:#fff; font-weight:600; font-size:14px;
  box-shadow:0 8px 28px rgba(99,102,241,0.35), inset 0 1px 0 rgba(255,255,255,0.2);
  transition:transform .15s, box-shadow .15s;
}
.btn-primary:hover { transform:translateY(-1px); box-shadow:0 12px 32px rgba(99,102,241,0.45), inset 0 1px 0 rgba(255,255,255,0.2); }
.btn-primary:active { transform:translateY(0); }
.btn-primary:disabled { opacity:.6; cursor:not-allowed; transform:none; }

/* Stats row */
.stats { display:grid; grid-template-columns:repeat(auto-fit,minmax(180px,1fr)); gap:16px; margin-bottom:32px; }
.stat-card {
  background:linear-gradient(180deg, rgba(30,30,55,0.5), rgba(15,15,30,0.6));
  border:1px solid var(--border); border-radius:16px; padding:18px 20px;
  box-shadow:0 4px 20px rgba(0,0,0,0.3), inset 0 1px 0 rgba(255,255,255,0.04);
}
.stat-card .label { font-size:12px; color:var(--muted); text-transform:uppercase; letter-spacing:0.8px; }
.stat-card .value { font-size:26px; font-weight:800; margin-top:6px; }
.stat-card .value.green { color:var(--green); }
.stat-card .value.red { color:var(--red); }
.stat-card .value.accent { color:#a5b4fc; }
.stat-card .value.yellow { color:var(--yellow); }

/* Build cards */
.build-list { display:flex; flex-direction:column; gap:14px; }
.section-title { font-size:13px; text-transform:uppercase; letter-spacing:1px; color:var(--muted); margin:8px 0 16px; }
.build-card {
  background:linear-gradient(180deg, rgba(30,30,55,0.4), rgba(15,15,30,0.5));
  border:1px solid var(--border); border-radius:14px; padding:16px 20px;
  cursor:pointer;
  transition:border-color .2s, transform .15s;
}
.build-card:hover { border-color:rgba(99,102,241,0.4); transform:translateY(-1px); }
.build-card .row1 { display:flex; align-items:center; gap:14px; }
.build-status { width:12px; height:12px; border-radius:50%; flex-shrink:0; }
.build-status.success { background:var(--green); box-shadow:0 0 12px rgba(34,197,94,0.5); }
.build-status.failed { background:var(--red); box-shadow:0 0 12px rgba(239,68,68,0.5); }
.build-status.running { background:var(--yellow); box-shadow:0 0 12px rgba(245,158,11,0.5); animation:pulse 1s infinite; }
.build-status.queued { background:var(--muted); }
.build-info { flex:1; }
.build-info .name { font-weight:600; font-size:15px; }
.build-info .meta { font-size:12px; color:var(--muted); margin-top:3px; }
.build-time { font-size:12px; color:var(--muted); text-align:right; flex-shrink:0; }
.build-time .st { font-weight:700; font-size:13px; }
.build-time .st.success { color:var(--green); }
.build-time .st.failed { color:var(--red); }
.build-time .st.running { color:var(--yellow); }
.build-time .st.queued { color:var(--muted); }

/* ═══ Jenkins Blue Ocean pipeline strip ═══ */
.pipeline-strip {
  display:flex; gap:0; margin-top:14px; border-radius:8px; overflow:hidden;
  background:rgba(255,255,255,0.03); border:1px solid var(--border);
}
.pipe-seg {
  flex:1; min-width:0; padding:10px 8px; text-align:center;
  font-size:11px; font-weight:700; letter-spacing:0.3px;
  color:#cbd5e1; cursor:pointer; position:relative;
  border-right:1px solid rgba(0,0,0,0.35);
  transition:filter .15s, opacity .15s;
  display:flex; flex-direction:column; align-items:center; gap:4px;
}
.pipe-seg:last-child { border-right:none; }
.pipe-seg .seg-arrow { font-size:10px; opacity:.7; }
.pipe-seg:hover { filter:brightness(1.25); }
.pipe-seg .seg-name {
  overflow:hidden; text-overflow:ellipsis; white-space:nowrap; max-width:100%;
}
.pipe-seg.success { background:linear-gradient(180deg,#16a34a,#15803d); }
.pipe-seg.failed { background:linear-gradient(180deg,#dc2626,#b91c1c); }
.pipe-seg.running { background:linear-gradient(180deg,#d97706,#b45309); animation:pulse 1.2s infinite; }
.pipe-seg.queued { background:linear-gradient(180deg,#475569,#334155); color:#94a3b8; }
.pipe-seg.skipped { background:linear-gradient(180deg,#3f3f5a,#2e2e45); color:#8b8fa8; }
.pipe-seg.success .seg-arrow { color:#4ade80; }
.pipe-seg.failed .seg-arrow { color:#fca5a5; }

/* Legend */
.legend { display:flex; gap:16px; margin:18px 0 4px; font-size:11px; color:var(--muted); flex-wrap:wrap; }
.legend .lg { display:flex; align-items:center; gap:6px; }
.legend .dot { width:10px; height:10px; border-radius:3px; }
.legend .dot.success { background:var(--green); }
.legend .dot.failed { background:var(--red); }
.legend .dot.running { background:var(--yellow); }
.legend .dot.skipped { background:var(--gray); }
.legend .dot.queued { background:#475569; }

/* Detail view */
#detail { display:none; margin-top:16px; }
.back-btn {
  background:none; border:1px solid var(--border); color:var(--muted); cursor:pointer;
  padding:8px 16px; border-radius:10px; font-size:13px; margin-bottom:20px;
}
.back-btn:hover { border-color:rgba(99,102,241,0.4); color:var(--text); }

/* Detail pipeline — big clickable segments */
#detail-pipeline {
  display:flex; gap:0; border-radius:12px; overflow:hidden; margin-bottom:24px;
  background:rgba(255,255,255,0.03); border:1px solid var(--border);
}
#detail-pipeline .pipe-seg { padding:16px 10px; font-size:12px; }
#detail-pipeline .pipe-seg.active { outline:2px solid #fff; outline-offset:-2px; z-index:1; }
#detail-pipeline .pipe-seg .seg-dur { font-weight:500; font-size:10px; opacity:.85; }

/* Stage logs */
.stage-logs {
  background:#08080f; border:1px solid var(--border); border-radius:12px;
  padding:16px; font-family:'JetBrains Mono',monospace; font-size:12px;
  max-height:420px; overflow-y:auto; white-space:pre-wrap;
}
.log-line { color:#94a3b8; line-height:1.7; }
.log-line.stderr { color:#fca5a5; }
.log-line.info { color:#a5b4fc; }
.log-line .ts { color:var(--muted); }
.log-cursor { display:inline-block; width:8px; height:14px; background:var(--accent); vertical-align:middle; animation:blink 1s steps(1) infinite; }
@keyframes blink { 50% { opacity:0; } }

/* Empty state */
.empty { text-align:center; padding:60px 0; color:var(--muted); }
.empty .icon { font-size:40px; margin-bottom:12px; }

/* Responsive */
@media (max-width:768px) {
  #app { padding:16px; }
  .build-time { display:none; }
  .pipe-seg { font-size:10px; padding:8px 4px; }
}
</style>
</head>
<body>
<div id="app">
  <header>
    <h1>⚡ Palship</h1>
    <span class="badge">CI/CD</span>
    <div class="status-dot" id="status-dot"></div>
    <span class="spacer"></span>
    <button class="btn-primary" onclick="triggerRun()">▶ Run Pipeline</button>
  </header>

  <div class="stats">
    <div class="stat-card"><div class="label">Total Builds</div><div class="value accent" id="stat-total">—</div></div>
    <div class="stat-card"><div class="label">Success</div><div class="value green" id="stat-success">—</div></div>
    <div class="stat-card"><div class="label">Failed</div><div class="value red" id="stat-failed">—</div></div>
    <div class="stat-card"><div class="label">Running</div><div class="value yellow" id="stat-running">—</div></div>
  </div>

  <div id="list-view">
    <div class="section-title">📜 Recent Builds</div>
    <div class="legend">
      <span class="lg"><span class="dot success"></span> Success</span>
      <span class="lg"><span class="dot failed"></span> Failed</span>
      <span class="lg"><span class="dot running"></span> Running</span>
      <span class="lg"><span class="dot skipped"></span> Skipped</span>
      <span class="lg"><span class="dot queued"></span> Queued</span>
    </div>
    <div class="build-list" id="build-list">
      <div class="empty"><div class="icon">🚀</div>No builds yet. Push to the repo or click "Run Pipeline".</div>
    </div>
  </div>

  <div id="detail">
    <button class="back-btn" onclick="showList()">← Back</button>
    <div id="detail-header"></div>
    <div id="detail-pipeline"></div>
    <div id="stage-logs" class="stage-logs">
      <div class="log-line info">Select a stage above to view its log.</div>
    </div>
  </div>
</div>

<script>
let ws;
let currentBuildId = null;
let selectedStageId = null;

const STATUS_ICON = { success:'✅', failed:'❌', running:'⏳', queued:'🔵', skipped:'⏭️' };
const STATUS_ORDER = { queued:0, running:1, success:2, failed:3, skipped:4 };

function connect() {
  ws = new WebSocket(`ws://${location.host}/ws`);
  ws.onopen = () => {
    document.getElementById('status-dot').style.background = 'var(--green)';
  };
  ws.onclose = () => {
    document.getElementById('status-dot').style.background = 'var(--red)';
    setTimeout(connect, 2000);
  };
  ws.onmessage = e => {
    const ev = JSON.parse(e.data);
    if (ev.event === 'log' && currentBuildId) {
      appendLog(ev);
    } else {
      refreshBuilds();
      if (currentBuildId && (ev.event === 'stage_start' || ev.event === 'stage_done' || ev.event === 'stage_fail' || ev.event === 'stage_skipped')) {
        refreshDetail();
      }
    }
  };
}

async function refreshBuilds() {
  try {
    const res = await fetch('/api/builds');
    const builds = await res.json();
    renderBuilds(builds);
  } catch (e) { console.error(e); }
}

function pipeSeg(st, clickable) {
  const name = escapeHtml(st.name || st[0]);
  const status = st.status || st[1];
  const dur = st.duration_ms != null ? `<div class="seg-dur">${(st.duration_ms/1000).toFixed(1)}s</div>` : '';
  const click = clickable ? `onclick="selectStage(${st.id || 0})" data-sid="${st.id || ''}"` : '';
  return `<div class="pipe-seg ${status}" ${click}>
    <span class="seg-name">${name}</span>
    <span class="seg-arrow">▸</span>
    ${dur}
  </div>`;
}

function renderBuilds(builds) {
  const list = document.getElementById('build-list');
  if (builds.length === 0) {
    list.innerHTML = '<div class="empty"><div class="icon">🚀</div>No builds yet. Push to the repo or click "Run Pipeline".</div>';
  } else {
    list.innerHTML = builds.map(b => `
      <div class="build-card" onclick="openBuild(${b.id})">
        <div class="row1">
          <div class="build-status ${b.status}"></div>
          <div class="build-info">
            <div class="name">${escapeHtml(b.pipeline)} <span style="color:var(--muted);font-weight:400">#${b.id}</span></div>
            <div class="meta">${b.trigger} · ${b.started}${b.branch ? ' · 🌿 ' + escapeHtml(b.branch) : ''}</div>
          </div>
          <div class="build-time">
            <div class="st ${b.status}">${STATUS_ICON[b.status]||''} ${b.status.toUpperCase()}</div>
            <div style="margin-top:3px">${b.duration_ms ? (b.duration_ms/1000).toFixed(1)+'s' : '—'}</div>
          </div>
        </div>
        <div class="pipeline-strip">
          ${b.stage_statuses && b.stage_statuses.length
            ? b.stage_statuses.map(s => pipeSeg(s, false)).join('')
            : `<div class="pipe-seg queued" style="cursor:default"><span class="seg-name">pending</span></div>`}
        </div>
      </div>
    `).join('');
  }
  updateStats(builds);
}

function updateStats(builds) {
  document.getElementById('stat-total').textContent = builds.length;
  document.getElementById('stat-success').textContent = builds.filter(b => b.status === 'success').length;
  document.getElementById('stat-failed').textContent = builds.filter(b => b.status === 'failed').length;
  document.getElementById('stat-running').textContent = builds.filter(b => b.status === 'running' || b.status === 'queued').length;
}

async function openBuild(id) {
  currentBuildId = id;
  selectedStageId = null;
  document.getElementById('list-view').style.display = 'none';
  document.getElementById('detail').style.display = 'block';
  await refreshDetail();
}

async function refreshDetail() {
  if (!currentBuildId) return;
  try {
    const res = await fetch(`/api/builds/${currentBuildId}`);
    const data = await res.json();
    const stages = data.stages || [];
    document.getElementById('detail-header').innerHTML = `
      <div style="font-size:18px;font-weight:800;margin-bottom:16px">
        ${escapeHtml(data.pipeline || 'Build')} <span style="color:var(--muted);font-weight:500">#${data.build_id}</span>
        <span style="float:right;font-size:13px;color:var(--muted);font-weight:400">${escapeHtml(data.trigger||'')}</span>
      </div>`;
    document.getElementById('detail-pipeline').innerHTML = stages.map(s => pipeSeg(s, true)).join('')
      || '<div class="pipe-seg queued"><span class="seg-name">pending</span></div>';
    // Auto-select first stage if nothing selected
    if (!selectedStageId && stages.length) selectStage(stages[0].id);
  } catch (e) { console.error(e); }
}

function selectStage(id) {
  selectedStageId = id;
  document.querySelectorAll('#detail-pipeline .pipe-seg').forEach(el => {
    el.classList.toggle('active', el.dataset.sid == id);
  });
  fetch(`/api/builds/${currentBuildId}`)
    .then(r => r.json())
    .then(data => {
      const st = (data.stages || []).find(s => s.id === id);
      if (!st) return;
      const el = document.getElementById('stage-logs');
      el.innerHTML = (st.logs || []).map(l =>
        `<div class="log-line ${l.stream}"><span class="ts">[${l.ts}]</span> ${escapeHtml(l.line)}</div>`
      ).join('') + '<span class="log-cursor"></span>';
      el.scrollTop = el.scrollHeight;
    })
    .catch(e => console.error(e));
}

function appendLog(ev) {
  if (!currentBuildId || selectedStageId !== ev.stage_id) return;
  const el = document.getElementById('stage-logs');
  if (!el) return;
  // remove cursor, add line, re-add cursor
  el.querySelector('.log-cursor')?.remove();
  el.innerHTML += `<div class="log-line ${ev.stream}"><span class="ts">[${ev.ts}]</span> ${escapeHtml(ev.line)}</div><span class="log-cursor"></span>`;
  el.scrollTop = el.scrollHeight;
}

function showList() {
  currentBuildId = null;
  selectedStageId = null;
  document.getElementById('detail').style.display = 'none';
  document.getElementById('list-view').style.display = 'block';
  refreshBuilds();
}

async function triggerRun() {
  const btn = document.querySelector('.btn-primary');
  btn.disabled = true;
  btn.textContent = '⏳ Triggering...';
  try {
    await fetch('/api/run', { method: 'POST' });
    setTimeout(() => refreshBuilds(), 500);
  } catch (e) { console.error(e); }
  setTimeout(() => { btn.disabled = false; btn.textContent = '▶ Run Pipeline'; }, 1500);
}

function escapeHtml(s) {
  if (s === null || s === undefined) return '';
  return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

connect();
refreshBuilds();
setInterval(refreshBuilds, 3000);
</script>
</body>
</html>"#;
