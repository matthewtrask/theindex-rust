use laravel::http::client::reqwest::Url;
use laravel::prelude::*;
use laravel::url;
use serde_json::{Value, json};

use crate::models::{Category, Index, IndexStatus};

const DEFAULT_PAGE_SIZE: u64 = 25;
const MAX_PAGE_SIZE: u64 = 100;

/// JSON:API's bracketed query parameters (`filter[category]`, `page[size]`), read straight from
/// the query string so array-valued parameters such as `filter[category][]` are simply ignored.
struct JsonApiQuery {
    pairs: Vec<(String, String)>,
}

impl JsonApiQuery {
    fn from(request: &Request) -> Self {
        let pairs = Url::parse(&request.full_url())
            .map(|url| url.query_pairs().into_owned().collect())
            .unwrap_or_default();

        JsonApiQuery { pairs }
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(name, value)| name == key && !value.is_empty())
            .map(|(_, value)| value.as_str())
    }

    fn integer(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|value| value.parse().ok())
    }
}

pub async fn index(request: Request) -> laravel::Result<Response> {
    let params = JsonApiQuery::from(&request);

    let mut query = Index::query().filter(Index::status.eq(IndexStatus::Active));

    if let Some(category) = params.get("filter[category]") {
        match Category::from_value(category) {
            Some(category) => query = query.filter(Index::category.eq(category)),
            None => return Ok(collection(&request, &params, Vec::new(), 0, 1, DEFAULT_PAGE_SIZE)),
        }
    }

    if let Some(language) = params.get("filter[language]") {
        query = query.filter(Index::language.eq(language.to_owned()));
    }

    // out-of-range sizes fall back to the default
    let size = match params.integer("page[size]") {
        Some(size) if size >= 1 => (size as u64).min(MAX_PAGE_SIZE),
        _ => DEFAULT_PAGE_SIZE,
    };
    let page = params.integer("page[number]").unwrap_or(1).max(1) as u64;

    let total = query.count().await? as u64;
    let indexes = query
        .order_by(Index::name)
        .order_by(Index::id)
        .for_page(page, size)
        .get()
        .await?;

    Ok(collection(&request, &params, indexes, total, page, size))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Response> {
    let index = Index::query()
        .filter(Index::slug.eq(slug))
        .filter(Index::status.eq(IndexStatus::Active))
        .first_or_fail()
        .await?;

    Ok(json_api(json!({ "data": resource(&index) })))
}

fn collection(
    request: &Request,
    params: &JsonApiQuery,
    indexes: Vec<Index>,
    total: u64,
    page: u64,
    size: u64,
) -> Response {
    let last_page = total.div_ceil(size).max(1);
    let link = |page: u64| page_url(request, params, page, size);

    json_api(json!({
        "data": indexes.iter().map(resource).collect::<Vec<_>>(),
        "meta": {
            "total": total,
            "per_page": size,
            "current_page": page,
            "last_page": last_page,
        },
        "links": {
            "self": link(page),
            "first": link(1),
            "last": link(last_page),
            "prev": (page > 1).then(|| link(page - 1)),
            "next": (page < last_page).then(|| link(page + 1)),
        },
    }))
}

fn resource(index: &Index) -> Value {
    json!({
        "type": "indexes",
        "id": index.id.to_string(),
        "attributes": {
            "name": index.name,
            "slug": index.slug,
            "url": index.url,
            "description": index.description,
            "category": index.category.value(),
            "language": index.language,
            "accepts_submissions": index.accepts_submissions,
            "last_checked_at": index.last_checked_at,
        },
        "links": {
            "self": url::to(&format!("/api/indexes/{}", index.slug)),
        },
    })
}

/// A page link that keeps the request's filters and page size.
fn page_url(request: &Request, params: &JsonApiQuery, page: u64, size: u64) -> String {
    let mut url = Url::parse(&request.url()).expect("the request URL is valid");

    url.query_pairs_mut()
        .extend_pairs(params.pairs.iter().filter(|(name, _)| !name.starts_with("page[")))
        .append_pair("page[number]", &page.to_string())
        .append_pair("page[size]", &size.to_string());

    url.to_string()
}

fn json_api(body: Value) -> Response {
    Json(body)
        .into_response()
        .with_header("content-type", "application/vnd.api+json")
}
