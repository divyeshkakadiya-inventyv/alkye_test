use axum::{Json, response::Response};

use crate::users::User;

pub async fn add_user(State(pool): State<DbPool>, Json(payload): Json<User>) -> Response {
    
}