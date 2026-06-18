use serde::{Deserialize, Serialize};
pub mod user_service;
pub mod user_model;

#[derive(Serialize , Deserialize)]
pub struct User {
    pub id : u32,
    pub username : String,
    pub email : String,
    password : String,
    pub role : UserRole,
}

#[derive(Serialize , Deserialize)]
pub enum UserRole {
    Admin,
    User,
}