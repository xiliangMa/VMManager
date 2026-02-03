use axum::{Extension, Json};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use bcrypt::verify;
use sea_orm::DatabaseConnection;

use crate::service::user_service::UserService;
use crate::config::Config;
use crate::entity::UserModel;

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

impl From<UserModel> for UserResponse {
    fn from(user: UserModel) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
        }
    }
}

pub async fn register(
    Extension(db): Extension<DatabaseConnection>,
    Extension(config): Extension<Config>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    if req.username.is_empty() || req.password.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    if req.username.len() < 3 || req.username.len() > 64 {
        return Err(StatusCode::BAD_REQUEST);
    }

    if req.password.len() < 6 {
        return Err(StatusCode::BAD_REQUEST);
    }

    match UserService::register(&db, &req.username, &req.password).await {
        Ok(user) => {
            let token = UserService::generate_token(&user, &config);
            Ok(Json(AuthResponse {
                token,
                user: user.into(),
            }))
        }
        Err(_) => Err(StatusCode::CONFLICT),
    }
}

pub async fn login(
    Extension(db): Extension<DatabaseConnection>,
    Extension(config): Extension<Config>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    if req.username.is_empty() || req.password.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let user = match UserService::find_by_username(&db, &req.username).await {
        Some(u) => u,
        None => return Err(StatusCode::UNAUTHORIZED),
    };

    let password_valid = verify(&req.password, &user.password)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !password_valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = UserService::generate_token(&user, &config);
    Ok(Json(AuthResponse {
        token,
        user: user.into(),
    }))
}

pub async fn me(Extension(user): Extension<UserModel>) -> Json<UserResponse> {
    Json(user.into())
}
