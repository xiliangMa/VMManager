pub use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(User::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(User::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(User::Username).string().not_null().unique_key())
                    .col(ColumnDef::new(User::Password).string().not_null())
                    .col(ColumnDef::new(User::Role).string().not_null().default("user"))
                    .col(ColumnDef::new(User::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(User::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Template::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Template::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Template::Name).string().not_null())
                    .col(ColumnDef::new(Template::Description).string().null())
                    .col(ColumnDef::new(Template::FilePath).string().not_null())
                    .col(ColumnDef::new(Template::DiskSize).integer().null())
                    .col(ColumnDef::new(Template::Memory).integer().null())
                    .col(ColumnDef::new(Template::Vcpu).integer().not_null().default(1))
                    .col(ColumnDef::new(Template::IsPublic).boolean().not_null().default(false))
                    .col(ColumnDef::new(Template::CreatedBy).integer().not_null())
                    .col(ColumnDef::new(Template::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(Template::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .foreign_key(ForeignKey::create().name("fk_template_created_by").from(Template::Table, Template::CreatedBy).to(User::Table, User::Id).on_delete(ForeignKeyAction::Cascade))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(VmInstance::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(VmInstance::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(VmInstance::Name).string().not_null())
                    .col(ColumnDef::new(VmInstance::TemplateId).integer().not_null())
                    .col(ColumnDef::new(VmInstance::OwnerId).integer().not_null())
                    .col(ColumnDef::new(VmInstance::Status).string().not_null().default("stopped"))
                    .col(ColumnDef::new(VmInstance::Config).string().not_null())
                    .col(ColumnDef::new(VmInstance::QemuPid).integer().null())
                    .col(ColumnDef::new(VmInstance::VncPort).integer().null())
                    .col(ColumnDef::new(VmInstance::CreatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(VmInstance::UpdatedAt).timestamp().not_null().default(Expr::current_timestamp()))
                    .foreign_key(ForeignKey::create().name("fk_vm_template_id").from(VmInstance::Table, VmInstance::TemplateId).to(Template::Table, Template::Id).on_delete(ForeignKeyAction::Cascade))
                    .foreign_key(ForeignKey::create().name("fk_vm_owner_id").from(VmInstance::Table, VmInstance::OwnerId).to(User::Table, User::Id).on_delete(ForeignKeyAction::Cascade))
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(VmInstance::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Template::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(User::Table).to_owned())
            .await?;
        Ok(())
    }
}

#[derive(Iden)]
pub enum User {
    Table,
    Id,
    Username,
    Password,
    Role,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
pub enum Template {
    Table,
    Id,
    Name,
    Description,
    FilePath,
    DiskSize,
    Memory,
    Vcpu,
    IsPublic,
    CreatedBy,
    CreatedAt,
    UpdatedAt,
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
