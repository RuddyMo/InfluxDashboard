mod health;

use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new().nest("/api", Router::new().route("/health", get(health::health)))
}
