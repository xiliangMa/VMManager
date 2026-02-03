use crate::entity::{TemplateModel, TemplateActiveModel, TemplateEntity, TemplateColumn};
use sea_orm::*;
use chrono::Utc;

pub struct TemplateService;

impl TemplateService {
    pub async fn create(
        db: &DbConn,
        name: &str,
        description: Option<&str>,
        file_path: &str,
        disk_size: Option<i32>,
        memory: Option<i32>,
        vcpu: i32,
        is_public: bool,
        created_by: i32,
    ) -> Result<TemplateModel, DbErr> {
        let template = TemplateActiveModel {
            name: Set(name.to_string()),
            description: Set(description.map(|s| s.to_string())),
            file_path: Set(file_path.to_string()),
            disk_size: Set(disk_size),
            memory: Set(memory),
            vcpu: Set(vcpu),
            is_public: Set(is_public),
            created_by: Set(created_by),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        TemplateEntity::insert(template).exec(db).await?;

        Ok(TemplateEntity::find()
            .filter(TemplateColumn::Name.eq(name))
            .filter(TemplateColumn::CreatedBy.eq(created_by))
            .one(db)
            .await?
            .unwrap())
    }

    pub async fn find_by_id(db: &DbConn, id: i32) -> Option<TemplateModel> {
        TemplateEntity::find_by_id(id).one(db).await.ok().flatten()
    }

    pub async fn find_all(db: &DbConn, page: u64, limit: u64) -> Vec<TemplateModel> {
        TemplateEntity::find()
            .order_by_desc(TemplateColumn::Id)
            .paginate(db, limit)
            .fetch_page(page.saturating_sub(1))
            .await
            .ok()
            .unwrap_or_default()
    }

    pub async fn delete(db: &DbConn, id: i32) -> Result<DeleteResult, DbErr> {
        TemplateEntity::delete_by_id(id).exec(db).await
    }
}
