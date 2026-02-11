pub mod error;
pub mod routes;
pub mod state;

use tower_http::cors::{Any, CorsLayer};

/// Build the full application with CORS.
pub fn app() -> axum::Router {
    let state = state::AppState::new();
    routes::build_router(state).layer(
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any),
    )
}
