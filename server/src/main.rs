#[tokio::main]
pub async fn main() -> eyre::Result<()> {
    use clap::Parser;

    color_eyre::install()?;
    rfts_bingo::cli::Cli::parse().run().await
}
