pub mod analytics;
mod app;
pub mod config;
mod console;
pub mod http;
pub mod link_checker;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
