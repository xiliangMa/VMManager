use axum::{
    routing::{get, post, put, delete},
    Router,
    Extension,
};
use tower_http::cors::{CorsLayer, Any};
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

async fn run_migrations() -> Result<(), Box<dyn std::error::Error>> {
    use sea_orm_migration::MigratorTrait;
    
    let config = Config::from_env()?;
    let db = Database::connect(&config.database_url).await?;
    
    println!("Running database migrations...");
    
    // 使用嵌入式迁移
    let runner = sea_orm_migration::Migrator::new(
        sea_orm_migration::Migrations::get_migrations().unwrap()
    ).await;
    
    runner.run(&db).await?;
    
    println!("✅ Migrations completed successfully!");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    // 检查是否运行迁移模式
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("migrate") {
        return run_migrations().await;
    }

    let config = Config::from_env()?;
    let server_port = config.server_port;
    let db = Database::connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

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
        .layer(cors)
        .layer(Extension(config))
        .layer(Extension(db));

    let addr = SocketAddr::from(([0, 0, 0, 0], server_port));
    println!("🚀 VM Manager API running on http://{}", addr);
    println!("📚 Swagger UI: http://{}/swagger-ui", addr);
    
    let listener = TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
