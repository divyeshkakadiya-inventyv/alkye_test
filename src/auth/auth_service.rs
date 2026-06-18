use axum::Json;

use crate::auth::Auth;

pub async fn login(Json(payload): Json<Auth>) -> String {
    format!("Email: {}, Password: {}", payload.email, payload.password)
}

pub async fn register(Json(payload): Json<Auth>) -> String {
    
}