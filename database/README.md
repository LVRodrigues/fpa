# PostgreSQL

PostgreSQL database for the **FPA Management** application.

[![Static Badge](https://img.shields.io/badge/Entity_Relationship_Diagram-blue)](./diagram.md)

## Docker

The **Dockerfile** file configures a database for use in the **FPA** system.

To create the Docker image for the project, run:

```bash
docker build -f Dockerfile -t fpa/database .
```

To run the image with a volatile database:

```bash
docker run --rm -p 5432:5432/tcp fpa/database
```

To run the image with a persistent database:

```bash
docker run --name fpa-database -p 5432:5432 fpa/database
docker start fpa-database
docker stop fpa-database
```

## Access the Database

Two users are created:

1. **fpa-admin**: user with DBA rights.
2. **fpa-user**: user for system operation.

In both cases, the password is **fpa-pass**.

The database is named **fpa** and is accessible via the address **localhost**, on port **5432**.

As the user **fpa-admin** is the owner of the objects, he has full access to the database.

The user **fpa-user** must provide the unique identifier of the tenant that owns the data on each connection. This isolates the information and does not allow data from one client to be viewed by another.

```sql
SET app.current_tenant = '00000000-0000-0000-0000-000000000000';
```

> Even during development, it is recommended to use the user **fpa-user**.

## User identity

Keycloak manages names and email addresses. The `users` table stores the
Keycloak subject, tenant and registration time. For an existing installation,
check that any corrections made to the previous FPA profile are reflected
in Keycloak before removing the old columns. Coordinate the schema change
with the API deployment so the old version no longer writes to those fields.

```sql
BEGIN;
REVOKE UPDATE ON users FROM "fpa-access";
ALTER TABLE users DROP COLUMN name, DROP COLUMN email;
COMMIT;
```

## Personal data deletion requests

The database image creates the queue in [006-tables.sql](setup/006-tables.sql)
and applies its permissions and tenant policy in [010-roles.sql](setup/010-roles.sql).
The queue holds one pending request per user. The application can submit requests
and read receipts within the current tenant. The database owner can review the
queue for an organization with a parameterized query using the tenant UUID as `$1`.

```sql
SELECT request_id, requested_at, "user"
FROM deletion_requests
WHERE tenant = $1
ORDER BY requested_at;
```

The receipt remains visible to the user while the request is pending. Review
project ownership and retention obligations before processing the request.
Coordinate any account removal with Keycloak because signing in automatically
creates a missing FPA profile. The request references the user, so processing
must account for that reference and any linked projects.
