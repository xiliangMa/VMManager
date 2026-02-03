use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(VmInstance::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(VmInstance::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(VmInstance::Name).string().not_null())
                    .col(ColumnDef::new(VmInstance::TemplateId).integer().null())
                    .col(ColumnDef::new(VmInstance::OwnerId).integer().not_null())
                    .col(ColumnDef::new(VmInstance::Status).string().not_null().default("stopped"))
                    .col(ColumnDef::new(VmInstance::Config).text().not_null().default("{}"))
                    .col(ColumnDef::new(VmInstance::QemuPid).integer().null())
                    .col(ColumnDef::new(VmInstance::VncPort).integer().null())
                    .col(ColumnDef::new(VmInstance::CreatedAt).date_time().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(VmInstance::UpdatedAt).date_time().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(VmInstance::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
pub enum VmInstance {
    Table,
    Id,
    Name,
    TemplateId,
    OwnerId,
    Status,
    Config,
    QemuPid,
    VncPort,
    CreatedAt,
    UpdatedAt,
}
