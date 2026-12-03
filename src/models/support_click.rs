use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where a "Buy me a coffee" button sits on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SupportSource {
    Header,
    Footer,
}

#[model]
pub struct SupportClick {
    pub id: u64,
    pub source: SupportSource,
    pub clicked_at: Timestamp,
}
