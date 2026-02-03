use axum::{
    routing::{get, post, put, delete},
    Router,
    Extension,
};
use tokio::net::TcpListener;
use std::net::SocketAddr;
use dotenv::dotenv;
use sea_orm::Database;

mod config;
mod handler;
mod middleware;
mod entity;
mod service;
mod qemu;

use handler::{auth_handler, vm_handler, template_handler, user_handler};
use config::Config;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let config = Config::from_env().expect("Failed to load config");
    let db = Database::connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/auth/register", post(auth_handler::register))
        .route("/api/auth/login", post(auth_handler::login))
        .route("/api/auth/me", get(auth_handler::me))
        .route("/api/vms", get(vm_handler::list_vms))
        .route("/api/vms", post(vm_handler::create_vm))
        .route("/api/vms/:id", get(vm_handler::get_vm))
        .route("/api/vms/:id/start", post(vm_handler::start_vm))
        .route("/api/vms/:id/stop", post(vm_handler::stop_vm))
        .route("/api/vms/:id/restart", post(vm_handler::restart_vm))
        .route("/api/vms/:id", delete(vm_handler::delete_vm))
        .route("/api/templates", get(template_handler::list_templates))
        .route("/api/templates", post(template_handler::create_template))
        .route("/api/templates/:id", get(template_handler::get_template))
        .route("/api/templates/:id", delete(template_handler::delete_template))
        .route("/api/users", get(user_handler::list_users))
        .route("/api/users/:id", get(user_handler::get_user))
        .route("/api/users/:id", put(user_handler::update_user))
        .route("/api/users/:id", delete(user_handler::delete_user))
        .layer(Extension(config))
        .layer(Extension(db));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    println!("VM Manager API running on http://{}", addr);
    println!("Swagger UI: http://{}/swagger-ui", addr);
    
    let listener = TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
