use axum::response::Result;
use axum::response::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct TemplateResponse {
    id: i32,
    name: String,
    description: Option<String>,
    disk_size: Option<i32>,
    memory: Option<i32>,
    vcpu: i32,
    is_public: bool,
    created_at: String,
}

pub async fn list_templates() -> Result<Json<Vec<TemplateResponse>>> {
    Ok(Json(vec![]))
}

pub async fn get_template() -> Result<Json<TemplateResponse>> {
    Ok(Json(TemplateResponse {
        id: 1,
        name: "ubuntu-arm64".to_string(),
        description: Some("Ubuntu 20.04 ARM64".to_string()),
        disk_size: Some(20),
        memory: Some(2048),
        vcpu: 2,
        is_public: true,
        created_at: "2024-01-01".to_string(),
    }))
}

pub async fn create_template() -> Result<Json<TemplateResponse>> {
    Ok(Json(TemplateResponse {
        id: 1,
        name: "new-template".to_string(),
        description: None,
        disk_size: None,
        memory: None,
        vcpu: 1,
        is_public: false,
        created_at: "2024-01-01".to_string(),
    }))
}

pub async fn delete_template() -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({"message": "Template deleted"})))
}
