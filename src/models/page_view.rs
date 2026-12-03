use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PageView {
    pub id: u64,
    pub path: String,
    pub referrer: Option<String>,
    pub visited_at: Timestamp,
}
