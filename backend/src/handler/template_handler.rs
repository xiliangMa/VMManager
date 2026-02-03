use axum::{Extension, Json};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sea_orm::{DatabaseConnection, ActiveModelTrait, Set, EntityTrait};
use chrono::Utc;
use std::fs;
use std::path::Path;

use crate::entity::{TemplateModel, TemplateEntity, TemplateActiveModel};
use crate::service::template_service::TemplateService;
use crate::config::Config;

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

impl From<TemplateModel> for TemplateResponse {
    fn from(template: TemplateModel) -> Self {
        Self {
            id: template.id,
            name: template.name,
            description: template.description,
            disk_size: template.disk_size,
            memory: template.memory,
            vcpu: template.vcpu,
            is_public: template.is_public,
            created_at: template.created_at.to_string(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreateTemplateRequest {
    name: String,
    description: Option<String>,
    file_path: String,
    disk_size: Option<i32>,
    memory: Option<i32>,
    vcpu: Option<i32>,
    is_public: Option<bool>,
}

pub async fn list_templates(
    Extension(db): Extension<DatabaseConnection>,
) -> Json<Vec<TemplateResponse>> {
    let templates = TemplateService::find_all(&db, 1, 100).await;
    Json(templates.into_iter().map(|t| t.into()).collect())
}

pub async fn get_template(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<TemplateResponse>, StatusCode> {
    let template = TemplateEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(template.into()))
}

pub async fn create_template(
    Extension(db): Extension<DatabaseConnection>,
    Json(req): Json<CreateTemplateRequest>,
) -> Result<Json<TemplateResponse>, StatusCode> {
    if req.name.is_empty() || req.name.len() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }

    if req.file_path.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let template = TemplateActiveModel {
        name: Set(req.name),
        description: Set(req.description),
        file_path: Set(req.file_path),
        disk_size: Set(req.disk_size),
        memory: Set(req.memory),
        vcpu: Set(req.vcpu.unwrap_or(1)),
        is_public: Set(req.is_public.unwrap_or(false)),
        created_by: Set(0),
        created_at: Set(Utc::now()),
        updated_at: Set(Utc::now()),
        ..Default::default()
    };

    let result = template.insert(&db).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(result.into()))
}

pub async fn delete_template(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let template = TemplateEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if template.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let template = template.unwrap();
    
    if Path::new(&template.file_path).exists() {
        let _ = std::fs::remove_file(&template.file_path);
    }

    let active_template: TemplateActiveModel = template.into();
    active_template.delete(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({"message": "Template deleted"})))
}
