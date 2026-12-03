use laravel::prelude::*;
use laravel::url;
use laravel::view::View;
use serde_json::json;

pub async fn show() -> View {
    let urls = [
        ("/", "1.0", "weekly"),
        ("/about", "0.5", "monthly"),
        ("/submit", "0.6", "monthly"),
        ("/badge", "0.3", "yearly"),
    ]
    .map(
        |(path, priority, changefreq)| json!({ "url": url::to(path), "priority": priority, "changefreq": changefreq }),
    );

    view("sitemap", data! { urls }).with_header("content-type", "application/xml")
}
