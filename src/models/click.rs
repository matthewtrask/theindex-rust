use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Click {
    pub id: u64,
    pub index_id: u64,
    pub clicked_at: Timestamp,
}
