# Entity Relationship Diagrams

## Overview

```mermaid
erDiagram
    direction LR
    versions

    tenants                 ||..o{ users: "accounts"

    users                   ||--o| deletion_requests: "deletion request"

    tenants                 ||--o{ service_terms_versions: "tenant"

    users                   ||--o{ service_terms_acceptances: "acceptances"

    service_terms_versions  ||..o{ service_terms_texts: "translations"

    service_terms_texts     ||..o{ service_terms_acceptances: "acceptances"

    tenants                 ||--o{ privacy_policy_acknowledgments: "tenant"

    users                   ||--o{ privacy_policy_acknowledgments: "acknowledgments"

    privacy_policy_versions ||--o{ privacy_policy_texts: "translations"

    privacy_policy_texts    ||..o{ privacy_policy_acknowledgments: "acknowledgments"

    tenants                 ||..o{ projects: "tenant"
    tenants                 ||..o{ frontiers: "tenant"
    tenants                 ||..o{ frontier_counts: "tenant"

    users                   ||..o{ projects: "owner"

    projects                ||..o{ frontiers: "frontiers"

    frontiers               ||..o{ frontier_counts: "counts"

    frontier_counts         |o..o{ frontier_counts: "source count"

    tenants                 ||..o{ factors: "tenant"
    tenants                 ||..o{ empiricals: "tenant"

    frontiers               ||..o{ factors: "factors"
    frontiers               ||..o{ empiricals: "empiricals"

    frontier_counts         ||--o{ factors: "factors"
    frontier_counts         ||--o{ empiricals: "empiricals"

    tenants                 ||..o{ functions: "tenant"
    tenants                 ||..o{ functions_datas: "tenant"
    tenants                 ||..o{ functions_transactions: "tenant"
    tenants                 ||..o{ rlrs: "tenant"
    tenants                 ||..o{ alrs: "tenant"
    tenants                 ||..o{ ders: "tenant"

    frontiers               ||..o{ functions: "functions"
    frontiers               ||..o{ functions_datas: "data functions"
    frontiers               ||..o{ functions_transactions: "transactions"

    frontier_counts         ||..o{ functions: "functions"
    frontier_counts         ||..o{ functions_datas: "data functions"
    frontier_counts         ||..o{ functions_transactions: "transactions"

    functions               ||..o| functions_datas: "INHERITS"
    functions               ||..o| functions_transactions: "INHERITS"

    functions_datas         ||--o{ rlrs: "logical records"
    functions_datas         ||--o{ alrs: "references"

    functions_transactions  ||--o{ alrs: "references"

    rlrs                    ||--o{ ders: "elementary data"
```

The overview shows all tables and relationships. Each domain diagram below
includes the columns for its tables and the keys needed to follow links to
other domains.

## Tenants, users and database versions

```mermaid
erDiagram
    tenants                 ||..o{ users: fk_users_tenant
    users                   ||--o| deletion_requests: fk_deletion_requests_user

    tenants {
        id          tenant      PK
        brief       name
        datetime    time
        tenant_status status
        tenant_tier tier
    }

    users {
        id          user        PK
        id          tenant      FK
        datetime    time
    }

    deletion_requests {
        id          user         PK, FK
        id          tenant       FK
        id          request_id   UK
        datetime    requested_at
    }

    versions {
        id          version     PK
        brief       name
        integer     major
        integer     minor
        integer     build
        datetime    time
    }
```

Each user may have one pending deletion request. The composite foreign key
`(tenant, user)` references `uq_users_tenant_user` in `users`, ensuring the
request belongs to the user's tenant. The independent `versions` table tracks
database and application updates.

## Terms of service

```mermaid
erDiagram
    tenants                 ||..o{ users: fk_users_tenant
    tenants                 ||--o{ service_terms_versions: service_terms_versions_tenant_fkey
    users                   ||--o{ service_terms_acceptances: service_terms_acceptances_user_fkey
    service_terms_versions  ||..o{ service_terms_texts: service_terms_texts_tenant_version_fkey
    service_terms_texts     ||..o{ service_terms_acceptances: service_terms_acceptances_tenant_version_text_id_fkey

    tenants {
        id          tenant      PK
    }

    users {
        id          user        PK
        id          tenant      FK
    }

    service_terms_versions {
        uuid        tenant       PK, FK
        text        version      PK
        timestamptz effective_at
        boolean     requires_acceptance
    }

    service_terms_texts {
        uuid        tenant       PK, FK
        uuid        text_id      PK
        text        version      FK
        text        locale
        text        body
        text        sha256
    }

    service_terms_acceptances {
        uuid        tenant       PK, FK
        uuid        user         PK, FK
        text        issuer       PK
        text        version      PK, FK
        uuid        text_id      FK
        timestamptz accepted_at
    }
```

