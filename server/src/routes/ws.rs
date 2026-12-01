use crate::{state::AppState, ws::handler::handle_socket};
use axum::{
    debug_handler,
    extract::{ConnectInfo, WebSocketUpgrade},
    http::Response,
    response::IntoResponse,
    Extension,
};
use axum_extra::{extract::CookieJar, headers::UserAgent, TypedHeader};
use parking_lot::RwLock;
use std::{net::SocketAddr, sync::Arc};

#[debug_handler]
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    user_agent: Option<TypedHeader<UserAgent>>,
    cookies: CookieJar,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Extension(lock): Extension<Arc<RwLock<AppState>>>,
) -> impl IntoResponse {
    info!("WebSocket endpoint hit!");

    let user_agent = if let Some(TypedHeader(user_agent)) = user_agent {
        user_agent.to_string()
    } else {
        String::from("Unknown browser")
    };

    if let Some(uuid) = cookies.get("_session").cloned() {
        info!("`{user_agent}` at {addr} connected.");

        ws.on_upgrade(move |socket| {
            handle_socket(socket, addr, uuid.value().parse().unwrap(), lock)
        })
    } else {
        Response::new("Error: Invalid session".into())
    }
}
