# Repository Guidelines

FPA manages projects using Function Point Analysis. For frontend work, follow
`fpa-client/AGENTS.md` and use the running development services. Leave service
lifecycle and backend tests out of client-only tasks.

## Project Structure

- `fpa-client/src/app/` contains Angular components and services. Static assets
  live in `public/` and translation catalogs in `src/locale/` under the client.
- `fpa-server/src/` contains the Rust API. Look in `handlers/` for Axum request
  handlers and `model/` for SeaORM models. Server assets live in `fpa-server/assets/`.
- `database/setup/` contains numbered PostgreSQL initialization scripts.
  Preserve their execution order when adding schema dependencies.
- `oauth-2/` contains Keycloak realm configuration.

## Build and Development

For full-stack setup, run `docker compose up --build` from the repository root.
It starts PostgreSQL, Keycloak, the API on port 5000, and the client on port 80.

- In `fpa-client/`, install dependencies with `npm ci`. Run `npm start` for English
  or `npm run pt` for Brazilian Portuguese. Use `npm run build` to compile both locales.
- In `fpa-server/`, run `cargo build` to compile the API. Use `cargo run` for local
  development with PostgreSQL and Keycloak running and port 5000 free.

## Coding Style and Localization

Use four spaces in Rust, snake_case for functions and modules, and PascalCase
for types. Check formatting with `cargo fmt --check`.

Match surrounding Angular files. Use tabs, single quotes, semicolons, PascalCase
classes, and camelCase members. Keep templates and SCSS beside files such as
`projects.component.ts`. After changing English UI text, run `npm run i18n`
and update Brazilian Portuguese translations in `src/locale/messages.pt.xlf`.

## Testing

Run `npm test` in the client for Jasmine/Karma tests. Add adjacent `*.spec.ts`
files manually. No client coverage threshold is configured.

Run `cargo test` in the server against a disposable development stack.
Tokio integration tests call the live API. Group tests by resource in
`tests/`, reuse `tests/shared/`, and run individual suites with
`cargo test --test projects`. Check tenant isolation when changing data access.

## Commits and Pull Requests

Write descriptive commit subjects in English or Portuguese. History uses no
fixed prefix. Explain the change, link relevant issues, report validation,
and include screenshots for UI changes. Commit corresponding lockfile updates
with dependency changes. Keep private credentials and tokens out of Git.
