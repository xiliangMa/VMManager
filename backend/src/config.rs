use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub server_port: u16,
    pub jwt_secret: String,
    pub jwt_expiration: u64,
    pub database_url: String,
    pub upload_dir: String,
    pub qemu_binary: String,
    pub vnc_start_port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        Ok(Self {
            server_port: env::var("SERVER_PORT")?.parse().unwrap_or(8080),
            jwt_secret: env::var("JWT_SECRET")?,
            jwt_expiration: env::var("JWT_EXPIRATION")?.parse().unwrap_or(3600),
            database_url: env::var("DATABASE_URL")?,
            upload_dir: env::var("UPLOAD_DIR").unwrap_or_else(|_| "./uploads".to_string()),
            qemu_binary: env::var("QEMU_BINARY")
                .unwrap_or_else(|_| "qemu-system-aarch64".to_string()),
            vnc_start_port: env::var("VNC_START_PORT")?.parse().unwrap_or(5900),
        })
    }
}
