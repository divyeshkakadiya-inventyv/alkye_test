use axum::Router;

use crate::health_check::get_health_check_routes;

pub fn get_routes() -> Router{
    Router::new()
        .nest("/", get_health_check_routes())
}