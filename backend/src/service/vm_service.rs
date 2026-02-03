use crate::entity::{VmInstanceModel, VmInstanceActiveModel, VmInstanceEntity, VmInstanceColumn};
use sea_orm::*;
use chrono::Utc;

pub struct VmService;

impl VmService {
    pub async fn create(
        db: &DbConn,
        name: &str,
        template_id: i32,
        owner_id: i32,
        config: &str,
    ) -> Result<VmInstanceModel, DbErr> {
        let vm = VmInstanceActiveModel {
            name: Set(name.to_string()),
            template_id: Set(template_id),
            owner_id: Set(owner_id),
            status: Set("stopped".to_string()),
            config: Set(config.to_string()),
            qemu_pid: Set(None),
            vnc_port: Set(None),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        VmInstanceEntity::insert(vm).exec(db).await?;

        Ok(VmInstanceEntity::find()
            .filter(VmInstanceColumn::Name.eq(name))
            .filter(VmInstanceColumn::OwnerId.eq(owner_id))
            .one(db)
            .await?
            .unwrap())
    }

    pub async fn find_by_id(db: &DbConn, id: i32) -> Option<VmInstanceModel> {
        VmInstanceEntity::find_by_id(id).one(db).await.ok().flatten()
    }

    pub async fn find_by_owner(db: &DbConn, owner_id: i32, page: u64, limit: u64) -> Vec<VmInstanceModel> {
        VmInstanceEntity::find()
            .filter(VmInstanceColumn::OwnerId.eq(owner_id))
            .order_by_desc(VmInstanceColumn::Id)
            .paginate(db, limit)
            .fetch_page(page.saturating_sub(1))
            .await
            .ok()
            .unwrap_or_default()
    }

    pub async fn find_all(db: &DbConn, page: u64, limit: u64) -> Vec<VmInstanceModel> {
        VmInstanceEntity::find()
            .order_by_desc(VmInstanceColumn::Id)
            .paginate(db, limit)
            .fetch_page(page.saturating_sub(1))
            .await
            .ok()
            .unwrap_or_default()
    }

    pub async fn update_status(db: &DbConn, id: i32, status: &str) -> Result<VmInstanceModel, DbErr> {
        let vm: VmInstanceModel = VmInstanceEntity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| DbErr::Custom("VM not found".to_string()))?;

        let mut active_model: VmInstanceActiveModel = vm.into();
        active_model.status = Set(status.to_string());
        active_model.updated_at = Set(Utc::now());

        Ok(active_model.update(db).await?)
    }

    pub async fn update_qemu_info(db: &DbConn, id: i32, qemu_pid: i32, vnc_port: i32) -> Result<VmInstanceModel, DbErr> {
        let vm: VmInstanceModel = VmInstanceEntity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| DbErr::Custom("VM not found".to_string()))?;

        let mut active_model: VmInstanceActiveModel = vm.into();
        active_model.qemu_pid = Set(Some(qemu_pid));
        active_model.vnc_port = Set(Some(vnc_port));
        active_model.status = Set("running".to_string());
        active_model.updated_at = Set(Utc::now());

        Ok(active_model.update(db).await?)
    }

    pub async fn delete(db: &DbConn, id: i32) -> Result<DeleteResult, DbErr> {
        VmInstanceEntity::delete_by_id(id).exec(db).await
    }
}
