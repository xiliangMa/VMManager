use axum::response::Result;
use axum::response::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct UserResponse {
    id: i32,
    username: String,
    role: String,
    created_at: String,
}

pub async fn list_users() -> Result<Json<Vec<UserResponse>>> {
    Ok(Json(vec![]))
}

pub async fn get_user() -> Result<Json<UserResponse>> {
    Ok(Json(UserResponse {
        id: 1,
        username: "admin".to_string(),
        role: "admin".to_string(),
        created_at: "2024-01-01".to_string(),
    }))
}

pub async fn update_user() -> Result<Json<UserResponse>> {
    Ok(Json(UserResponse {
        id: 1,
        username: "updated".to_string(),
        role: "user".to_string(),
        created_at: "2024-01-01".to_string(),
    }))
}

pub async fn delete_user() -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({"message": "User deleted"})))
}
