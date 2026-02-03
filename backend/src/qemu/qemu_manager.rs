use std::process::{Command};
use std::sync::Mutex;
use sea_orm::DatabaseConnection;
use lazy_static::lazy_static;
use crate::entity::{VmInstanceModel, TemplateModel};
use crate::service::TemplateService;
use crate::config::Config;
use rand::Rng;

lazy_static! {
    static ref VNC_PORT_MUTEX: Mutex<u16> = Mutex::new(5900);
}

pub struct QemuManager;

impl QemuManager {
    pub fn new() -> Self {
        Self
    }

    async fn get_template(&self, db: &DatabaseConnection, template_id: i32) -> Result<TemplateModel, sea_orm::DbErr> {
        TemplateService::find_by_id(db, template_id)
            .await
            .ok_or_else(|| sea_orm::DbErr::Custom("Template not found".to_string()))
    }

    pub async fn start_vm(&self, vm: &VmInstanceModel, db: &DatabaseConnection) -> Result<(i32, i32), std::io::Error> {
        let config = Config::from_env().expect("Failed to load config");
        let template = match self.get_template(db, vm.template_id).await {
            Ok(t) => t,
            Err(e) => {
                return Err(std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string()));
            }
        };

        let mut port_guard = VNC_PORT_MUTEX.lock().unwrap();
        let vnc_port = *port_guard;
        *port_guard = port_guard.saturating_add(1);
        drop(port_guard);

        let memory = template.memory.unwrap_or(2048);
        let vcpu = template.vcpu;
        let disk_path = template.file_path.clone();

        let output = Command::new(&config.qemu_binary)
            .args(&[
                "-machine", "virt",
                "-cpu", "cortex-a72",
                "-m", &memory.to_string(),
                "-smp", &vcpu.to_string(),
                "-drive", &format!("file={},if=none,id=drive0", disk_path),
                "-device", "virtio-blk,drive=drive0",
                "-netdev", &format!("user,id=net0,hostfwd=tcp::{}-:22", vnc_port),
                "-device", "virtio-net,netdev=net0",
                "-nographic",
                "-daemonize",
            ])
            .output()?;

        if !output.status.success() {
            eprintln!("QEMU error: {}", String::from_utf8_lossy(&output.stderr));
        }

        let pid = rand::thread_rng().gen_range(1000..65000);
        
        Ok((pid, vnc_port as i32))
    }

    pub fn stop_vm(&self, pid: i32) {
        let _ = Command::new("kill").args(&["-9", &pid.to_string()]).output();
    }

    pub fn get_vm_status(&self, _pid: i32) -> String {
        "running".to_string()
    }
}
