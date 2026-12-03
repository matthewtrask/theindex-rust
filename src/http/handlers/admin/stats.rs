use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Index, PageView, SupportClick};

const TIMEZONE: &str = "America/Chicago";

#[derive(Serialize)]
struct Hits {
    label: String,
    hits: i64,
}

#[derive(Serialize)]
struct EntryClicks {
    name: String,
    url: String,
    category: &'static str,
    clicks: i64,
}

pub async fn show() -> laravel::Result<View> {
    let now = laravel::now().in_tz(TIMEZONE)?;
    let start_of_today = now.start_of_day()?.timestamp();
    let week_ago = now.minus(7.days()).timestamp();

    let mut entries: Vec<EntryClicks> = Index::query()
        .with_count(Index::clicks)
        .get()
        .await?
        .into_iter()
        .map(|index| EntryClicks {
            clicks: index.clicks.count() as i64,
            name: index.name,
            url: index.url,
            category: index.category.label(),
        })
        .collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.clicks));

    let total_clicks = db::table("clicks").count().await?;

    let views_today = PageView::query()
        .filter(PageView::visited_at.ge(start_of_today))
        .count()
        .await?;
    let views_week = PageView::query()
        .filter(PageView::visited_at.ge(week_ago))
        .count()
        .await?;
    let views_total = PageView::query().count().await?;

    let top_paths = top_hits("path", false).await?;
    let top_referrers = top_hits("referrer", true).await?;

    let support_clicks: HashMap<String, i64> = db::table("support_clicks")
        .select(("source", col("*").count().alias("hits")))
        .group_by(["source"])
        .get::<(String, i64)>()
        .await?
        .into_iter()
        .collect();
    let support_clicks_week = SupportClick::query()
        .filter(SupportClick::clicked_at.ge(week_ago))
        .count()
        .await?;

    Ok(view(
        "admin.stats",
        data! {
            entries,
            total_clicks,
            views_today,
            views_week,
            views_total,
            top_paths,
            top_referrers,
            support_header => support_clicks.get("header").copied().unwrap_or(0),
            support_footer => support_clicks.get("footer").copied().unwrap_or(0),
            support_clicks_week,
        },
    ))
}

async fn top_hits(column: &str, skip_null: bool) -> laravel::Result<Vec<Hits>> {
    let mut query = db::table("page_views")
        .select((col(column), col("*").count().alias("hits")))
        .group_by([column])
        .order_by(col("hits").desc())
        .limit(10);

    if skip_null {
        query = query.filter(col(column).is_not_null());
    }

    Ok(query
        .get::<(String, i64)>()
        .await?
        .into_iter()
        .map(|(label, hits)| Hits { label, hits })
        .collect())
}
