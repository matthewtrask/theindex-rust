use app::models::{Category, Index, IndexStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_lists_active_indexes_as_json_api_ordered_by_name(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "Zeta" }).await?;
    create!(Index::factory() { name: "Alpha", slug: "alpha", language: "fr" }).await?;
    create!(Index::factory() { name: "Gone", status: IndexStatus::Dead }).await?;
    create!(Index::factory() { name: "Paused", status: IndexStatus::Inactive }).await?;

    let response = app.get("/api/indexes").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/vnd.api+json");

    let body = response.json();
    assert_eq!(body["meta"]["total"], 2);
    assert_eq!(body["data"][0]["type"], "indexes");
    assert!(body["data"][0]["id"].is_string(), "ids are strings per JSON:API");
    assert_eq!(body["data"][0]["attributes"]["name"], "Alpha");
    assert_eq!(body["data"][0]["attributes"]["language"], "fr");
    assert_eq!(body["data"][0]["attributes"]["accepts_submissions"], true);
    assert!(
        body["data"][0]["links"]["self"]
            .as_str()
            .unwrap()
            .ends_with("/api/indexes/alpha")
    );
    assert_eq!(body["data"][1]["attributes"]["name"], "Zeta");
    assert!(body["data"][1]["attributes"]["language"].is_null());

    Ok(())
}

#[laravel::test]
async fn it_filters_by_category_and_language(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "A", category: Category::SearchEngines, language: "de" }).await?;
    create!(Index::factory() { name: "B", category: Category::SearchEngines }).await?;
    create!(Index::factory() { name: "C", category: Category::RandomDiscovery, language: "de" }).await?;

    let total = |query: &'static str| {
        let app = &app;
        async move { app.get(format!("/api/indexes?{query}")).await.json()["meta"]["total"].clone() }
    };

    assert_eq!(total("filter%5Bcategory%5D=search_engines").await, 2);
    assert_eq!(total("filter%5Blanguage%5D=de").await, 2);
    assert_eq!(total("filter[category]=search_engines&filter[language]=de").await, 1);
    assert_eq!(total("filter[category]=unknown").await, 0);
    // array-valued filters are ignored instead of erroring
    assert_eq!(total("filter[category][]=search_engines").await, 3);

    Ok(())
}

#[laravel::test]
async fn it_paginates_with_json_api_links_that_keep_filters(app: Application) -> laravel::Result<()> {
    for name in ["A", "B", "C", "D", "E"] {
        create!(Index::factory() { name: name, category: Category::SearchEngines }).await?;
    }

    let body = app
        .get("/api/indexes?filter[category]=search_engines&page[size]=2&page[number]=2")
        .await
        .json();

    assert_eq!(body["meta"]["per_page"], 2);
    assert_eq!(body["meta"]["current_page"], 2);
    assert_eq!(body["meta"]["last_page"], 3);
    assert_eq!(body["data"][0]["attributes"]["name"], "C");

    let next = body["links"]["next"].as_str().expect("a next link");
    assert!(next.contains("filter%5Bcategory%5D=search_engines"));
    assert!(next.contains("page%5Bnumber%5D=3"));
    assert!(next.contains("page%5Bsize%5D=2"));

    // following next links reaches every entry exactly once
    let mut url = "/api/indexes?page[size]=2".to_owned();
    let mut seen = Vec::new();
    loop {
        let body = app.get(&url).await.json();
        for item in body["data"].as_array().unwrap() {
            seen.push(item["attributes"]["name"].as_str().unwrap().to_owned());
        }
        match body["links"]["next"].as_str() {
            Some(next) => url = next[next.find("/api/").unwrap()..].to_owned(),
            None => break,
        }
    }
    assert_eq!(seen, ["A", "B", "C", "D", "E"]);

    Ok(())
}

#[laravel::test]
async fn page_sizes_are_capped_and_bad_sizes_fall_back(app: Application) {
    let size = |query: &'static str| {
        let app = &app;
        async move { app.get(format!("/api/indexes?{query}")).await.json()["meta"]["per_page"].clone() }
    };

    assert_eq!(size("page[size]=500").await, 100);
    for bad in ["page[size]=0", "page[size]=-5", "page[size]=abc"] {
        assert_eq!(size(bad).await, 25, "{bad}");
    }
}

#[laravel::test]
async fn it_shows_a_single_active_index(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { name: "Marginalia", slug: "marginalia" }).await?;

    let body = app.get("/api/indexes/marginalia").await.assert_ok().json();
    assert_eq!(body["data"]["attributes"]["slug"], "marginalia");

    Ok(())
}

#[laravel::test]
async fn missing_and_delisted_indexes_are_json_api_404s(app: Application) -> laravel::Result<()> {
    create!(Index::factory() { slug: "paused", status: IndexStatus::Inactive }).await?;
    create!(Index::factory() { slug: "gone", status: IndexStatus::Dead }).await?;

    for slug in ["nope", "paused", "gone"] {
        let response = app.get(format!("/api/indexes/{slug}")).await;
        response
            .assert_not_found()
            .assert_header("content-type", "application/vnd.api+json");
        assert_eq!(response.json()["errors"][0]["status"], "404");
        assert_eq!(
            response.json()["errors"][0]["detail"],
            "The requested resource does not exist."
        );
    }

    Ok(())
}

#[laravel::test]
async fn rate_limited_requests_get_a_json_api_error(app: Application) {
    for _ in 0..60 {
        app.get("/api/indexes").await.assert_ok();
    }

    let response = app.get("/api/indexes").await;
    response
        .assert_too_many_requests()
        .assert_header("content-type", "application/vnd.api+json")
        .assert_header_present("retry-after");
    assert_eq!(response.json()["errors"][0]["status"], "429");
}
