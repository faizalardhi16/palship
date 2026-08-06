//! Runner — execute pipeline stages sequentially, capture logs, notify.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use crate::config::PipelineConfig;
use crate::store::Store;
use crate::server::Broadcast;

/// Run a pipeline. `trigger` is "webhook", "manual", or "cron".
pub async fn run_pipeline(
    dir: &Path,
    cfg: PipelineConfig,
    trigger: &str,
    broadcast: Option<Arc<Broadcast>>,
    store: Option<Arc<Mutex<Store>>>,
) -> anyhow::Result<bool> {
    let (build_id, _) = {
        let mut guard = match &store {
            Some(s) => Some(s.lock().unwrap()),
            None => None,
        };
        (
            guard
                .as_mut()
                .map(|s| s.create_build(&cfg.name, trigger))
                .transpose()?
                .unwrap_or(0),
            guard,
        )
    };

    if let Some(s) = &store {
        s.lock().unwrap().set_build_status(build_id, "running")?;
    }
    emit(broadcast.as_ref(), "build_start", &build_id, &cfg.name, trigger, "running", None);

    let mut all_ok = true;
    let mut prev_ok = true;
    let mut passed = 0usize;
    let total = cfg.stages.len();

    for stage in &cfg.stages {
        // Skip stage if previous failed and this stage requires success
        if !prev_ok && !stage.on_failure {
            let stage_id = match &store {
                Some(s) => {
                    let mut g = s.lock().unwrap();
                    let id = g.create_stage(build_id, &stage.name)?;
                    g.set_stage_status(id, "skipped")?;
                    g.add_log(id, "info", "⏭️ Skipped — previous stage failed")?;
                    id
                }
                None => 0,
            };
            emit(broadcast.as_ref(), "stage_skipped", &build_id, &stage.name, "", "skipped", None);
            continue;
        }

        let stage_id = match &store {
            Some(s) => {
                let mut g = s.lock().unwrap();
                let id = g.create_stage(build_id, &stage.name)?;
                g.set_stage_status(id, "running")?;
                id
            }
            None => 0,
        };
        emit(broadcast.as_ref(), "stage_start", &build_id, &stage.name, "", "running", None);

        log::info!("▶️  Stage: {} — {}", stage.name, stage.command);
        let start = std::time::Instant::now();
        let stage_dir = stage.dir.as_ref().map(|d| dir.join(d)).unwrap_or_else(|| dir.to_path_buf());

        let mut child = match Command::new("sh")
            .arg("-c")
            .arg(&stage.command)
            .current_dir(&stage_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                if let Some(s) = &store {
                    let mut g = s.lock().unwrap();
                    g.set_stage_status(stage_id, "failed")?;
                    g.add_log(stage_id, "error", &format!("Failed to spawn: {e}"))?;
                }
                all_ok = false;
                prev_ok = false;
                emit(broadcast.as_ref(), "stage_fail", &build_id, &stage.name, "", "failed", Some(0));
                break;
            }
        };

        // Read stdout + stderr line by line
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        if let Some(out) = stdout {
            let reader = std::io::BufReader::new(out);
            for line in std::io::BufRead::lines(reader) {
                if let Ok(l) = line {
                    if let Some(s) = &store {
                        let _ = s.lock().unwrap().add_log(stage_id, "stdout", &l);
                    }
                    emit_log(broadcast.as_ref(), stage_id, "stdout", &l);
                }
            }
        }
        if let Some(err) = stderr {
            let reader = std::io::BufReader::new(err);
            for line in std::io::BufRead::lines(reader) {
                if let Ok(l) = line {
                    if let Some(s) = &store {
                        let _ = s.lock().unwrap().add_log(stage_id, "stderr", &l);
                    }
                    emit_log(broadcast.as_ref(), stage_id, "stderr", &l);
                }
            }
        }

        let status = child.wait()?;
        let dur_ms = start.elapsed().as_millis() as i64;
        let ok = status.success();

        if let Some(s) = &store {
            let mut g = s.lock().unwrap();
            g.set_stage_status(stage_id, if ok { "success" } else { "failed" })?;
            g.add_log(stage_id, "info", &format!("{} in {}ms", if ok { "✅ Done" } else { "❌ Failed" }, dur_ms))?;
        }
        if ok {
            passed += 1;
        }
        emit(
            broadcast.as_ref(),
            if ok { "stage_done" } else { "stage_fail" },
            &build_id,
            &stage.name,
            "",
            if ok { "success" } else { "failed" },
            Some(dur_ms),
        );

        if !ok {
            all_ok = false;
            prev_ok = false;
            break;
        }
    }

    let final_status = if all_ok { "success" } else { "failed" };
    if let Some(s) = &store {
        s.lock().unwrap().set_build_status(build_id, final_status)?;
    }
    emit(
        broadcast.as_ref(),
        "build_done",
        &build_id,
        &cfg.name,
        trigger,
        final_status,
        Some(0),
    );

    log::info!("{} Pipeline '{}' {} ({passed}/{total} stages)", if all_ok { "✅" } else { "❌" }, cfg.name, final_status);

    // Telegram notification
    if let Some(chat) = &cfg.telegram_chat {
        let _ = notify_telegram(chat, &cfg.name, final_status).await;
    }

    Ok(all_ok)
}

