use laravel::db;
use laravel::prelude::*;

use crate::models::{Index, IndexStatus};

// goes through /visit so the outbound click is counted like any other
pub async fn show() -> laravel::Result<Redirect> {
    let slug = Index::query()
        .filter(Index::status.eq(IndexStatus::Active))
        .order_by(db::random())
        .value(Index::slug)
        .await?;

    Ok(match slug {
        Some(slug) => Redirect::to(format!("/visit/{slug}")),
        None => Redirect::to("/"),
    })
}
