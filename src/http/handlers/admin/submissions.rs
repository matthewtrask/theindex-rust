use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Submission, SubmissionStatus};

#[laravel::input(fills = Submission)]
#[validate(authenticated)]
pub struct ReviewSubmission {
    pub status: SubmissionStatus,
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    submission: Submission,
    category_label: Option<&'static str>,
}

pub async fn index() -> laravel::Result<View> {
    let submissions = Submission::query()
        .filter(Submission::status.eq(SubmissionStatus::Pending))
        .order_by(Submission::created_at.desc())
        .order_by(Submission::id.desc())
        .paginate(25)
        .await?
        .map(|submission| Row {
            category_label: submission.category.map(|category| category.label()),
            submission,
        });

    Ok(view("admin.submissions.index", data! { submissions }))
}

pub async fn update(mut submission: Submission, Valid(input): Valid<ReviewSubmission>) -> laravel::Result<Redirect> {
    let status = serde_json::to_value(input.status)?;
    update!(submission { ..input }).await?;

    Ok(Redirect::to("/admin/submissions").with(
        "success",
        format!("Submission marked as {}.", status.as_str().unwrap_or_default()),
    ))
}
