use std::net::{IpAddr, SocketAddr};
use anyhow::Result;
use axum::serve;
use jsglue::{abort::register_exit_handler, util::is_debug};
use tokio::{join, net::TcpListener};
use crate::{cli::Cli, glue::make_glue, routes::create_router, state::AppState};

pub async fn start_app(cli: Cli) -> Result<()> {
    info!("Starting app...");

    register_exit_handler()?;

    info!("Creating state...");

    let state = AppState::read(None)?;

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

#[cfg(feature = "shuttle")]
pub async fn create_shuttle_axum() -> shuttle_axum::ShuttleAxum {
    info!("Starting app...");

    register_exit_handler()?;

    info!("Creating state...");

    let state = AppState::read(None)
        .map_err(|v| Into::<shuttle_runtime::Error>::into(v))?;

    info!("Creating glue...");

    let glue = make_glue().map_err(|v| Into::<shuttle_runtime::Error>::into(v))?;
    
    info!("Registering routes...");

    let router = create_router(state, glue.clone());

    Ok(router.into())
}
