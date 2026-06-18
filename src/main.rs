use sqlx::Database;

use crate::routes::get_routes;

pub mod models;
pub mod middlewares;
pub mod routes;
pub mod health_check;
pub mod auth;
pub mod users;
pub mod utils;

#[tokio::main]
async fn main() {

    let dbpool = Database::new("sqlite::memory:").await.unwrap();

    let app = get_routes();

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
