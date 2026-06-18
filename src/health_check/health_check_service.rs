use axum::response::Response;

pub async fn  health_check() -> Response{
    Response::builder()
        .status(200)
        .body("OK".into())
        .unwrap()
}