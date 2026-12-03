use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::{admin, api_docs, home, random, session, sitemap, submissions, support, visit};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route
        .get("/", home::index)
        .with_head(Head::new().title("The indie web index directory"));

    route.view("/about", "about").with_head(
        Head::new().title("About").description(
            "theindex.fyi is a maintained, canonical meta-index of indie web and small web index sites — the index of indexes.",
        ),
    );
    route.view("/colophon", "colophon").with_head(
        Head::new()
            .title("Colophon")
            .description("The tools and open source software that power theindex.fyi."),
    );
    route.view("/badge", "badge").with_head(
        Head::new()
            .title("Badge")
            .description("An 88×31 badge for sites listed on theindex.fyi."),
    );

    route.get("/random", random::show);
    route.get("/visit/{index:slug}", visit::show);
    route.get("/support/{source}", support::show);

    route
        .get("/submit", submissions::create)
        .with_head(Head::new().title("Submit an entry").description(
        "Suggest a new indie web or small web index for inclusion in theindex.fyi. Submissions are reviewed manually.",
    ));
    route
        .post("/submit", submissions::store)
        .middleware(Throttle::per_minute(5).bucket("submissions").and(Limit::per_day(20)));

    route.get("/sitemap.xml", sitemap::show);
    route.get("/api/openapi.yaml", api_docs::spec);
    route.get("/api/docs", api_docs::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", session::create)
            .with_head(Head::new().title("Log in"));
        route.post("/login", session::store);
    });
    route.post("/logout", session::destroy).middleware(Authenticate);

    route
        .prefix("/admin")
        .middleware(Authenticate)
        .middleware(ensure_admin)
        .with_head(Head::new().robots(Robots::None).title_template("%s | Admin"))
        .group(|route| {
            route
                .get("/stats", admin::stats::show)
                .with_head(Head::new().title("Stats"));
            route
                .get("/submissions", admin::submissions::index)
                .with_head(Head::new().title("Submissions"));
            route.patch("/submissions/{submission}", admin::submissions::update);
            route
                .get("/indexes", admin::indexes::index)
                .with_head(Head::new().title("Entries"));
            route.get("/indexes/{index}/edit", admin::indexes::edit);
            route.patch("/indexes/{index}", admin::indexes::update);
            route.delete("/indexes/{index}", admin::indexes::destroy);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
