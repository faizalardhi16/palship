//! Palship — minimal self-hosted CI/CD.
//!
//! Single binary. YAML pipeline. Webhook trigger. Dark dashboard.
//!
//!   palship init            → create pipeline.yml template
//!   palship serve           → webhook :8080 + dashboard :3000
//!   palship run             → run pipeline manually

mod config;
mod dashboard;
mod runner;
mod server;
mod store;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "palship", about = "Palship — minimal self-hosted CI/CD")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create pipeline.yml template in current dir
    Init,
    /// Start webhook + dashboard server
    Serve {
        #[arg(short, long)]
        project: Option<PathBuf>,
        #[arg(long, default_value_t = 8080)]
        webhook_port: u16,
        #[arg(long, default_value_t = 3000)]
        dashboard_port: u16,
    },
    /// Run pipeline manually (no webhook)
    Run {
        #[arg(short, long)]
        project: Option<PathBuf>,
    },
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cli = Cli::parse();

    match cli.command {
        Command::Init => {
            config::write_template(std::path::Path::new("."))?;
            log::info!("✅ pipeline.yml created. Edit it, then run 'palship serve'.");
        }
        Command::Serve { project, webhook_port, dashboard_port } => {
            let dir = project.unwrap_or_else(|| PathBuf::from("."));
            let cfg = config::load(&dir)?;
            log::info!("📦 Pipeline: {} ({} stages)", cfg.name, cfg.stages.len());
            log::info!("🌐 Webhook:   http://0.0.0.0:{}/webhook", webhook_port);
            log::info!("🖥️  Dashboard: http://0.0.0.0:{}", dashboard_port);

            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(server::run(dir, cfg, webhook_port, dashboard_port))?;
        }
        Command::Run { project } => {
            let dir = project.unwrap_or_else(|| PathBuf::from("."));
            let cfg = config::load(&dir)?;
            log::info!("▶️  Running pipeline: {} manually", cfg.name);
            let rt = tokio::runtime::Runtime::new()?;
            let store = std::sync::Arc::new(std::sync::Mutex::new(store::Store::open(&dir)?));
            rt.block_on(runner::run_pipeline(&dir, cfg, "manual", None, None, Some(store)))?;
        }
    }

    Ok(())
}
