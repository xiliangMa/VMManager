use crate::entity::{UserModel, UserActiveModel, UserEntity, UserColumn};
use bcrypt::hash;
use jsonwebtoken::{encode, Header, EncodingKey};
use sea_orm::*;
use chrono::{Duration, Utc};
use serde::{Serialize, Deserialize};
use crate::config::Config;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i32,
    pub username: String,
    pub role: String,
    pub exp: i64,
}

pub struct UserService;

impl UserService {
    pub async fn register(
        db: &DbConn,
        username: &str,
        password: &str,
    ) -> Result<UserModel, DbErr> {
        let hashed_password = hash(password, 4).map_err(|e| DbErr::Custom(e.to_string()))?;
        
        let user = UserActiveModel {
            username: Set(username.to_string()),
            password: Set(hashed_password),
            role: Set("user".to_string()),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            ..Default::default()
        };

        UserEntity::insert(user).exec(db).await?;
        
        Ok(UserEntity::find()
            .filter(UserColumn::Username.eq(username))
            .one(db)
            .await?
            .unwrap())
    }

    pub async fn find_by_username(db: &DbConn, username: &str) -> Option<UserModel> {
        UserEntity::find()
            .filter(UserColumn::Username.eq(username))
            .one(db)
            .await
            .ok()
            .flatten()
    }

    pub async fn find_by_id(db: &DbConn, id: i32) -> Option<UserModel> {
        UserEntity::find_by_id(id).one(db).await.ok().flatten()
    }

    pub async fn find_all(db: &DbConn, page: u64, limit: u64) -> Vec<UserModel> {
        UserEntity::find()
            .order_by_desc(UserColumn::Id)
            .paginate(db, limit)
            .fetch_page(page.saturating_sub(1))
            .await
            .ok()
            .unwrap_or_default()
    }

    pub fn generate_token(user: &UserModel, config: &Config) -> String {
        let expiration = Utc::now()
            .checked_add_signed(Duration::seconds(config.jwt_expiration as i64))
            .unwrap()
            .timestamp();

        let claims = Claims {
            sub: user.id,
            username: user.username.clone(),
            role: user.role.clone(),
            exp: expiration,
        };

        encode(&Header::default(), &claims, &EncodingKey::from_secret(config.jwt_secret.as_bytes()))
            .unwrap()
    }
}
