# FPA Server

Application Server for **FPA Management** system.

## Docker

The **Dockerfile** file configures a server for use in the **FPA Management** system.

To create the Docker image for the project, run:

```bash
docker build -f Dockerfile -t fpa-management/fpa-server .
```

To run the image with a volatile server:

```bash
docker run --rm -p 5000:5000/tcp fpa-management/fpa-server
```

To run the image with a persistent server:

```bash
docker run --name fpa-management-server -p 5000:5000 fpa-management/fpa-server
docker start fpa-management-server
docker stop fpa-management-server
```

## Access the Database

Two users are created:

1. **fpa-admin**: user with DBA rights.
2. **fpa-user**: user for system operation.

In both cases, the password is **fpa-pass**.

The database is named **fpa-management** and is accessible via the address **localhost**, on port **5432**.

As the user **fpa-admin** is the owner of the objects, he has full access to the database.

The user **fpa-user** must provide the unique identifier of the tenant that owns the data on each connection. This isolates the information and does not allow data from one client to be viewed by another.

```sql
SET app.current_tenant = '00000000-0000-0000-0000-000000000000';
```

> Even during development, it is recommended to use the user **fpa-user**.

## Dependency and authentication maintenance

`Cargo.lock` is versioned for this application. Use `cargo check --locked` and
`cargo test --locked` to validate the committed dependency resolution. Docker
builds also use `--locked`; dependency updates must include the updated lockfile.

JWKS are fetched from the configured issuer URLs at startup and refreshed every
five minutes. An unknown key ID triggers an additional refresh, limited to one
attempt per issuer every 30 seconds, including failed attempts. Concurrent
refreshes are serialized. Failed or invalid responses preserve the last valid
keys; successful refreshes replace the key set, including removal of old keys.
Only configured issuers and URLs are used.

For `/api/me` and `/api/me/export`, the API reads the current Keycloak account
with the user's access token. The internal account URL is derived from the
matching realm's JWKS URL by replacing `/protocol/openid-connect/certs` with
`/account`. The token needs the account client's `view-profile` or
`manage-account` role for reads and `manage-account` for updates.

Pagination accepts page sizes from 1 to 50. Page indices are limited to
184467440737095517 so that the offset fits PostgreSQL's signed 64-bit range for
any supported page size. Invalid pagination parameters return HTTP 400.

## Logging

The server writes logs to stdout with RFC 3339 timestamps in UTC.
At startup, `RUST_LOG` overrides the default filter
`info,sqlx=error,axum=error,sea_orm=error,tracing=off`.
Restart the server to apply changes.

```bash
RUST_LOG=warn,fpa_server=debug cargo run --locked
```
