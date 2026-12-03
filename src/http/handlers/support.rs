use laravel::model::create;
use laravel::prelude::*;

use crate::analytics;
use crate::models::{SupportClick, SupportSource};

pub const URL: &str = "https://buymeacoffee.com/matthewtrask";

pub async fn show(Params(source): Params<SupportSource>, request: Request) -> laravel::Result<Redirect> {
    let scope = format!("support:{}", serde_json::to_value(source)?.as_str().unwrap_or_default());

    if analytics::counts_as_new_visit(&scope, &request).await? {
        create!(SupportClick {
            source: source,
            clicked_at: laravel::now(),
        })
        .await?;
    }

    Ok(Redirect::to(URL))
}
