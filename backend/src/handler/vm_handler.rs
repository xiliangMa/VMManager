use axum::response::Result;
use axum::response::Json;
use axum::http::StatusCode;
use serde::Serialize;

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

pub async fn list_vms() -> Result<Json<Vec<VmResponse>>> {
    Ok(Json(vec![]))
}

pub async fn get_vm() -> Result<Json<VmResponse>, StatusCode> {
    Ok(Json(VmResponse {
        id: 1,
        name: "demo-vm".to_string(),
        template_id: 1,
        owner_id: 1,
        status: "stopped".to_string(),
        vnc_port: None,
        created_at: "2024-01-01".to_string(),
    }))
}

pub async fn create_vm() -> Result<Json<VmResponse>, StatusCode> {
    Ok(Json(VmResponse {
        id: 1,
        name: "new-vm".to_string(),
        template_id: 1,
        owner_id: 1,
        status: "stopped".to_string(),
        vnc_port: None,
        created_at: "2024-01-01".to_string(),
    }))
}

pub async fn start_vm() -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({"message": "VM started", "vnc_port": 5900})))
}

pub async fn stop_vm() -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({"message": "VM stopped"})))
}

pub async fn restart_vm() -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({"message": "VM restarted"})))
}

pub async fn delete_vm() -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({"message": "VM deleted"})))
}
