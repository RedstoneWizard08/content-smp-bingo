
#[cfg(not(feature = "shuttle"))]
#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    use clap::Parser;

    content_smp_bingo::cli::Cli::parse().run().await
}

#[cfg(feature = "shuttle")]
#[shuttle_runtime::main]
pub async fn main() -> shuttle_axum::ShuttleAxum {
    let _ = dotenvy::dotenv();

    content_smp_bingo::app::create_shuttle_axum().await
}
