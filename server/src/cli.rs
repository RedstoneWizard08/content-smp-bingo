use std::path::PathBuf;

use crate::{
    app::start_app,
    logger::{from_log_level, init_logger},
};
use anyhow::Result;
use clap::Parser;
use clap_verbosity_flag::{InfoLevel, Verbosity};

#[derive(Debug, Clone, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// The host the server should listen on.
    #[arg(short = 'H', long, default_value = "0.0.0.0")]
    pub host: String,

    /// The port the host should listen on.
    #[arg(short = 'p', long, default_value_t = 4000)]
    pub port: u16,

    /// The path to the saved data file.
    #[arg(short = 'P', long, default_value = "data/data.pot")]
    pub path: PathBuf,

    /// An optional legacy JSON format file to convert from.
    #[arg(short = 'F', long)]
    pub from_legacy: Option<PathBuf>,

    /// The verbosity level.
    #[command(flatten)]
    pub verbose: Verbosity<InfoLevel>,
}

impl Cli {
    pub async fn run(self) -> Result<()> {
        let _ = dotenvy::dotenv();
        init_logger(from_log_level(self.verbose.log_level_filter()));
        start_app(self).await?;

        Ok(())
    }
}
