use app::models::{Click, Index, IndexStatus, SupportClick};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn visiting_an_entry_redirects_and_counts_the_click(app: Application) -> laravel::Result<()> {
    let index = create!(Index::factory() { slug: "ooh", url: "https://ooh.directory" }).await?;

    app.get("/visit/ooh").await.assert_redirect_to("https://ooh.directory");

    assert_eq!(Click::query().filter(Click::index_id.eq(index.id)).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_visitor_is_counted_once_per_entry_per_hour(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { slug: "ooh" }).await?;

    app.get("/visit/ooh").await.assert_redirect();
    app.get("/visit/ooh").await.assert_redirect();
    assert_eq!(Click::query().count().await?, 1);

    app.travel(61.minutes());
    app.get("/visit/ooh").await.assert_redirect();
    assert_eq!(Click::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn bots_are_redirected_but_not_counted(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { slug: "ooh" }).await?;

    app.get("/visit/ooh")
        .header("user-agent", "Googlebot/2.1")
        .await
        .assert_redirect();

    assert_eq!(Click::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn visiting_an_unknown_entry_is_a_404(app: Application) {
    app.get("/visit/nope").await.assert_not_found();
}

#[laravel::test]
async fn random_sends_visitors_to_an_active_entry(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { slug: "alive" }).await?;
    create!(Index::factory() { slug: "gone", status: IndexStatus::Dead }).await?;

    for _ in 0..5 {
        app.get("/random").await.assert_redirect_to("/visit/alive");
    }

    Ok(())
}

#[laravel::test]
async fn random_goes_home_when_nothing_is_active(app: Application) {
    app.get("/random").await.assert_redirect_to("/");
}

#[laravel::test]
async fn the_coffee_buttons_redirect_and_count_clicks(app: Application) -> laravel::Result<()> {
    app.get("/support/header")
        .await
        .assert_redirect_to("https://buymeacoffee.com/matthewtrask");
    app.get("/support/footer").await.assert_redirect();
    app.get("/support/footer").await.assert_redirect();

    assert_eq!(SupportClick::query().count().await?, 2);

    app.get("/support/sidebar").await.assert_not_found();

    Ok(())
}
