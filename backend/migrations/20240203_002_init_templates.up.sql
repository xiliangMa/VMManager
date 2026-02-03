use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Template::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Template::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Template::Name).string().not_null())
                    .col(ColumnDef::new(Template::Description).text().null())
                    .col(ColumnDef::new(Template::FilePath).string().not_null())
                    .col(ColumnDef::new(Template::DiskSize).integer().null())
                    .col(ColumnDef::new(Template::Memory).integer().null())
                    .col(ColumnDef::new(Template::Vcpu).integer().not_null().default(1))
                    .col(ColumnDef::new(Template::IsPublic).boolean().not_null().default(false))
                    .col(ColumnDef::new(Template::CreatedBy).integer().null())
                    .col(ColumnDef::new(Template::CreatedAt).date_time().not_null().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Template::Table).to_owned())
            .await
    }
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
}
