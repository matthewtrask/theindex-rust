use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, ImageType, OgImage, OgType, TwitterCard};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::{Application, model};
use serde_json::json;

use crate::http::middleware::{log_page_view, security_headers, share_current_path};
use crate::link_checker::HostResolver;
use crate::models::{Category, LANGUAGES, User};
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_services(|app| {
            app.instance(HostResolver::system());
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.append(security_headers);

            middleware.web(|web| {
                web.append(share_current_path).append(log_page_view);
            });

            middleware.api(|api| {
                api.append(Throttle::per_minute(60).bucket("api"));
            });
        })
        .with_views(|views, _| {
            let categories: Vec<_> = Category::ALL
                .into_iter()
                .map(crate::models::CategoryView::from)
                .collect();

            views.share("categories", categories);
            views.minijinja(|environment| {
                environment.add_filter("number", format_number);
            });
            views.share(
                "languages",
                LANGUAGES.map(|(code, name)| json!({ "code": code, "name": name })),
            );
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .exact_title("theindex.fyi — The index of indie web indexes")
                    .title_template("%s | theindex.fyi")
                    .description("A maintained, canonical meta-index of indie web and small web index sites.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .og_image(OgImage::new("/og.png"))
                    .twitter_card(TwitterCard::SummaryLargeImage)
                    .icon(Icon::new("/favicon.svg").mime(ImageType::Svg))
                    .apple_touch_icon(Icon::new("/apple-touch-icon.png")),
            );
        })
        .with_errors(|errors, config| {
            let debug = config.app.debug;

            // render API errors as the JSON:API error documents described in docs/openapi.yaml
            errors.respond(move |response, _error, request| {
                let is_api = request.resembles("api/*")
                    && !request.resembles("api/docs")
                    && !request.resembles("api/openapi.yaml");
                let status = response.status();

                if !is_api || (status == StatusCode::INTERNAL_SERVER_ERROR && debug) {
                    return response;
                }

                json_api_error(status, response)
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// Formats an integer with thousands separators, like PHP's `number_format`.
fn format_number(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();

    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }

    if value < 0 { format!("-{out}") } else { out }
}

fn json_api_error(status: StatusCode, original: Response) -> Response {
    let title = status.canonical_reason().unwrap_or("Error");
    let detail = match status.as_u16() {
        404 => "The requested resource does not exist.",
        429 => "Rate limit exceeded. Please slow down.",
        _ => title,
    };

    let mut response = (
        status,
        Json(json!({
            "errors": [{ "status": status.as_str(), "title": title, "detail": detail }],
        })),
    )
        .into_response()
        .with_header("content-type", "application/vnd.api+json");

    for name in ["retry-after", "x-ratelimit-limit", "x-ratelimit-remaining"] {
        if let Some(value) = original.headers().get(name) {
            response.headers_mut().insert(name, value.clone());
        }
    }

    response
}
