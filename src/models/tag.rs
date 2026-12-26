use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Tag {
    pub id: u64,
    #[serde(skip)]
    pub user_id: Option<u64>,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
