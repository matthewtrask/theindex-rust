use laravel::prelude::*;

use crate::http::handlers::api::indexes;

pub fn routes(route: &mut Router) {
    route.get("/indexes", indexes::index);
    route.get("/indexes/{slug}", indexes::show);

    route.fallback(async || laravel::abort(404));
}
