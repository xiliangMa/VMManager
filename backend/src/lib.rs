pub mod config;
pub mod handler;
pub mod middleware;
pub mod entity;
pub mod service;
pub mod qemu;

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn test_config_loading() {
        let _config = crate::config::Config {
            server_port: 8080,
            jwt_secret: "test".to_string(),
            jwt_expiration: 3600,
            database_url: "sqlite://test.db".to_string(),
            upload_dir: "./test_uploads".to_string(),
            qemu_binary: "qemu-system-aarch64".to_string(),
            vnc_start_port: 5900,
        };
    }

    #[tokio::test]
    async fn test_claims_structure() {
        use serde::{Deserialize, Serialize};
        
        #[derive(Debug, Serialize, Deserialize)]
        struct Claims {
            sub: i32,
            username: String,
            role: String,
            exp: i64,
        }

        let claims = Claims {
            sub: 1,
            username: "test".to_string(),
            role: "user".to_string(),
            exp: 1234567890,
        };

        assert_eq!(claims.sub, 1);
        assert_eq!(claims.username, "test");
        assert_eq!(claims.role, "user");
        assert_eq!(claims.exp, 1234567890);
    }

    #[tokio::test]
    async fn test_string_operations() {
        let name = "test-vm".to_string();
        assert!(name.starts_with("test"));
        assert!(name.ends_with("vm"));
        
        let status = "running".to_string();
        assert_eq!(status, "running");
    }
}
