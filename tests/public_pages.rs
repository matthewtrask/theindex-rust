use app::models::{Category, Index, IndexStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_lists_entries_grouped_by_category(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "Marginalia", category: Category::SearchEngines }).await?;
    create!(Index::factory() { name: "ooh.directory", category: Category::CuratedDirectories }).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see("2 entries across 6 categories")
        .assert_see_in_order(&["Curated Directories", "ooh.directory", "Search Engines", "Marginalia"]);

    Ok(())
}

#[laravel::test]
async fn the_home_page_filters_by_category(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "Marginalia", category: Category::SearchEngines }).await?;
    create!(Index::factory() { name: "ooh.directory", category: Category::CuratedDirectories }).await?;

    app.get("/?category=search_engines")
        .await
        .assert_ok()
        .assert_see("Marginalia")
        .assert_dont_see("ooh.directory");

    // an unknown category shows everything
    app.get("/?category=nope").await.assert_ok().assert_see("ooh.directory");

    Ok(())
}

#[laravel::test]
async fn entries_added_recently_are_labelled_new(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "Fresh" }).await?;

    app.get("/").await.assert_see_html(">new</span>");

    app.travel(31.days());

    app.get("/").await.assert_dont_see_html(">new</span>");

    Ok(())
}

#[laravel::test]
async fn entries_show_their_language_and_status(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "Blogroll ES", language: "es" }).await?;
    create!(Index::factory() { name: "Gone", status: IndexStatus::Dead }).await?;
    create!(Index::factory() { name: "Closed", accepts_submissions: false }).await?;

    app.get("/")
        .await
        .assert_see("Spanish")
        .assert_see("Dead")
        .assert_see("no submissions");

    Ok(())
}

#[laravel::test]
async fn the_static_pages_render(app: Application) {
    for (path, title) in [
        ("/about", "About | theindex.fyi"),
        ("/colophon", "Colophon | theindex.fyi"),
        ("/badge", "Badge | theindex.fyi"),
        ("/submit", "Submit an entry | theindex.fyi"),
        ("/api/docs", "theindex.fyi API"),
    ] {
        app.get(path).await.assert_ok().assert_see(title);
    }
}

#[laravel::test]
async fn the_home_page_has_social_metadata(app: Application) {
    app.get("/")
        .await
        .assert_see("The indie web index directory | theindex.fyi")
        .assert_see_html(r#"<meta property="og:image""#)
        .assert_see_html(r#"<link rel="canonical""#);
}

#[laravel::test]
async fn the_badge_page_offers_an_embeddable_snippet(app: Application) {
    app.get("/badge")
        .await
        .assert_see("/badges/theindex-88x31.png")
        .assert_see("/badges/theindex-88x31@2x.png 2x");
}

#[laravel::test]
async fn the_sitemap_is_xml(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/xml")
        .assert_see("/about</loc>");
}

#[laravel::test]
async fn robots_txt_keeps_crawlers_out_of_tracked_and_private_paths(app: Application) {
    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_see("Disallow: /admin")
        .assert_see("Disallow: /visit/")
        .assert_see("Sitemap: https://theindex.fyi/sitemap.xml");
}

#[laravel::test]
async fn responses_carry_security_headers(app: Application) {
    app.get("/")
        .await
        .assert_header("x-frame-options", "DENY")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_contains("content-security-policy", "frame-ancestors 'none'")
        .assert_header_missing("strict-transport-security");
}

#[laravel::test]
async fn the_openapi_spec_is_served(app: Application) {
    app.get("/api/openapi.yaml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/yaml")
        .assert_see("openapi:");
}
