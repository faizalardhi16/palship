//! Config — .palship/pipeline.yml parsing + template (v0.2.0).
//!
//! v0.2.0 changes:
//! - Config lives at `.palship/pipeline.yml` (Jenkins-style, per project).
//!   Falls back to legacy `pipeline.yml` for backward compatibility.
//! - Stage command can be `command:` (v0.1) or `run:` (v0.2 alias).
//! - Stages support `if:` conditions, e.g. `if: branch == "main"`.
//! - Pipeline-level `env:` map injected into every stage.

use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    /// Command to run. Accepts `command:` (v0.1) or `run:` (v0.2).
    #[serde(alias = "run", default)]
    pub command: String,
    #[serde(default)]
    pub dir: Option<String>,
    /// Run even if the previous stage failed (v0.1 `on_failure` / v0.2 `always`).
    #[serde(default)]
    pub on_failure: bool,
    /// Condition to gate this stage, e.g. `branch == "main"`, `branch != "dev"`, `always`.
    #[serde(rename = "if", default)]
    pub if_cond: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    pub name: String,
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub secret: Option<String>,
    #[serde(default)]
    pub telegram_chat: Option<String>,
    /// Pipeline-level env vars injected into every stage (v0.2).
    #[serde(default)]
    pub env: HashMap<String, String>,
    pub stages: Vec<Stage>,
}

/// Load pipeline config from a directory.
///
/// Lookup order (v0.2):
///   1. `.palship/pipeline.yml`  (new, Jenkins-style)
///   2. `pipeline.yml`           (legacy v0.1, backward compatible)
pub fn load(dir: &Path) -> anyhow::Result<PipelineConfig> {
    let new_path = dir.join(".palship").join("pipeline.yml");
    let legacy_path = dir.join("pipeline.yml");

    let (path, source) = if new_path.exists() {
        (new_path, ".palship/pipeline.yml")
    } else if legacy_path.exists() {
        (legacy_path, "pipeline.yml (legacy)")
    } else {
        anyhow::bail!(
            "No pipeline config found in {}. Create .palship/pipeline.yml (run 'palship init').",
            dir.display()
        );
    };

    let content = std::fs::read_to_string(&path)?;
    let mut cfg: PipelineConfig = serde_yaml::from_str(&content)?;
    // Inject source info for logging.
    cfg.env.entry("PALSHIP_CONFIG".into()).or_insert_with(|| source.to_string());
    Ok(cfg)
}

/// Write .palship/pipeline.yml template (v0.2.0, Jenkins-style stages).
pub fn write_template(dir: &Path) -> anyhow::Result<()> {
    let palship_dir = dir.join(".palship");
    std::fs::create_dir_all(&palship_dir)?;

    let template = r#"# Palship pipeline config — v0.2.0 (.palship/pipeline.yml)
name: my-app
repo: faizalardhi16/my-app        # optional — GitHub webhook trigger
branch: main                        # only trigger on this branch
# secret: your-webhook-secret       # optional — verify GitHub signatures
# telegram_chat: "123456789"        # optional — build notifications

# Pipeline-level env vars (injected into every stage)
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
    if: branch == "main"            # only on main branch
"#;
    std::fs::write(palship_dir.join("pipeline.yml"), template)?;
    Ok(())
}

// ── Condition evaluation ─────────────────────────────────────────

/// Evaluate a stage `if:` condition.
///
/// Supported expressions:
///   - `always`                     → true
///   - `true` / `false`             → literal
///   - `branch == "main"`           → equality on current branch
///   - `branch != "dev"`            → inequality on current branch
///   - empty / missing              → true
pub fn eval_condition(cond: Option<&str>, branch: Option<&str>) -> bool {
    let Some(raw) = cond else { return true };
    let expr = raw.trim();
    if expr.is_empty() || expr == "always" {
        return true;
    }

    let cur_branch = branch.unwrap_or("");

    // branch == "x"  |  branch != "x"
    for op in ["==", "!="] {
        if let Some((lhs, rhs)) = expr.split_once(op) {
            let lhs = lhs.trim();
            let rhs = rhs.trim().trim_matches('"').trim_matches('\'');
            if lhs == "branch" {
                return if op == "==" { cur_branch == rhs } else { cur_branch != rhs };
            }
        }
    }

    match expr {
        "true" => true,
        "false" => false,
        _ => {
            log::warn!("⚠ Unsupported condition '{expr}' — treating as true");
            true
        }
    }
}
