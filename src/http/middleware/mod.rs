use laravel::auth::Authenticated;
use laravel::http::{Method, Next, middleware};
use laravel::model::create;
use laravel::prelude::*;

use crate::analytics;
use crate::models::{PageView, User};

// no script-src yet: the theme toggle, badge copy button and Scalar rely on inline scripts
const CONTENT_SECURITY_POLICY: &str = "frame-ancestors 'none'; base-uri 'self'; form-action 'self'; object-src 'none'";

#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let secure = request.is_secure();

    let response = next.run(request).await.with_headers([
        ("content-security-policy", CONTENT_SECURITY_POLICY),
        ("x-frame-options", "DENY"),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
    ]);

    if secure {
        return response.with_header("strict-transport-security", "max-age=31536000");
    }

    response
}

/// Gives every public view the current path, for highlighting the active nav link.
#[middleware]
pub async fn share_current_path(request: Request, next: Next) -> Response {
    laravel::view::share("current_path", request.path());

    next.run(request).await
}

/// Records one row per successful, human GET request to a public page.
#[middleware]
pub async fn log_page_view(request: Request, next: Next) -> laravel::Result<Response> {
    let loggable = request.method() == Method::GET
        && !request.resembles("admin")
        && !request.resembles("admin/*")
        && !analytics::is_bot(&request);

    // log the route template, not the raw path, so secrets in route parameters are never stored
    let path = request
        .current_route()
        .map(|route| route.uri().to_owned())
        .unwrap_or_else(|| request.path().to_owned());

    let referrer = analytics::clean_referrer(request.header("referer"), &laravel::config().app.url.to_string());

    let response = next.run(request).await;

    if loggable && response.status() == StatusCode::OK {
        create!(PageView {
            path: path,
            referrer: referrer,
            visited_at: laravel::now(),
        })
        .await?;
    }

    Ok(response)
}

#[middleware]
pub async fn ensure_admin(
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_admin {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}
