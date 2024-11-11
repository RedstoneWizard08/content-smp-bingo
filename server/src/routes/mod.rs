use crate::{middleware::logger::logging_middleware, state::AppState};
use axum::{middleware::from_fn, Router};
use jsglue::{glue::Glue, util::is_debug};

pub fn create_router(state: AppState, glue: Glue) -> Router {
    glue.register(Router::new(), is_debug())
        .layer(from_fn(logging_middleware))
        .with_state(state)
}
