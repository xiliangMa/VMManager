pub mod auth_handler;
pub mod vm_handler;
pub mod template_handler;
pub mod user_handler;

pub use auth_handler::{register, login, me, AuthResponse, UserResponse};
pub use vm_handler::{list_vms, get_vm, create_vm, start_vm, stop_vm, restart_vm, delete_vm, VmResponse};
pub use template_handler::{list_templates, get_template, create_template, delete_template, TemplateResponse};
pub use user_handler::{list_users, get_user, update_user, delete_user, UserResponse as UserInfoResponse};
