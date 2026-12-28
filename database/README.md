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

## Terms of service

The database image creates the schema in [006-tables.sql](setup/006-tables.sql)
and applies permissions and tenant policies in [010-roles.sql](setup/010-roles.sql).
[011-populate.sql](setup/011-populate.sql) publishes version 1.0 for existing tenants
and enables the trigger that initializes each new tenant in both languages.

To upgrade a database that lacks both features, run the **Termos de serviço e
política de privacidade** section of 006 as the database owner, followed by the
corresponding grants, function revocations and four tenant policies in 010.
Finish with the **Termos de serviço e política de privacidade** section of 011
before deploying the API.

Publish each revision as the database owner. Use the tenant UUID, a new version
label, an effective timestamp later than any scheduled version, and both complete
texts. Use a blank line between sections and a line break after each heading.
For immediate publication use `statement_timestamp()`. For a scheduled release
use a timestamp with a time zone.

```sql
SELECT publish_service_terms($1::uuid, $2::text, statement_timestamp(), $3::boolean, $4::text, $5::text);
```

Set `$3` to `true` to require a new acceptance, or `false` to honor previous
acceptances. A user who still owes an acceptance must accept the current text
even after an optional revision. The application records one acceptance per
tenant, user, issuer and version. The original text and language are available
in **My data** and its JSON export.

## Privacy policy

The public notice is shared across organizations. [011-populate.sql](setup/011-populate.sql)
publishes version 1.0 in English and Brazilian Portuguese.

Publish both full texts in one transaction as the database owner. Use a new
version label and an effective time later than any previously scheduled version.
Use `statement_timestamp()` for immediate publication.

```sql
SELECT publish_privacy_policy($1::text, $2::timestamptz, $3::text, $4::text);
```

Start each text with an introduction. Separate sections with a blank line.
Use the first line of each section for its heading and one line per paragraph.
The public page displays the effective version. Signed-in users must explicitly
acknowledge the effective version before accessing projects or managing users.
The API checks each protected request. A new version requires a new acknowledgment
per tenant, user and issuer. **My data** and its JSON export include the original
language, text and date of each acknowledgment.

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
must account for that reference, service terms acceptances, privacy policy acknowledgments and any linked projects.
