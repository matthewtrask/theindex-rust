use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Category, Index, IndexStatus};

#[laravel::input]
#[validate(authenticated)]
pub struct EditIndex {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, url, max_length(255))]
    pub url: String,
    #[validate(required, max_length(500))]
    pub description: String,
    pub category: Category,
    pub language: Option<String>,
    pub status: IndexStatus,
    #[serde(default)]
    pub accepts_submissions: bool,
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    index: Index,
    category_label: &'static str,
}

pub async fn index() -> laravel::Result<View> {
    let entries = Index::query()
        .order_by(Index::category)
        .order_by(Index::name)
        .order_by(Index::id)
        .paginate(50)
        .await?
        .map(|index| Row {
            category_label: index.category.label(),
            index,
        });

    Ok(view("admin.indexes.index", data! { entries }))
}

pub async fn edit(index: Index) -> View {
    laravel::head::merge(laravel::head::Head::new().title(format!("Edit: {}", index.name)));

    view("admin.indexes.edit", data! { index })
}

pub async fn update(mut index: Index, Valid(input): Valid<EditIndex>) -> laravel::Result<Redirect> {
    let language = input
        .language
        .filter(|code| crate::models::LANGUAGES.iter().any(|(known, _)| known == code));

    // a manual delisting sticks; reinstating hands the entry back to the link checker
    let status_locked = if input.status == index.status {
        index.status_locked
    } else {
        input.status != IndexStatus::Active
    };

    update!(index {
        name: input.name,
        url: input.url,
        description: input.description,
        category: input.category,
        language: language,
        status: input.status,
        status_locked: status_locked,
        accepts_submissions: input.accepts_submissions,
    })
    .await?;

    Ok(Redirect::to("/admin/indexes").with("success", "Entry updated."))
}

pub async fn destroy(index: Index) -> laravel::Result<Redirect> {
    index.delete().await?;

    Ok(Redirect::to("/admin/indexes").with("success", "Entry deleted."))
}
