# Palship — Minimal Self-Hosted CI/CD

Single-binary Rust CI/CD. YAML pipeline, GitHub webhook trigger, Jenkins-style dark realtime dashboard. No Docker, no Jenkins, no JVM — just one binary and a shell.

## Why

- **One binary** (~5MB) — no JVM, no plugins, no Docker daemon
- **Per-project config** — `.palship/pipeline.yml` lives in your repo (like `.github/workflows`)
- **Jenkins Blue Ocean-style dashboard** — horizontal pipeline segments (green/red/yellow/gray), click a stage → live logs
- **Stage conditions** — `if: branch == "main"` gates stages
- **Realtime dashboard** — WebSocket live logs, dark theme
- **Webhook trigger** — GitHub push → auto pipeline
- **Telegram notif** — build ✅/❌ to your chat
- **SQLite storage** — build history + logs survive restarts

## Install

```bash
# Build from source
cargo build --release
sudo cp target/release/palship /usr/local/bin/

# Windows (PowerShell)
Invoke-WebRequest -Uri "https://github.com/faizalardhi16/palship/releases/latest/download/palship.exe" -OutFile "$env:USERPROFILE\tools\palship.exe"
```

## Quick Start

```bash
# 1. Create .palship/pipeline.yml
cd /path/to/project
palship init

# 2. Edit .palship/pipeline.yml
# name: my-app
# stages:
#   - name: Checkout
#     run: git clone --depth 1 --branch $BRANCH $REPO_URL .
#   - name: Install
#     run: npm ci
#   - name: Build
#     run: npm run build
#   - name: Deploy
#     run: ./scripts/deploy.sh
#     if: branch == "main"

# 3. Run manually
palship run

# 4. Serve (webhook + dashboard)
palship serve --dashboard-port 3000 --webhook-port 8080
# → Dashboard: http://localhost:3000
# → Webhook:   http://localhost:8080/webhook
```

## .palship/pipeline.yml

Config lives in `.palship/pipeline.yml` inside your project (v0.2.0). Legacy `pipeline.yml` at project root is still read for backward compatibility.

```yaml
name: my-app
repo: faizalardhi16/my-app       # GitHub repo filter (optional)
branch: main                      # only trigger on this branch
# secret: your-webhook-secret     # GitHub webhook secret (optional)
# telegram_chat: "123456789"      # build notif chat id (optional)

# Pipeline-level env vars — injected into every stage (v0.2.0)
env:
  NODE_ENV: production

stages:
  - name: Checkout
    run: |
      git clone --depth 1 --branch $BRANCH $REPO_URL .
    # if: branch == "main"

  - name: Install
    run: npm ci

  - name: Test
    run: npm test

  - name: Build
    run: npm run build

  - name: Deploy
    run: ./scripts/deploy.sh
    if: branch == "main"          # only runs on main branch

  - name: Notify
    run: ./scripts/notify.sh
    on_failure: true              # run even if previous stage failed
```

### Stage keys

| Key | Description |
|-----|-------------|
| `name` | Stage name (shown on dashboard segment) |
| `run` / `command` | Shell command (v0.2 uses `run`, v0.1 `command` still works) |
| `dir` | Optional subdirectory to run in |
| `if` | Condition gate (v0.2): `branch == "main"`, `branch != "dev"`, `always` |
| `on_failure` | Run even if the previous stage failed |

### Built-in env vars (available in every stage)

| Var | Value |
|-----|-------|
| `$BRANCH` | Triggering branch (webhook) or detected git branch (manual) |
| `$REPO_URL` | `repo:` from pipeline.yml |
| `$PALSHIP_TRIGGER` | `webhook` / `manual` |
| `$NODE_ENV` etc. | Anything in the `env:` map |

Pipeline stops at first failed stage (unless `on_failure: true`). Stages with unmet `if:` conditions are marked **skipped** (gray) on the dashboard — the pipeline continues.

## Dashboard (Jenkins Blue Ocean style)

`http://localhost:3000` — dark UI, WebSocket live:

- Each build shows a **horizontal pipeline strip**: one colored segment per stage
  - 🟢 green = success · 🔴 red = failed · 🟡 yellow = running · ⚫ gray = skipped
- Click a build → big clickable pipeline segments → click a segment → that stage's live logs
- Stats row: total / success / failed / running
- Auto-refresh + WebSocket events; survives reconnect

## GitHub Webhook Setup

1. Run `palship serve`
2. GitHub repo → Settings → Webhooks → Add webhook
3. Payload URL: `http://YOUR-SERVER:8080/webhook`
4. Content type: `application/json`
5. Events: **Just the push event**

Webhook only triggers when `repo` + `branch` match pipeline.yml. The webhook's branch feeds `$BRANCH` and `if:` conditions.

## Telegram Notifications

```bash
export PALSHIP_TELEGRAM_TOKEN=your-bot-token
```

Set `telegram_chat` in pipeline.yml. Bot sends ✅/❌ after each build.

## API

| Route | Method | Description |
|-------|--------|-------------|
| `/` | GET | Dashboard (dark UI) |
| `/api/builds` | GET | Recent builds (+ `stage_statuses` for pipeline view) |
| `/api/builds/:id` | GET | Build detail + logs + pipeline/trigger/branch |
| `/api/run` | POST | Trigger manual run |
| `/webhook` | POST | GitHub webhook |
| `/ws` | GET | WebSocket live events |

## Architecture

```
palship
├── config.rs    → .palship/pipeline.yml parsing, `if:` condition eval
├── store.rs     → SQLite (builds, stages, logs) + branch column (v0.2)
├── runner.rs    → stage executor, env injection, log capture
├── server.rs    → axum: webhook, dashboard, WebSocket, API
└── dashboard.rs → embedded dark UI, Jenkins pipeline segments
```

## Roadmap

- [ ] Cron triggers
- [ ] Secrets vault
- [ ] Matrix builds (multi-env)
- [ ] Webhook signature verification (HMAC)
- [ ] Pipeline templates

## License

MIT
