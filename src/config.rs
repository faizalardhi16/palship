//! Config — pipeline.yml parsing + template.

use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub dir: Option<String>,
    #[serde(default)]
    pub on_failure: bool, // run even if previous stage failed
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
    pub stages: Vec<Stage>,
}

/// Load pipeline.yml from a directory.
pub fn load(dir: &Path) -> anyhow::Result<PipelineConfig> {
    let path = dir.join("pipeline.yml");
    if !path.exists() {
        anyhow::bail!("pipeline.yml not found in {}. Run 'palship init' first.", dir.display());
    }
    let content = std::fs::read_to_string(&path)?;
    let cfg: PipelineConfig = serde_yaml::from_str(&content)?;
    Ok(cfg)
}

/// Write pipeline.yml template.
pub fn write_template(dir: &Path) -> anyhow::Result<()> {
    let template = r#"# Palship pipeline config
name: my-app
repo: faizalardhi16/my-app        # optional — GitHub webhook trigger
branch: main                        # only trigger on this branch
# secret: your-webhook-secret       # optional — verify GitHub signatures
# telegram_chat: "123456789"        # optional — build notifications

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
    command: rsync -avz --delete dist/ /var/www/my-app/
    on_failure: false
"#;
    let path = dir.join("pipeline.yml");
    std::fs::write(&path, template)?;
    Ok(())
}
