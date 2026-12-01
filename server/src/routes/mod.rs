pub mod auth;
pub mod ws;

use crate::{middleware::logger::logging_middleware, state::AppState};
use axum::{middleware::from_fn, routing::get, Extension, Router};
use jsglue::{glue::Glue, util::is_debug};
use parking_lot::RwLock;
use std::sync::Arc;
use ws::ws_handler;

pub fn create_router(state: AppState, glue: Glue) -> Router {
    let state_arc = Arc::new(RwLock::new(state));

    let router = Router::<()>::new()
        .route("/api/v1/ws", get(ws_handler))
        .route("/auth/login", get(auth::auth_init))
        .route("/auth/complete", get(auth::auth_complete))
        .route("/auth/logout", get(auth::auth_logout));

    let router = glue
        .register(router, is_debug())
        .layer(from_fn(logging_middleware))
        .layer(Extension(state_arc));

    router
}
