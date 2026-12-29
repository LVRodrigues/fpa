# Entity Relationship Diagrams

## Overview

```mermaid
erDiagram
    direction LR
    versions

    tenants                          ||..o{ users: "accounts"

    users                            ||..o| deletion_requests: "deletion request"

    "legal.service_terms_versions"   ||--o{ "legal.service_terms_texts": "translations"
    "legal.service_terms_texts"      ||..o{ "public.service_terms_acceptances": "accepted text"
    users                            ||--o{ "public.service_terms_acceptances": "tenant and user"

    "legal.privacy_policy_versions"  ||--o{ "legal.privacy_policy_texts": "translations"
    "legal.privacy_policy_texts"     ||..o{ "public.privacy_policy_acknowledgments": "acknowledged text"
    users                            ||--o{ "public.privacy_policy_acknowledgments": "tenant and user"

    tenants                          ||..o{ projects: "tenant"
    tenants                          ||..o{ frontiers: "tenant"
    tenants                          ||..o{ frontier_counts: "tenant"

    users                            ||..o{ projects: "owner"

    projects                         ||..o{ frontiers: "frontiers"

    frontiers                        ||..o{ frontier_counts: "counts"

    frontier_counts                  |o..o{ frontier_counts: "source count"

    tenants                          ||..o{ factors: "tenant"
    tenants                          ||..o{ empiricals: "tenant"

    frontiers                        ||..o{ factors: "factors"
    frontiers                        ||..o{ empiricals: "empiricals"

    frontier_counts                  ||--o{ factors: "factors"
    frontier_counts                  ||--o{ empiricals: "empiricals"

    tenants                          ||..o{ functions: "tenant"
    tenants                          ||..o{ functions_datas: "tenant"
    tenants                          ||..o{ functions_transactions: "tenant"
    tenants                          ||..o{ rlrs: "tenant"
    tenants                          ||..o{ alrs: "tenant"
    tenants                          ||..o{ ders: "tenant"

    frontiers                        ||..o{ functions: "functions"
    frontiers                        ||..o{ functions_datas: "data functions"
    frontiers                        ||..o{ functions_transactions: "transactions"

    frontier_counts                  ||..o{ functions: "functions"
    frontier_counts                  ||..o{ functions_datas: "data functions"
    frontier_counts                  ||..o{ functions_transactions: "transactions"

    functions                        ||..o| functions_datas: "INHERITS"
    functions                        ||..o| functions_transactions: "INHERITS"

    functions_datas                  ||--o{ rlrs: "logical records"
    functions_datas                  ||--o{ alrs: "references"

    functions_transactions           ||--o{ alrs: "references"

    rlrs                             ||--o{ ders: "elementary data"
```

Code Solver publishes the terms of service and privacy policy in the shared
`legal` schema. The `public` schema holds the tenant accounts and their
individual decisions. Each decision links a user in one tenant to the exact
translation displayed. The domain diagrams below show the columns and keys
behind these relationships.

## Tenants, users and database versions

```mermaid
erDiagram
    tenants                 ||..o{ users: fk_users_tenant
    users                   ||..o| deletion_requests: fk_deletion_requests_user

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
    direction LR
    tenants                         ||..o{ users: "tenant"
    users                           ||--o{ "public.service_terms_acceptances": "tenant, user"
    "legal.service_terms_versions"  ||--o{ "legal.service_terms_texts": "version"
    "legal.service_terms_texts"     ||..o{ "public.service_terms_acceptances": "version, text_id"

    tenants {
        id          tenant      PK
    }

    users {
        id          user        PK
        id          tenant      FK
    }

    "legal.service_terms_versions" {
        text        version      PK
        timestamptz effective_at UK
        boolean     requires_acceptance
    }

    "legal.service_terms_texts" {
        text        version      PK, FK
        uuid        text_id      PK, UK
        text        locale
        text        body
        text        sha256
    }

    "public.service_terms_acceptances" {
        uuid        tenant       PK, FK
        uuid        user         PK, FK
        text        issuer       PK
        text        version      PK, FK
        uuid        text_id      FK
        uuid        original_text_id "Migrated records only"
        timestamptz accepted_at
    }
```

The `legal.current_service_terms` view selects the latest effective version
for every organization. The `requires_acceptance` flag determines whether a
revision requires a new acceptance. For migrated records, `original_text_id`
preserves the identifier shown before the catalog was unified.

## Privacy policy

```mermaid
erDiagram
    direction LR
    tenants                          ||..o{ users: "tenant"
    users                            ||--o{ "public.privacy_policy_acknowledgments": "tenant, user"
    "legal.privacy_policy_versions"  ||--o{ "legal.privacy_policy_texts": "version"
    "legal.privacy_policy_texts"     ||..o{ "public.privacy_policy_acknowledgments": "version, text_id"

    tenants {
        id          tenant      PK
    }

    users {
        id          user        PK
        id          tenant      FK
    }

    "legal.privacy_policy_versions" {
        text        version      PK
        timestamptz effective_at UK
    }

    "legal.privacy_policy_texts" {
        text        version      PK, FK
        uuid        text_id      PK, UK
        text        locale
        text        body
        text        sha256
    }

    "public.privacy_policy_acknowledgments" {
        uuid        tenant       PK, FK
        uuid        user         PK, FK
        text        issuer       PK
        text        version      PK, FK
        uuid        text_id      FK
        timestamptz acknowledged_at
    }
```

The `legal.current_privacy_policy` view returns the latest effective policy.
Each new version requires acknowledgment from every user.

In both catalogs, `(version, locale)` identifies one translation. Each history
uses `(tenant, user)` to identify the account and `(version, text_id)` to
reference the original language, content and SHA-256 digest. Row-level
security restricts both histories to the current tenant. Each history allows
one decision per `(tenant, user, issuer, version)`.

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
