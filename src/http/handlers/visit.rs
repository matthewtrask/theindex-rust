use laravel::model::create;
use laravel::prelude::*;

use crate::analytics;
use crate::models::{Click, Index};

// outbound links always pass through here so clicks can be counted
pub async fn show(index: Index, request: Request) -> laravel::Result<Redirect> {
    if analytics::counts_as_new_visit(&format!("click:{}", index.id), &request).await? {
        create!(Click {
            index_id: index.id,
            clicked_at: laravel::now(),
        })
        .await?;
    }

    Ok(Redirect::to(index.url))
}
