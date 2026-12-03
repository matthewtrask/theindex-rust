use app::models::{Category, Submission, SubmissionStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn visitors_can_suggest_an_entry(app: Application) -> laravel::Result<()> {
    app.post("/submit")
        .form([
            ("name", "Marginalia"),
            ("url", "https://marginalia.nu"),
            ("description", "A search engine for the small web"),
            ("category", "search_engines"),
            ("submitted_by_email", "me@example.com"),
        ])
        .await
        .assert_redirect_to("/submit")
        .assert_session_has("success", "Thanks — your submission is in the queue.");

    let submission = Submission::query().first().await?.expect("a submission was stored");
    assert_eq!(submission.name, "Marginalia");
    assert_eq!(submission.category, Some(Category::SearchEngines));
    assert_eq!(submission.status, SubmissionStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn category_and_email_are_optional(app: Application) -> laravel::Result<()> {
    app.post("/submit")
        .form([
            ("name", "Indieseek"),
            ("url", "https://indieseek.xyz"),
            ("description", "A directory"),
        ])
        .await
        .assert_redirect_to("/submit");

    assert_eq!(Submission::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn submissions_are_validated(app: Application) -> laravel::Result<()> {
    app.post("/submit")
        .header("referer", "http://localhost/submit")
        .form([
            ("name", ""),
            ("url", "javascript:alert(1)"),
            ("description", ""),
            ("category", "nope"),
            ("submitted_by_email", "not-an-email"),
        ])
        .await
        .assert_invalid(&["name", "url", "description", "category", "submitted_by_email"]);

    assert_eq!(Submission::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn bots_filling_the_honeypot_are_told_it_worked(app: Application) -> laravel::Result<()> {
    app.post("/submit")
        .form([
            ("name", "Spam"),
            ("url", "https://spam.example"),
            ("description", "Spam"),
            ("website", "https://spam.example"),
        ])
        .await
        .assert_redirect_to("/submit");

    assert_eq!(Submission::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn submissions_are_rate_limited(app: Application) {
    for _ in 0..5 {
        app.post("/submit")
            .form([("name", "A"), ("url", "https://a.example"), ("description", "A")])
            .await
            .assert_redirect();
    }

    app.post("/submit")
        .form([("name", "A"), ("url", "https://a.example"), ("description", "A")])
        .await
        .assert_too_many_requests();
}
