//! Dashboard — embedded dark UI HTML.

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

/* Build cards */
.build-list { display:flex; flex-direction:column; gap:12px; }
.section-title { font-size:13px; text-transform:uppercase; letter-spacing:1px; color:var(--muted); margin:8px 0 16px; }
.build-card {
  background:linear-gradient(180deg, rgba(30,30,55,0.4), rgba(15,15,30,0.5));
  border:1px solid var(--border); border-radius:14px; padding:16px 20px;
  display:flex; align-items:center; gap:16px; cursor:pointer;
  transition:border-color .2s, transform .15s;
}
.build-card:hover { border-color:rgba(99,102,241,0.4); transform:translateY(-1px); }
.build-status { width:12px; height:12px; border-radius:50%; flex-shrink:0; }
.build-status.success { background:var(--green); box-shadow:0 0 12px rgba(34,197,94,0.5); }
.build-status.failed { background:var(--red); box-shadow:0 0 12px rgba(239,68,68,0.5); }
.build-status.running { background:var(--yellow); box-shadow:0 0 12px rgba(245,158,11,0.5); animation:pulse 1s infinite; }
.build-status.queued { background:var(--muted); }
.build-info { flex:1; }
.build-info .name { font-weight:600; font-size:15px; }
.build-info .meta { font-size:12px; color:var(--muted); margin-top:3px; }
.build-progress { width:180px; flex-shrink:0; }
.progress-bar { height:6px; border-radius:4px; background:rgba(255,255,255,0.06); overflow:hidden; }
.progress-fill { height:100%; border-radius:4px; background:linear-gradient(90deg,#6366f1,#a78bfa); transition:width .4s; }
.build-time { font-size:12px; color:var(--muted); text-align:right; width:90px; flex-shrink:0; }

/* Detail view */
#detail { display:none; margin-top:16px; }
.back-btn {
  background:none; border:1px solid var(--border); color:var(--muted); cursor:pointer;
  padding:8px 16px; border-radius:10px; font-size:13px; margin-bottom:20px;
}
.back-btn:hover { border-color:rgba(99,102,241,0.4); color:var(--text); }
.stage-block { margin-bottom:20px; }
.stage-header { display:flex; align-items:center; gap:12px; padding:12px 0; }
.stage-header .stage-name { font-weight:600; font-size:15px; }
.stage-status { font-size:11px; padding:3px 10px; border-radius:12px; }
.stage-status.success { background:rgba(34,197,94,0.15); color:var(--green); }
.stage-status.failed { background:rgba(239,68,68,0.15); color:var(--red); }
.stage-status.running { background:rgba(245,158,11,0.15); color:var(--yellow); }
.stage-status.skipped { background:rgba(139,143,168,0.15); color:var(--muted); }
.stage-logs {
  background:#08080f; border:1px solid var(--border); border-radius:12px;
  padding:16px; font-family:'JetBrains Mono',monospace; font-size:12px;
  max-height:300px; overflow-y:auto; white-space:pre-wrap;
}
.log-line { color:#94a3b8; line-height:1.7; }
.log-line.stderr { color:#fca5a5; }
.log-line.info { color:#a5b4fc; }

/* Empty state */
.empty { text-align:center; padding:60px 0; color:var(--muted); }
.empty .icon { font-size:40px; margin-bottom:12px; }

/* Responsive */
@media (max-width:768px) {
  #app { padding:16px; }
  .build-progress { width:100%; }
  .build-time { display:none; }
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
    <div class="stat-card"><div class="label">Running</div><div class="value" id="stat-running" style="color:var(--yellow)">—</div></div>
  </div>

  <div id="list-view">
    <div class="section-title">📜 Recent Builds</div>
    <div class="build-list" id="build-list">
      <div class="empty"><div class="icon">🚀</div>No builds yet. Push to the repo or click "Run Pipeline".</div>
    </div>
  </div>

  <div id="detail">
    <button class="back-btn" onclick="showList()">← Back</button>
    <div id="detail-content"></div>
  </div>
</div>

<script>
let ws;
let currentBuildId = null;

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
      if (currentBuildId && (ev.event === 'stage_start' || ev.event === 'stage_done' || ev.event === 'stage_fail')) {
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

function renderBuilds(builds) {
  const list = document.getElementById('build-list');
  if (builds.length === 0) {
    list.innerHTML = '<div class="empty"><div class="icon">🚀</div>No builds yet. Push to the repo or click "Run Pipeline".</div>';
  } else {
    list.innerHTML = builds.map(b => `
      <div class="build-card" onclick="openBuild(${b.id})">
        <div class="build-status ${b.status}"></div>
        <div class="build-info">
          <div class="name">${escapeHtml(b.pipeline)}</div>
          <div class="meta">#${b.id} · ${b.trigger} · ${b.started}</div>
        </div>
        <div class="build-progress">
          <div class="progress-bar"><div class="progress-fill" style="width:${b.stages_total ? Math.round(b.stages_passed/b.stages_total*100) : 0}%"></div></div>
        </div>
        <div class="build-time">
          <div style="font-weight:600;color:${b.status==='success'?'var(--green)':b.status==='failed'?'var(--red)':'var(--yellow)'}">${b.status.toUpperCase()}</div>
          <div style="margin-top:3px">${b.duration_ms ? (b.duration_ms/1000).toFixed(1)+'s' : '—'}</div>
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
  document.getElementById('list-view').style.display = 'none';
  document.getElementById('detail').style.display = 'block';
  await refreshDetail();
}

async function refreshDetail() {
  if (!currentBuildId) return;
  try {
    const res = await fetch(`/api/builds/${currentBuildId}`);
    const data = await res.json();
    const el = document.getElementById('detail-content');
    el.innerHTML = data.stages.map(s => `
      <div class="stage-block">
        <div class="stage-header">
          <span class="stage-status ${s.status}">${s.status.toUpperCase()}</span>
          <span class="stage-name">${escapeHtml(s.name)}</span>
          <span style="flex:1"></span>
          <span style="font-size:12px;color:var(--muted)">${s.duration_ms ? (s.duration_ms/1000).toFixed(1)+'s' : ''}</span>
        </div>
        <div class="stage-logs" id="stage-logs-${s.id}">
          ${(s.logs || []).map(l => `<div class="log-line ${l.stream}"><span style="color:var(--muted)">[${l.ts}]</span> ${escapeHtml(l.line)}</div>`).join('')}
        </div>
      </div>
    `).join('');
  } catch (e) { console.error(e); }
}

function appendLog(ev) {
  if (!currentBuildId) return;
  const el = document.getElementById(`stage-logs-${ev.stage_id}`);
  if (el) {
    el.innerHTML += `<div class="log-line ${ev.stream}"><span style="color:var(--muted)">[${ev.ts}]</span> ${escapeHtml(ev.line)}</div>`;
    el.scrollTop = el.scrollHeight;
  }
}

function showList() {
  currentBuildId = null;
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
  if (!s) return '';
  return s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

connect();
refreshBuilds();
setInterval(refreshBuilds, 3000);
</script>
</body>
</html>"#;
