use axum::response::Result;
use axum::response::Json;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct RegisterRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    token: String,
    user: UserResponse,
}

#[derive(Serialize)]
pub struct UserResponse {
    id: i32,
    username: String,
    role: String,
}

pub async fn register() -> Result<Json<AuthResponse>, StatusCode> {
    Ok(Json(AuthResponse {
        token: "demo_token".to_string(),
        user: UserResponse {
            id: 1,
            username: "demo".to_string(),
            role: "admin".to_string(),
        },
    }))
}

pub async fn login() -> Result<Json<AuthResponse>, StatusCode> {
    Ok(Json(AuthResponse {
        token: "demo_token".to_string(),
        user: UserResponse {
            id: 1,
            username: "demo".to_string(),
            role: "admin".to_string(),
        },
    }))
}

pub async fn me() -> Result<Json<UserResponse>, StatusCode> {
    Ok(Json(UserResponse {
        id: 1,
        username: "demo".to_string(),
        role: "admin".to_string(),
    }))
}
