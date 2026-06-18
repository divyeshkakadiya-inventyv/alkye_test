pub mod health_check_service;
use axum::response::Response;

pub fn get_health_check_routes() -> axum::Router {
    axum::Router::new().route("/health", axum::routing::get(health_check_service::health_check))
}