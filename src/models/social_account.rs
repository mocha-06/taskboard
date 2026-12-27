use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SocialAccount {
    pub id: u64,
    pub user_id: u64,
    pub provider: String,
    #[serde(skip)]
    pub external_id: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
