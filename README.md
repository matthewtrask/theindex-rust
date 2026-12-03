# theindex.fyi

A curated meta-index of indie web and small web index sites, built with [Laravel for Rust](https://laravel.com/rust). This is a port of the original Laravel (PHP) application.

## Getting started

```sh
cp .env.example .env    # SQLite by default
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed    # 39 entries, plus admin@theindex.fyi / changeme
npm install && npm run build
cargo run               # http://127.0.0.1:8000
```

For live CSS reloading, run `npm run dev` instead of `npm run build` alongside the server.

## Commands

```sh
cargo test                                # run the test suite
cargo clippy --all-targets                # lint
cargo fmt                                 # format
cargo run -- indexes:check-links --id=1   # check one entry's link
cargo run -- route:list                   # list routes
```

## Deployment

Production uses Postgres. Set `DB_CONNECTION=postgres` and `DATABASE_URL=postgres://...`, then build with `npm run build && cargo build --release`. Ship the binary with `public/`, `resources/views/` and `docs/`. Run `./theindex-rust migrate` on each deploy. The link checker runs from the scheduler, which needs one cron entry:

```
* * * * * cd /path/to/app && ./theindex-rust schedule:run >> /dev/null 2>&1
```