Each tenant has at most one version per `effective_at` timestamp. Each
`(tenant, version, locale)` identifies one text. An acceptance references the
exact text through `(tenant, version, text_id)` and the user through `users.user`.
Row-level security restricts all three tables to the current tenant.

## Privacy policy

```mermaid
erDiagram
    tenants                 ||..o{ users: fk_users_tenant
    tenants                 ||--o{ privacy_policy_acknowledgments: privacy_policy_acknowledgments_tenant_fkey
    users                   ||--o{ privacy_policy_acknowledgments: privacy_policy_acknowledgments_user_fkey
    privacy_policy_versions ||--o{ privacy_policy_texts: privacy_policy_texts_version_fkey
    privacy_policy_texts    ||..o{ privacy_policy_acknowledgments: privacy_policy_acknowledgments_version_text_id_fkey

    tenants {
        id          tenant      PK
    }

    users {
        id          user        PK
        id          tenant      FK
    }

    privacy_policy_versions {
        text        version      PK
        timestamptz effective_at UK
    }

    privacy_policy_texts {
        text        version      PK, FK
        uuid        text_id      PK, UK
        text        locale
        text        body
        text        sha256
    }

    privacy_policy_acknowledgments {
        uuid        tenant       PK, FK
        uuid        user         PK, FK
        text        issuer       PK
        text        version      PK, FK
        uuid        text_id      FK
        timestamptz acknowledged_at
    }
```

The policy is shared across tenants. The `current_privacy_policy` view returns
the texts of the latest version effective at the start of the current statement.
Each `(version, locale)` is unique. An acknowledgment references
`(version, text_id)` and has separate foreign keys to the tenant and user.
Row-level security restricts the acknowledgment history to the current tenant.

Both document histories allow one record per `(tenant, user, issuer, version)`.
The text reference preserves the original language, content and SHA-256 digest.

## Projects, frontiers and counts

```mermaid
erDiagram
    tenants                 ||..o{ users: fk_users_tenant
    tenants                 ||..o{ projects: fk_projects_tenant
    tenants                 ||..o{ frontiers: fk_frontiers_tenant
    tenants                 ||..o{ frontier_counts: frontier_counts_tenant_fkey
    users                   ||..o{ projects: fk_projects_user
    projects                ||..o{ frontiers: fk_frontiers_project
    frontiers               ||..o{ frontier_counts: frontier_counts_frontier_fkey
    frontier_counts         |o..o{ frontier_counts: frontier_counts_source_count_fkey

    tenants {
        id          tenant      PK
    }

    users {
        id          user        PK
        id          tenant      FK
    }

    projects {
        id          project     PK
        id          tenant      FK
        brief       name
        description description
        datetime    time
        id          user        FK
        varchar(20) count_type
    }

    frontiers {
        id          frontier    PK
        id          project     FK
        id          tenant      FK
        brief       name
        description description
        boolean     use_adjustment_factors
        boolean     use_empirical_factors
    }

    frontier_counts {
        uuid        count_id    PK
        uuid        frontier    FK
        uuid        tenant      FK
        uuid        source_count FK
        varchar(255) name
        varchar(255) stage
        varchar(20) count_type
        timestamptz created_at
        boolean     use_adjustment_factors
        boolean     use_empirical_factors
        timestamptz closed_at
        jsonb       frozen_functions
        jsonb       result
        jsonb       original_frozen_functions
        jsonb       original_result
        timestamptz reconciled_at
        boolean     generated_application
    }
```

A count can reference an earlier count through `source_count`. The partial
unique index `ux_frontier_counts_generated_application` allows one generated
application count per non-null `source_count`.

