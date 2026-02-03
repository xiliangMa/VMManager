use axum::{Extension, Json};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sea_orm::{DatabaseConnection, ActiveModelTrait, Set, EntityTrait};
use chrono::Utc;

use crate::entity::{UserModel, UserEntity, UserActiveModel, UserColumn};
use crate::service::user_service::UserService;

#[derive(Serialize)]
pub struct UserResponse {
    id: i32,
    username: String,
    role: String,
    created_at: String,
}

impl From<UserModel> for UserResponse {
    fn from(user: UserModel) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
            created_at: user.created_at.to_string(),
        }
    }
}

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    username: Option<String>,
    role: Option<String>,
}

pub async fn list_users(
    Extension(db): Extension<DatabaseConnection>,
) -> Json<Vec<UserResponse>> {
    let users = UserService::find_all(&db, 1, 100).await;
    Json(users.into_iter().map(|u| u.into()).collect())
}

pub async fn get_user(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<UserResponse>, StatusCode> {
    let user = UserEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(user.into()))
}

pub async fn update_user(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, StatusCode> {
    let user = UserEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let mut active_user: UserActiveModel = user.into();
    
    if let Some(username) = req.username {
        if username.len() < 3 || username.len() > 64 {
            return Err(StatusCode::BAD_REQUEST);
        }
        active_user.username = Set(username);
    }
    
    if let Some(role) = req.role {
        if role != "user" && role != "admin" {
            return Err(StatusCode::BAD_REQUEST);
        }
        active_user.role = Set(role);
    }
    
    active_user.updated_at = Set(Utc::now());

    let updated = active_user.update(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(updated.into()))
}

pub async fn delete_user(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let user = UserEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if user.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let active_user: UserActiveModel = user.unwrap().into();
    active_user.delete(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({"message": "User deleted"})))
}
