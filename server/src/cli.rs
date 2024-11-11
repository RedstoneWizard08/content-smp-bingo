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
    #[arg(short = 'H', long, default_value = "0.0.0.0")]
    pub host: String,

    #[arg(short = 'p', long, default_value_t = 4000)]
    pub port: u16,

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
