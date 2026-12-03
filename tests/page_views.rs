use app::models::{Index, PageView};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn views() -> laravel::Result<Vec<PageView>> {
    PageView::query().order_by(PageView::id).get().await
}

#[laravel::test]
async fn public_pages_are_logged_with_a_cleaned_referrer(app: Application) -> laravel::Result<()> {
    app.get("/about")
        .header("referer", "https://News.YCombinator.com/item?id=1")
        .await
        .assert_ok();

    let views = views().await?;
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].path, "/about");
    assert_eq!(views[0].referrer.as_deref(), Some("news.ycombinator.com"));

    Ok(())
}

#[laravel::test]
async fn the_route_template_is_logged_instead_of_the_raw_path(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { slug: "secret-ish" }).await?;

    app.get("/api/indexes/secret-ish").await.assert_ok();

    assert_eq!(views().await?.len(), 0, "API requests aren't page views");

    app.get("/?category=search_engines").await.assert_ok();
    assert_eq!(views().await?[0].path, "/");

    Ok(())
}

#[laravel::test]
async fn self_referrals_and_junk_referrers_are_dropped(app: Application) -> laravel::Result<()> {
    for referrer in [
        "http://localhost/about",
        "not a url",
        "http://192.168.0.1/",
        "https://nodot/",
    ] {
        app.get("/").header("referer", referrer).await.assert_ok();
    }

    assert!(views().await?.iter().all(|view| view.referrer.is_none()));

    Ok(())
}

#[laravel::test]
async fn bots_redirects_and_errors_are_not_logged(app: Application) -> laravel::Result<()> {
    app.get("/")
        .header("user-agent", "Mozilla/5.0 (compatible; bingbot/2.0)")
        .await
        .assert_ok();
    app.get("/random").await.assert_redirect();
    app.get("/nope").await.assert_not_found();
    app.get("/admin/stats").await.assert_redirect();

    assert_eq!(views().await?.len(), 0);

    Ok(())
}