async fn notify_telegram(chat_id: &str, pipeline: &str, status: &str) -> anyhow::Result<()> {
    let text = format!("{} Pipeline *{}* {}\n{}", if status == "success" { "✅" } else { "❌" }, pipeline, status, chrono::Local::now().format("%H:%M:%S"));
    let url = format!(
        "https://api.telegram.org/bot{}/sendMessage",
        std::env::var("PALSHIP_TELEGRAM_TOKEN").unwrap_or_default()
    );
    let body = serde_json::json!({
        "chat_id": chat_id,
        "text": text,
        "parse_mode": "Markdown",
    });
    let client = reqwest_lite::post_json(&url, &body).await;
    match client {
        Ok(_) => log::info!("📨 Telegram notification sent"),
        Err(e) => log::warn!("⚠ Telegram notify failed: {e}"),
    }
    Ok(())
}

fn emit(
    b: Option<&Arc<Broadcast>>,
    event: &str,
    build_id: &i64,
    name: &str,
    trigger: &str,
    status: &str,
    duration: Option<i64>,
) {
    if let Some(bc) = b {
        bc.send(serde_json::json!({
            "event": event,
            "build_id": build_id,
            "name": name,
            "trigger": trigger,
            "status": status,
            "duration_ms": duration,
        }));
    }
}

fn emit_log(b: Option<&Arc<Broadcast>>, stage_id: i64, stream: &str, line: &str) {
    if let Some(bc) = b {
        bc.send(serde_json::json!({
            "event": "log",
            "stage_id": stage_id,
            "stream": stream,
            "line": line,
            "ts": chrono::Local::now().format("%H:%M:%S").to_string(),
        }));
    }
}

/// Minimal reqwest-lite — avoid heavy dependency, just POST JSON via ureq-style.
mod reqwest_lite {
    pub async fn post_json(url: &str, body: &serde_json::Value) -> anyhow::Result<()> {
        // Use curl subprocess — zero deps, works everywhere
        let tmp = std::env::temp_dir().join(format!("palship-telegram-{}.json", std::process::id()));
        std::fs::write(&tmp, serde_json::to_string(body)?)?;
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg(&format!("curl -s -X POST -H 'Content-Type: application/json' -d @{} '{}' > /dev/null", tmp.display(), url))
            .status()?;
        let _ = std::fs::remove_file(&tmp);
        if status.success() {
            Ok(())
        } else {
            anyhow::bail!("curl failed")
        }
    }
}
