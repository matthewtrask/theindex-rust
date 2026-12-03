# theindex.fyi (Laravel for Rust)

theindex.fyi is a curated meta-index of indie web and small web index sites: a manually maintained directory of directories. This is a port of the Laravel (PHP) app to Laravel for Rust. Pages are server-rendered MiniJinja views styled with Tailwind; there is no Inertia or React.

## How it works

- `/` lists every entry grouped by `Category`, with optional `?category=` filtering. `/random` picks an active entry and sends the visitor through `/visit/{slug}`.
- Outbound links always go through `/visit/{slug}`, which records a `Click` (once per visitor per entry per hour, never for bots) and redirects. `/support/{header|footer}` does the same for the coffee buttons.
- `/submit` stores a pending `Submission`. A hidden `website` honeypot field makes bots think it worked. Submissions are throttled to 5 a minute and 20 a day per IP.
- `/admin/*` requires a logged-in user with `is_admin` (`ensure_admin` middleware). It shows stats, pending submissions, and entries. Stats use the `America/Chicago` day boundary, while the database stores UTC. Approved submissions must still be added as `Index` records by hand.
- The JSON:API lives at `/api/indexes` and `/api/indexes/{slug}`, rate limited to 60 a minute. Its bracketed query parameters (`filter[category]`, `page[size]`) are read from the raw query string in `http/handlers/api/indexes.rs`. API errors are rewritten into JSON:API error documents in `src/app.rs` (`with_errors`). `docs/openapi.yaml` is hand-maintained and served at `/api/openapi.yaml`, with Scalar at `/api/docs`. When changing API response shapes, update both.
- `log_page_view` (web middleware) records one `PageView` per successful, human GET to a public page. It stores the route template rather than the raw path, and the referrer only as a hostname, with self-referrals dropped.
- `laravel indexes:check-links [--id=N]` (`src/console/check_links.rs`, logic in `src/link_checker.rs`) marks entries active, inactive (non-2xx or a parked domain), or dead (unreachable). It refuses private addresses on every redirect hop and pins the vetted IP. Entries an admin delisted (`status_locked`) are skipped. It's scheduled weekly.
- Local dev and tests use SQLite (`DB_CONNECTION=sqlite`). Production uses Postgres. Both driver features are enabled in `Cargo.toml`.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (security headers, page-view logging, admin gate).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands and the schedule.
- `src/analytics.rs`, `src/link_checker.rs` — Visit counting and the link checker.
- `database/migrations/` — SQL migrations.
- `resources/views/` — MiniJinja templates (`layouts/public.html` for the site, `layouts/admin.html` for the admin).
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
