use app::link_checker::{self, HostResolver};
use app::models::{Index, IndexStatus};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn resolver() -> HostResolver {
    HostResolver::fake([
        ("alive.example", "93.184.216.34"),
        ("parked.example", "93.184.216.35"),
        ("broken.example", "93.184.216.36"),
        ("moved.example", "93.184.216.37"),
        ("internal.example", "10.0.0.5"),
        ("metadata.example", "169.254.169.254"),
    ])
}

#[laravel::test]
async fn it_classifies_sites(_app: Application) {
    let _http = client::fake()
        .with("alive.example", "<html>My indie blog directory</html>")
        .with("parked.example", "<html>This Domain Is For Sale!</html>")
        .with("broken.example", 500)
        .with(
            "moved.example",
            client::response()
                .status(301)
                .header("location", "https://alive.example/"),
        );

    let resolver = resolver();

    assert_eq!(
        link_checker::check("https://alive.example", &resolver).await,
        IndexStatus::Active
    );
    assert_eq!(
        link_checker::check("https://parked.example", &resolver).await,
        IndexStatus::Inactive
    );
    assert_eq!(
        link_checker::check("https://broken.example", &resolver).await,
        IndexStatus::Inactive
    );
    assert_eq!(
        link_checker::check("https://moved.example", &resolver).await,
        IndexStatus::Active
    );
    assert_eq!(
        link_checker::check("https://unknown.example", &resolver).await,
        IndexStatus::Dead
    );
}

#[laravel::test]
async fn it_refuses_private_addresses_and_odd_schemes(_app: Application) {
    let http = client::fake();
    let resolver = resolver();

    for url in [
        "https://internal.example",
        "http://metadata.example/latest/meta-data",
        "http://127.0.0.1",
        "http://[::1]/",
        "ftp://alive.example",
    ] {
        assert_eq!(link_checker::check(url, &resolver).await, IndexStatus::Dead, "{url}");
    }

    http.assert_nothing_sent();
}

#[laravel::test]
async fn redirects_into_private_networks_are_refused(_app: Application) {
    let _http = client::fake().with(
        "moved.example",
        client::response()
            .status(302)
            .header("location", "http://internal.example/admin"),
    );

    assert_eq!(
        link_checker::check("https://moved.example", &resolver()).await,
        IndexStatus::Dead
    );
}

#[laravel::test]
async fn the_command_updates_statuses_but_leaves_locked_entries_alone(app: Application) -> laravel::Result<()> {
    app.swap(resolver());
    let _http = client::fake()
        .with("alive.example", "ok")
        .with("parked.example", "buy this domain");

    let alive = create!(Index::factory() { url: "https://alive.example", status: IndexStatus::Dead }).await?;
    let parked = create!(Index::factory() { url: "https://parked.example" }).await?;
    let locked =
        create!(Index::factory() { url: "https://alive.example", status: IndexStatus::Dead, status_locked: true })
            .await?;

    app.command("indexes:check-links").await.assert_successful();

    let alive = Index::find_or_fail(alive.id).await?;
    assert_eq!(alive.status, IndexStatus::Active);
    assert!(alive.last_checked_at.is_some());
    assert_eq!(Index::find_or_fail(parked.id).await?.status, IndexStatus::Inactive);

    let locked = Index::find_or_fail(locked.id).await?;
    assert_eq!(locked.status, IndexStatus::Dead);
    assert!(locked.last_checked_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_command_can_check_a_single_entry(app: Application) -> laravel::Result<()> {
    app.swap(resolver());
    let _http = client::fake().with("parked.example", "domain parking");

    let checked = create!(Index::factory() { url: "https://parked.example" }).await?;
    let skipped = create!(Index::factory() { url: "https://parked.example" }).await?;

    app.command(&format!("indexes:check-links --id={}", checked.id))
        .await
        .assert_successful();

    assert_eq!(Index::find_or_fail(checked.id).await?.status, IndexStatus::Inactive);
    assert_eq!(Index::find_or_fail(skipped.id).await?.status, IndexStatus::Active);

    Ok(())
}
