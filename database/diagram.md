# Entity Relationship Diagram

```mermaid
erDiagram
    tenants                 ||..o{ users: fk_users_tenant
    tenants                 ||..o{ projects: fk_projects_tenant
    tenants                 ||..o{ frontiers: fk_frontiers_tenant
    tenants                 ||..o{ frontier_counts: frontier_counts_tenant_fkey
    tenants                 ||..o{ factors: fk_factors_tenant
    tenants                 ||..o{ empiricals: fk_empiricals_tenant
    tenants                 ||..o{ functions: fk_functions_tenant
    tenants                 ||..o{ functions_datas: fk_functions_datas_tenant
    tenants                 ||..o{ functions_transactions: fk_functions_transactions_tenant
    tenants                 ||..o{ rlrs: fk_rlrs_tenant
    tenants                 ||..o{ alrs: fk_alrs_tenant
    tenants                 ||..o{ ders: fk_ders_tenant

    users                   ||..o{ projects: fk_projects_user
    users                   ||--o| deletion_requests: fk_deletion_requests_user

    projects                ||..o{ frontiers: fk_frontiers_project

    frontiers               ||..o{ frontier_counts: frontier_counts_frontier_fkey
    frontiers               ||..o{ factors: fk_factors_frontier
    frontiers               ||..o{ empiricals: fk_empiricals_frontier
    frontiers               ||..o{ functions: fk_functions_frontier
    frontiers               ||..o{ functions_datas: fk_functions_datas_frontier
    frontiers               ||..o{ functions_transactions: fk_functions_transactions_frontier

    frontier_counts         |o..o{ frontier_counts: frontier_counts_source_count_fkey
    frontier_counts         ||--o{ factors: fk_factors_count
    frontier_counts         ||--o{ empiricals: fk_empiricals_count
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
        brief       name
        datetime    time
        tenant_status status
        tenant_tier tier
    }

    users {
        id          user        PK
        id          tenant      FK
        brief       name
        brief       email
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

    alrs {
        id          function    PK, FK
        id          alr         PK, FK
        id          tenant      FK
    }
```

Each user may have one pending deletion request. The composite foreign key
`(tenant, user)` references `uq_users_tenant_user` in `users`, ensuring the
request belongs to the user's tenant.

The `INHERITS` relationships represent PostgreSQL table inheritance. Both
`functions_datas` and `functions_transactions` inherit all columns from
`functions`, and the diagram repeats their primary and foreign key columns.

The count relationships from `factors`, `empiricals`, and the three function
tables use the composite foreign key `(count_id, frontier, tenant)`, which
references the unique combination of the same columns in `frontier_counts`.

The unique partial index `ux_frontier_counts_generated_application` allows one
generated application count per non-null `source_count`.
