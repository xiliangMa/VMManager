use axum::{Extension, Json};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sea_orm::{DatabaseConnection, ActiveModelTrait, Set, EntityTrait};
use chrono::Utc;

use crate::entity::{VmInstanceModel, VmInstanceEntity, VmInstanceActiveModel};
use crate::service::vm_service::VmService;
use crate::qemu::qemu_manager::QemuManager;

#[derive(Serialize)]
pub struct VmResponse {
    id: i32,
    name: String,
    template_id: i32,
    owner_id: i32,
    status: String,
    vnc_port: Option<i32>,
    created_at: String,
}

impl From<VmInstanceModel> for VmResponse {
    fn from(vm: VmInstanceModel) -> Self {
        Self {
            id: vm.id,
            name: vm.name,
            template_id: vm.template_id,
            owner_id: vm.owner_id,
            status: vm.status,
            vnc_port: vm.vnc_port,
            created_at: vm.created_at.to_string(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreateVmRequest {
    name: String,
    template_id: i32,
    config: Option<String>,
}

pub async fn list_vms(
    Extension(db): Extension<DatabaseConnection>,
) -> Json<Vec<VmResponse>> {
    let vms = VmService::find_all(&db, 1, 100).await;
    Json(vms.into_iter().map(|v| v.into()).collect())
}

pub async fn get_vm(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<VmResponse>, StatusCode> {
    let vm = VmInstanceEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(vm.into()))
}

pub async fn create_vm(
    Extension(db): Extension<DatabaseConnection>,
    Extension(user): Extension< crate::entity::UserModel>,
    Json(req): Json<CreateVmRequest>,
) -> Result<Json<VmResponse>, StatusCode> {
    if req.name.is_empty() || req.name.len() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let config = req.config.unwrap_or_else(|| "{}".to_string());

    let vm = VmInstanceActiveModel {
        name: Set(req.name),
        template_id: Set(req.template_id),
        owner_id: Set(user.id),
        status: Set("stopped".to_string()),
        config: Set(config),
        qemu_pid: Set(None),
        vnc_port: Set(None),
        created_at: Set(Utc::now()),
        updated_at: Set(Utc::now()),
        ..Default::default()
    };

    let result = vm.insert(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(result.into()))
}

pub async fn start_vm(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let vm = VmInstanceEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if vm.status == "running" {
        return Err(StatusCode::BAD_REQUEST);
    }

    let qemu = QemuManager::new();
    match qemu.start_vm(&vm, &db).await {
        Ok((pid, vnc_port)) => {
            VmService::update_qemu_info(&db, id, pid, vnc_port).await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(serde_json::json!({
                "message": "VM started",
                "vnc_port": vnc_port,
                "qemu_pid": pid
            })))
        }
        Err(e) => {
            eprintln!("Failed to start VM: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn stop_vm(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let vm = VmInstanceEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if vm.status != "running" {
        return Err(StatusCode::BAD_REQUEST);
    }

    if let Some(pid) = vm.qemu_pid {
        let qemu = QemuManager::new();
        qemu.stop_vm(pid);
    }

    VmService::update_status(&db, id, "stopped").await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({"message": "VM stopped"})))
}

pub async fn restart_vm(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let vm = VmInstanceEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if let Some(pid) = vm.qemu_pid {
        let qemu = QemuManager::new();
        qemu.stop_vm(pid);
    }

    let qemu = QemuManager::new();
    match qemu.start_vm(&vm, &db).await {
        Ok((pid, vnc_port)) => {
            VmService::update_qemu_info(&db, id, pid, vnc_port).await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(serde_json::json!({
                "message": "VM restarted",
                "vnc_port": vnc_port
            })))
        }
        Err(e) => {
            eprintln!("Failed to restart VM: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn delete_vm(
    Extension(db): Extension<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let vm = VmInstanceEntity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if vm.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let vm = vm.unwrap();

    if vm.status == "running" {
        if let Some(pid) = vm.qemu_pid {
            let qemu = QemuManager::new();
            qemu.stop_vm(pid);
        }
    }

    let active_vm: VmInstanceActiveModel = vm.into();
    active_vm.delete(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({"message": "VM deleted"})))
}
