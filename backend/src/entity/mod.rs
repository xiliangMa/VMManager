pub mod template;
pub mod user;
pub mod vm_instance;

pub use template::{
    ActiveModel as TemplateActiveModel, Column as TemplateColumn, Entity as TemplateEntity,
    Model as TemplateModel, Relation as TemplateRelation,
};
pub use user::{
    ActiveModel as UserActiveModel, Column as UserColumn, Entity as UserEntity, Model as UserModel,
    Relation as UserRelation,
};
pub use vm_instance::{
    ActiveModel as VmInstanceActiveModel, Column as VmInstanceColumn, Entity as VmInstanceEntity,
    Model as VmInstanceModel, Relation as VmInstanceRelation,
};
