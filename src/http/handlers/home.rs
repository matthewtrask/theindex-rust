use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Category, CategoryView, Index};

#[laravel::query]
pub struct HomeFilters {
    category: Option<String>,
}

#[derive(Serialize)]
struct Group {
    category: CategoryView,
    entries: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    #[serde(flatten)]
    index: Index,
    is_new: bool,
    language_name: Option<String>,
}

pub async fn index(Query(filters): Query<HomeFilters>) -> laravel::Result<View> {
    let active = filters.category.as_deref().and_then(Category::from_value);
    let entry_count = Index::query().count().await?;

    let entries = Index::query().order_by(Index::name).get().await?;

    let groups: Vec<Group> = Category::ALL
        .into_iter()
        .filter(|category| active.is_none_or(|active| active == *category))
        .map(|category| Group {
            category: category.into(),
            entries: entries
                .iter()
                .filter(|index| index.category == category)
                .map(|index| Entry {
                    is_new: index.is_new(),
                    language_name: index.language_name().map(str::to_owned),
                    index: index.clone(),
                })
                .collect(),
        })
        .collect();

    head::merge(Head::new().description(format!(
        "A maintained, canonical meta-index of indie web and small web index sites. {entry_count} entries across {} categories.",
        Category::ALL.len(),
    )));

    Ok(view(
        "home",
        data! {
            groups,
            entry_count,
            active => active.map(Category::value),
        },
    ))
}
