use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Category, Submission};

const THANKS: &str = "Thanks — your submission is in the queue.";

#[laravel::input(fills = Submission)]
#[validate(anyone)]
pub struct NewSubmission {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, url, max_length(255))]
    pub url: String,
    #[validate(required, max_length(500))]
    pub description: String,
    pub category: Option<Category>,
    #[validate(email, max_length(255))]
    pub submitted_by_email: Option<String>,
}

#[laravel::input]
struct Honeypot {
    website: Option<String>,
}

pub async fn create() -> View {
    view("submit", ())
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    // the honeypot is hidden from people, so only bots fill it in. Pretend it worked.
    let honeypot: Honeypot = request.parse()?;
    if honeypot.website.is_some() {
        return Ok(Redirect::to("/submit").with("success", THANKS));
    }

    let input: NewSubmission = request.validate().await?;
    create!(Submission { ..input }).await?;

    Ok(Redirect::to("/submit").with("success", THANKS))
}
