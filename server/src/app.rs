use crate::{cli::Cli, glue::make_glue, routes::create_router, state::AppState};
use axum::serve;
use eyre::Result;
use jsglue::{abort::register_exit_handler, util::is_debug};
use std::net::{IpAddr, SocketAddr};
use tokio::{join, net::TcpListener};

pub async fn start_app(cli: Cli) -> Result<()> {
    info!("Starting app...");

    register_exit_handler()?;

    info!("Creating state...");

    let state = AppState::read(Some(cli.path))?;

    info!("Creating glue...");

    let glue = make_glue()?;

    info!("Registering routes...");

    let router =
        create_router(state, glue.clone()).into_make_service_with_connect_info::<SocketAddr>();

    info!("Binding listener...");

    let ip: IpAddr = cli.host.parse()?;
    let addr = SocketAddr::from((ip, cli.port));
    let listener = TcpListener::bind(&addr).await?;

    info!("Started! Listening on {}:{}", cli.host, cli.port);

    let server = tokio::spawn(async move { serve(listener, router).await });

    if is_debug() {
        info!("Starting client...");

        let client = glue.spawn().await;
        let (a, b) = join!(client, server);

        a?;
        b??;

        return Ok(());
    }

    server.await??;

    Ok(())
}
