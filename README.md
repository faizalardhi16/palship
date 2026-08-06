# Palship — Minimal Self-Hosted CI/CD

Single-binary Rust CI/CD. YAML pipeline, GitHub webhook trigger, dark realtime dashboard. No Docker, no Jenkins, no JVM — just one binary and a shell.

## Why

- **One binary** (~7MB) — no JVM, no plugins, no Docker daemon
- **YAML pipeline** — simple stages, shell commands
- **Realtime dashboard** — WebSocket live logs, dark theme
- **Webhook trigger** — GitHub push → auto pipeline
- **Telegram notif** — build ✅/❌ to your chat
- **SQLite storage** — build history + logs survive restarts

## Install

```bash
# Build from source
cargo build --release
sudo cp target/release/palship /usr/local/bin/

# Or download from GitHub releases
```

## Quick Start

```bash
# 1. Create pipeline.yml
cd /path/to/project
palship init

# 2. Edit pipeline.yml
cat pipeline.yml
# name: my-app
# stages:
#   - name: install
#     command: npm ci
#   - name: build
#     command: npm run build
#   - name: deploy
#     command: rsync -avz --delete dist/ /var/www/app/

# 3. Run manually
palship run

# 4. Serve (webhook + dashboard)
palship serve --dashboard-port 3000 --webhook-port 8080
# → Dashboard: http://localhost:3000
# → Webhook:   http://localhost:8080/webhook
```

## pipeline.yml

```yaml
name: my-app
repo: faizalardhi16/my-app       # GitHub repo filter (optional)
branch: main                      # only trigger on this branch
# secret: your-webhook-secret     # GitHub webhook secret (optional)
# telegram_chat: "123456789"      # build notif chat id (optional)

stages:
  - name: install
    command: npm ci
  - name: lint
    command: npm run lint
  - name: test
    command: npm test
  - name: build
    command: npm run build
  - name: deploy
    command: rsync -avz --delete dist/ /var/www/app/
    on_failure: false             # skip this stage if previous failed
```

Pipeline stops at first failed stage. `on_failure: true` stages still run.

## GitHub Webhook Setup

1. Run `palship serve`
2. GitHub repo → Settings → Webhooks → Add webhook
3. Payload URL: `http://YOUR-SERVER:8080/webhook`
4. Content type: `application/json`
5. Events: **Just the push event**

Webhook only triggers when `repo` + `branch` match pipeline.yml.

## Telegram Notifications

```bash
export PALSHIP_TELEGRAM_TOKEN=your-bot-token
```

Set `telegram_chat` in pipeline.yml. Bot sends ✅/❌ after each build.

## API

| Route | Method | Description |
|-------|--------|-------------|
| `/` | GET | Dashboard (dark UI) |
| `/api/builds` | GET | Recent builds |
| `/api/builds/:id` | GET | Build detail + logs |
| `/api/run` | POST | Trigger manual run |
| `/webhook` | POST | GitHub webhook |
| `/ws` | GET | WebSocket live events |

## Architecture

```
palship
├── config.rs    → pipeline.yml parsing
├── store.rs     → SQLite (builds, stages, logs)
├── runner.rs    → stage executor + log capture
├── server.rs    → axum: webhook, dashboard, WebSocket, API
└── dashboard.rs → embedded dark UI (single file)
```

## Roadmap

- [ ] Cron triggers
- [ ] Secrets vault
- [ ] Matrix builds (multi-env)
- [ ] Webhook signature verification (HMAC)
- [ ] Pipeline templates

## License

MIT
