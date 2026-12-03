use laravel::http::File;
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    view("api_docs", ())
}

pub async fn spec() -> File {
    File::new("docs/openapi.yaml").content_type("application/yaml")
}