The unique combination `(count_id, frontier, tenant)` in `frontier_counts`
is the target of composite foreign keys in [adjustments](#adjustments) and
[functions and logical records](#functions-and-logical-records).

## Adjustments

```mermaid
erDiagram
    tenants                 ||..o{ frontiers: fk_frontiers_tenant
    tenants                 ||..o{ frontier_counts: frontier_counts_tenant_fkey
    tenants                 ||..o{ factors: fk_factors_tenant
    tenants                 ||..o{ empiricals: fk_empiricals_tenant
    frontiers               ||..o{ frontier_counts: frontier_counts_frontier_fkey
    frontiers               ||..o{ factors: fk_factors_frontier
    frontiers               ||..o{ empiricals: fk_empiricals_frontier
    frontier_counts         ||--o{ factors: fk_factors_count
    frontier_counts         ||--o{ empiricals: fk_empiricals_count

    tenants {
        id          tenant      PK
    }

    frontiers {
        id          frontier    PK
        id          tenant      FK
    }

    frontier_counts {
        uuid        count_id    PK
        uuid        frontier    FK
        uuid        tenant      FK
    }

    factors {
        id          frontier    FK
        factor_type factor      PK
        id          tenant      FK
        influence_type influence
        uuid        count_id    PK, FK
    }

    empiricals {
        id          frontier    FK
        empirical_type empirical PK
        id          tenant      FK
        integer     value
        uuid        count_id    PK, FK
    }
```

Each count has at most one entry per factor and one per empirical parameter.
Both tables reference the count through `(count_id, frontier, tenant)`.

## Functions and logical records

```mermaid
erDiagram
    tenants                 ||..o{ frontiers: fk_frontiers_tenant
    tenants                 ||..o{ frontier_counts: frontier_counts_tenant_fkey
    tenants                 ||..o{ functions: fk_functions_tenant
    tenants                 ||..o{ functions_datas: fk_functions_datas_tenant
    tenants                 ||..o{ functions_transactions: fk_functions_transactions_tenant
    tenants                 ||..o{ rlrs: fk_rlrs_tenant
    tenants                 ||..o{ alrs: fk_alrs_tenant
    tenants                 ||..o{ ders: fk_ders_tenant
    frontiers               ||..o{ frontier_counts: frontier_counts_frontier_fkey
    frontiers               ||..o{ functions: fk_functions_frontier
    frontiers               ||..o{ functions_datas: fk_functions_datas_frontier
    frontiers               ||..o{ functions_transactions: fk_functions_transactions_frontier
    frontier_counts         ||..o{ functions: fk_functions_count
    frontier_counts         ||..o{ functions_datas: fk_functions_datas_count
    frontier_counts         ||..o{ functions_transactions: fk_functions_transactions_count
    functions               ||..o| functions_datas: INHERITS
    functions               ||..o| functions_transactions: INHERITS
    functions_datas         ||--o{ rlrs: fk_rlrs_functions_datas
    functions_datas         ||--o{ alrs: fk_alrs_alr
    functions_transactions  ||--o{ alrs: fk_alrs_function
    rlrs                    ||--o{ ders: fk_ders_rlrs

    tenants {
        id          tenant      PK
    }

    frontiers {
        id          frontier    PK
        id          tenant      FK
    }

    frontier_counts {
        uuid        count_id    PK
        uuid        frontier    FK
        uuid        tenant      FK
    }

    functions {
        id          function    PK
        id          frontier    FK
        id          tenant      FK
        function_type type
        brief       name
        description description
        integer     der_count
        jsonb       der_details
        varchar(20) count_action
        integer     previous_points
        uuid        count_id    FK
        uuid        baseline_function_id
    }

    functions_datas {
        id          function    PK
        id          frontier    FK
        id          tenant      FK
        uuid        count_id    FK
    }

    functions_transactions {
        id          function    PK
        id          frontier    FK
        id          tenant      FK
        uuid        count_id    FK
    }

    alrs {
        id          function    PK, FK
        id          alr         PK, FK
        id          tenant      FK
    }

    rlrs {
        id          function    PK, FK
        brief       name        PK
        description description
        id          tenant      FK
    }

    ders {
        id          function    PK, FK
        brief       rlr         PK, FK
        brief       name        PK
        description description
        id          tenant      FK
    }
```

The `INHERITS` relationships represent PostgreSQL table inheritance. Both
`functions_datas` and `functions_transactions` inherit all columns from
`functions`. The diagram repeats their primary and foreign key columns.
All three tables reference `frontier_counts` through `(count_id, frontier, tenant)`.

The `alrs` table links a transaction function to a data function. Each
`ders` row belongs to a logical record in `rlrs` through `(function, rlr)`.
