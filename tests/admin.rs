use app::models::{Category, Index, IndexStatus, Submission, SubmissionStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

const ADMIN_PAGES: [&str; 3] = ["/admin/stats", "/admin/submissions", "/admin/indexes"];

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    for page in ADMIN_PAGES {
        app.get(page).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn users_who_are_not_admins_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let index = create!(Index::factory() { url: "https://original.example" }).await?;

    for page in ADMIN_PAGES {
        app.get(page).acting_as(&user).await.assert_forbidden();
    }

    app.patch(format!("/admin/indexes/{}", index.id))
        .acting_as(&user)
        .form([
            ("name", "Hijacked"),
            ("url", "https://evil.example"),
            ("description", "x"),
            ("category", "search_engines"),
            ("status", "active"),
        ])
        .await
        .assert_forbidden();
    app.delete(format!("/admin/indexes/{}", index.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    assert_eq!(Index::find_or_fail(index.id).await?.url, "https://original.example");

    Ok(())
}

#[laravel::test]
async fn admins_can_see_every_admin_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(Index::factory() { name: "Marginalia" }).await?;
    create!(Submission {
        name: "Pending one",
        url: "https://p.example",
        description: "x"
    })
    .await?;

    app.get("/admin/stats")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Marginalia");
    app.get("/admin/submissions")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Pending one");
    app.get("/admin/indexes")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Marginalia");

    Ok(())
}

#[laravel::test]
async fn admins_can_log_in(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "admin@example.com", password: "secret-password", is_admin: true }).await?;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "wrong")])
        .await
        .assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "secret-password")])
        .await
        .assert_redirect_to("/admin/stats");

    Ok(())
}

#[laravel::test]
async fn admins_can_edit_an_entry(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let index = create!(Index::factory() { name: "Old name" }).await?;

    app.get(format!("/admin/indexes/{}/edit", index.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Edit: Old name");

    app.patch(format!("/admin/indexes/{}", index.id))
        .acting_as(&admin)
        .form([
            ("name", "New name"),
            ("url", "https://new.example"),
            ("description", "Updated"),
            ("category", "random_discovery"),
            ("language", "fr"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_to("/admin/indexes");

    let index = Index::find_or_fail(index.id).await?;
    assert_eq!(index.name, "New name");
    assert_eq!(index.category, Category::RandomDiscovery);
    assert_eq!(index.language.as_deref(), Some("fr"));
    assert!(!index.accepts_submissions, "an unchecked box means no");

    Ok(())
}

#[laravel::test]
async fn delisting_an_entry_locks_its_status_and_reinstating_unlocks_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let index = Index::factory().create().await?;

    let edit = |status: &'static str| {
        let path = format!("/admin/indexes/{}", index.id);
        let admin = admin.clone();
        let app = &app;
        async move {
            app.patch(&path)
                .acting_as(&admin)
                .form([
                    ("name", "N"),
                    ("url", "https://n.example"),
                    ("description", "D"),
                    ("category", "search_engines"),
                    ("status", status),
                ])
                .await
                .assert_redirect();
        }
    };

    edit("dead").await;
    let delisted = Index::find_or_fail(index.id).await?;
    assert_eq!(delisted.status, IndexStatus::Dead);
    assert!(delisted.status_locked);

    edit("active").await;
    assert!(!Index::find_or_fail(index.id).await?.status_locked);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_an_entry(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let index = Index::factory().create().await?;

    app.delete(format!("/admin/indexes/{}", index.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/indexes");

    assert!(Index::find(index.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn admins_can_review_submissions(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let submission = create!(Submission {
        name: "S",
        url: "https://s.example",
        description: "x"
    })
    .await?;

    app.patch(format!("/admin/submissions/{}", submission.id))
        .acting_as(&admin)
        .form([("status", "approved")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Submission marked as approved.")
        .assert_dont_see("https://s.example");

    assert_eq!(
        Submission::find_or_fail(submission.id).await?.status,
        SubmissionStatus::Approved
    );

    Ok(())
}
