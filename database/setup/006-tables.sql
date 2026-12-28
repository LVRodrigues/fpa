--==============================================================================
-- Tables
--==============================================================================

--==============================================================================
-- Controle de Versões.
--==============================================================================

CREATE TABLE versions (
    version id,
    name    brief,
    major   INTEGER     NOT NULL DEFAULT 0,
    minor   INTEGER     NOT NULL DEFAULT 0,
    build   INTEGER     NOT NULL DEFAULT 0,
    time    datetime    NOT NULL
);

COMMENT ON TABLE versions           IS 'Application update records.';
COMMENT ON COLUMN versions.version  IS 'Unique identifier of the Version record.';
COMMENT ON COLUMN versions.name     IS 'Updated module name.';
COMMENT ON COLUMN versions.major    IS 'Major Version identification number.';
COMMENT ON COLUMN versions.minor    IS 'Minor Version identification number.';
COMMENT ON COLUMN versions.build    IS 'Build Version identification.';
COMMENT ON COLUMN versions.time     IS 'Version record time.';

ALTER TABLE versions ADD 
    CONSTRAINT pk_versions
    PRIMARY KEY (version);

COMMENT ON INDEX pk_versions IS 'Primary key of the Version registry.';

CREATE UNIQUE INDEX uq_versions ON versions (name, major, minor, build);

COMMENT ON INDEX uq_versions IS 'Unique index to register a Version, consisting of the name and identifiers.';

--==============================================================================
-- Controle de Inquilinos (Multi Tenant)
--==============================================================================

CREATE TABLE tenants (
    tenant  id,
    name    brief,
    time    datetime        NOT NULL,
    status  tenant_status   NOT NULL,
    tier    tenant_tier     NOT NULL
);

COMMENT ON TABLE tenants            IS 'Tenant of the system.';
COMMENT ON COLUMN tenants.tenant    IS 'Unique Tenant identifier.';
COMMENT ON COLUMN tenants.name      IS 'Tenant identification name.';
COMMENT ON COLUMN tenants.time      IS 'Tenant registration time.';
COMMENT ON COLUMN tenants.status    IS 'Tenant status.';
COMMENT ON COLUMN tenants.tier      IS 'Tenant access level.';

ALTER TABLE tenants ADD
    CONSTRAINT pk_tenants
    PRIMARY KEY (tenant);

COMMENT ON INDEX pk_tenants IS 'Primary key of the Tenant.';

CREATE INDEX ix_tenants_status ON tenants (status);

COMMENT ON INDEX ix_tenants_status IS 'Index to select the status of tenants.';

CREATE INDEX ix_tenants_tier ON tenants (tier);

COMMENT ON INDEX ix_tenants_tier IS 'Index to select the tier of tenants.';

CREATE UNIQUE INDEX uq_tenants_tenant_name ON tenants (tenant, name);

COMMENT ON INDEX uq_tenants_tenant_name IS 'Exclusive name of Project in a Tenant.';

CREATE TABLE users (
    "user"      id,
    tenant      id,
    time        datetime    NOT NULL
);

COMMENT ON TABLE users          IS 'User of the system.';
COMMENT ON COLUMN users."user"  IS 'Unique User identifier.';
COMMENT ON COLUMN users.tenant  IS 'Tenant owner of the User.';
COMMENT ON COLUMN users.time    IS 'User registration time.';

ALTER TABLE users ADD
    CONSTRAINT pk_users
    PRIMARY KEY ("user");

COMMENT ON INDEX pk_users IS 'Primary key of the Users.';

ALTER TABLE users ADD
    CONSTRAINT fk_users_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_users_tenant ON users (tenant);

COMMENT ON INDEX ix_users_tenant IS 'Index to management access on tenant scope.';

ALTER TABLE users ADD
    CONSTRAINT uq_users_tenant_user
    UNIQUE (tenant, "user");

-- One pending deletion request per user.
CREATE TABLE deletion_requests (
    "user"       id PRIMARY KEY,
    tenant       id,
    request_id   id UNIQUE,
    requested_at datetime NOT NULL DEFAULT CURRENT_TIMESTAMP
);

COMMENT ON TABLE deletion_requests IS 'Pending personal data deletion requests.';
COMMENT ON COLUMN deletion_requests."user" IS 'User who submitted the request.';
COMMENT ON COLUMN deletion_requests.tenant IS 'Tenant of the requesting user.';
COMMENT ON COLUMN deletion_requests.request_id IS 'Unique receipt identifier.';
COMMENT ON COLUMN deletion_requests.requested_at IS 'Request submission time.';

ALTER TABLE deletion_requests ADD
    CONSTRAINT fk_deletion_requests_user
    FOREIGN KEY (tenant, "user")
    REFERENCES users (tenant, "user");

--==============================================================================
-- Termos de serviço e política de privacidade
--==============================================================================

BEGIN;

CREATE TABLE service_terms_versions (
    tenant uuid NOT NULL REFERENCES tenants (tenant),
    version text NOT NULL CHECK (btrim(version) <> ''),
    effective_at timestamptz NOT NULL,
    requires_acceptance boolean NOT NULL,
    PRIMARY KEY (tenant, version),
    UNIQUE (tenant, effective_at)
);

CREATE TABLE service_terms_texts (
    tenant uuid NOT NULL,
    text_id uuid NOT NULL DEFAULT gen_random_uuid(),
    version text NOT NULL,
    locale text NOT NULL CHECK (locale IN ('en', 'pt')),
    body text NOT NULL CHECK (btrim(body) <> ''),
    sha256 text NOT NULL CHECK (sha256 = encode(sha256(convert_to(body, 'UTF8')), 'hex')),
    PRIMARY KEY (tenant, text_id),
    UNIQUE (tenant, version, locale),
    UNIQUE (tenant, version, text_id),
    FOREIGN KEY (tenant, version) REFERENCES service_terms_versions (tenant, version)
);

CREATE TABLE service_terms_acceptances (
    tenant uuid NOT NULL,
    "user" uuid NOT NULL REFERENCES users ("user"),
    issuer text NOT NULL,
    version text NOT NULL,
    text_id uuid NOT NULL,
    accepted_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (tenant, "user", issuer, version),
    FOREIGN KEY (tenant, version, text_id) REFERENCES service_terms_texts (tenant, version, text_id)
);

CREATE INDEX service_terms_acceptances_user ON service_terms_acceptances ("user");

-- The public notice is shared by all organizations. Only the history is private.
CREATE TABLE privacy_policy_versions (
    version text PRIMARY KEY CHECK (btrim(version) <> ''),
    effective_at timestamptz NOT NULL UNIQUE
);

CREATE TABLE privacy_policy_texts (
    version text NOT NULL REFERENCES privacy_policy_versions (version),
    text_id uuid NOT NULL DEFAULT gen_random_uuid(),
    locale text NOT NULL CHECK (locale IN ('en', 'pt')),
    body text NOT NULL CHECK (btrim(body) <> ''),
    sha256 text NOT NULL CHECK (sha256 = encode(sha256(convert_to(body, 'UTF8')), 'hex')),
    PRIMARY KEY (version, text_id),
    UNIQUE (version, locale),
    UNIQUE (text_id)
);

CREATE TABLE privacy_policy_acknowledgments (
    tenant uuid NOT NULL REFERENCES tenants (tenant),
    "user" uuid NOT NULL REFERENCES users ("user"),
    issuer text NOT NULL,
    version text NOT NULL,
    text_id uuid NOT NULL,
    acknowledged_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (tenant, "user", issuer, version),
    FOREIGN KEY (version, text_id) REFERENCES privacy_policy_texts (version, text_id)
);

CREATE INDEX privacy_policy_acknowledgments_user ON privacy_policy_acknowledgments ("user");

-- An optional revision never clears an outstanding mandatory acceptance.
CREATE FUNCTION service_terms_pending(p_tenant uuid, p_user uuid, p_issuer text)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT NOT EXISTS (
        SELECT 1 FROM service_terms_acceptances a
        JOIN service_terms_versions v USING (tenant, version)
        WHERE a.tenant = p_tenant AND a."user" = p_user AND a.issuer = p_issuer
          AND v.effective_at <= statement_timestamp()
          AND v.effective_at >= (
              SELECT max(effective_at) FROM service_terms_versions
              WHERE tenant = p_tenant AND requires_acceptance AND effective_at <= statement_timestamp()
          )
    );
$$;

-- Publish both translations atomically. The API takes the shared lock when accepting.
CREATE FUNCTION publish_service_terms(
    p_tenant uuid, p_version text, p_effective_at timestamptz,
    p_requires_acceptance boolean, p_en text, p_pt text
) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(hashtextextended('service_terms:' || p_tenant, 0));
    IF EXISTS (SELECT 1 FROM service_terms_versions WHERE tenant = p_tenant) THEN
        IF p_effective_at < statement_timestamp() OR EXISTS (
            SELECT 1 FROM service_terms_versions
            WHERE tenant = p_tenant AND effective_at >= p_effective_at
        ) THEN
            RAISE EXCEPTION 'New terms must take effect after all previous versions and no earlier than publication';
        END IF;
    ELSIF NOT p_requires_acceptance OR p_effective_at > statement_timestamp() THEN
        RAISE EXCEPTION 'Initial terms must be effective immediately and require acceptance';
    END IF;

    INSERT INTO service_terms_versions (tenant, version, effective_at, requires_acceptance)
    VALUES (p_tenant, p_version, p_effective_at, p_requires_acceptance);
    INSERT INTO service_terms_texts (tenant, version, locale, body, sha256)
    SELECT p_tenant, p_version, locale, body, encode(sha256(convert_to(body, 'UTF8')), 'hex')
    FROM (VALUES ('en', p_en), ('pt', p_pt)) AS texts(locale, body);
END;
$$;

-- New organizations start with the same bilingual terms as existing organizations.
CREATE FUNCTION seed_service_terms(p_tenant uuid) RETURNS void LANGUAGE sql AS $$
    SELECT publish_service_terms(p_tenant, '1.0', statement_timestamp(), true,
$en$1. Using FPA
FPA helps your organization manage software projects, measure functional size in function points and keep a history of measurements. By accepting these terms, you agree to use FPA only for work authorized by your organization.

2. Your account
Use your own account and keep your credentials private. Sign out on shared devices. If you suspect unauthorized access, tell your organization’s administrator and contact fpa@codesolver.com.br.

3. Project information
Enter only information you are authorized to use. Members of your organization can view and edit project records according to their permissions. Check the recipients before sharing a report or export and protect any copies you keep.

4. Measurements and estimates
Results depend on the functions, counts and adjustment factors entered. Check the inputs and review the results before using them for planning, budgeting or contractual decisions.

5. Responsible use
Respect access restrictions and the rights of others. Do not attempt to access another organization’s records, interfere with the service or introduce harmful code.

6. Personal data
The privacy notice explains how FPA handles personal data and how to exercise your rights. You can review your acceptance history and download it under My data.

7. Changes and access
FPA displays the current terms and their effective date. Some changes require you to accept the new version before continuing to use projects. If you choose not to accept, you can still access My data and sign out. For questions about these terms, contact fpa@codesolver.com.br.$en$,
$pt$1. Uso do FPA
O FPA ajuda sua organização a gerenciar projetos de software, medir o tamanho funcional em pontos de função e manter o histórico das medições. Ao aceitar estes termos, você concorda em usar o FPA apenas para atividades autorizadas pela sua organização.

2. Sua conta
Use sua própria conta e mantenha suas credenciais em sigilo. Saia da conta em dispositivos compartilhados. Se suspeitar de acesso indevido, avise o administrador da sua organização e entre em contato pelo e-mail fpa@codesolver.com.br.

3. Informações dos projetos
Insira apenas informações que você tem autorização para usar. Os membros da sua organização podem consultar e editar os registros dos projetos de acordo com suas permissões. Confira os destinatários antes de compartilhar um relatório ou arquivo exportado e proteja as cópias que guardar.

4. Medições e estimativas
Os resultados dependem das funções, contagens e fatores de ajuste informados. Confira os dados e revise os resultados antes de usá-los em decisões de planejamento, orçamento ou contratação.

5. Uso responsável
Respeite as restrições de acesso e os direitos de terceiros. Não tente acessar registros de outra organização, interferir no serviço ou introduzir código malicioso.

6. Dados pessoais
O aviso de privacidade explica como o FPA trata seus dados pessoais e como exercer seus direitos. Em Meus dados, você pode consultar e baixar seu histórico de aceites.

7. Alterações e acesso
O FPA apresenta os termos vigentes e a data de início da vigência. Algumas alterações exigem que você aceite a nova versão antes de continuar a usar os projetos. Se optar por não aceitar, você ainda pode acessar Meus dados e sair da conta. Em caso de dúvidas sobre estes termos, escreva para fpa@codesolver.com.br.$pt$);
$$;

CREATE FUNCTION initialize_service_terms() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM seed_service_terms(NEW.tenant);
    RETURN NEW;
END;
$$;

CREATE FUNCTION prevent_service_terms_changes() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Published service terms and acceptances are immutable';
END;
$$;

CREATE TRIGGER immutable_service_terms_versions BEFORE UPDATE OR DELETE ON service_terms_versions
    FOR EACH ROW EXECUTE FUNCTION prevent_service_terms_changes();
CREATE TRIGGER immutable_service_terms_texts BEFORE UPDATE OR DELETE ON service_terms_texts
    FOR EACH ROW EXECUTE FUNCTION prevent_service_terms_changes();

CREATE VIEW current_privacy_policy AS
    SELECT t.text_id, t.version, t.locale, t.body, t.sha256, v.effective_at
    FROM privacy_policy_texts t JOIN privacy_policy_versions v USING (version)
    WHERE v.effective_at = (
        SELECT max(effective_at) FROM privacy_policy_versions
        WHERE effective_at <= statement_timestamp()
    );

CREATE FUNCTION publish_privacy_policy(
    p_version text, p_effective_at timestamptz, p_en text, p_pt text
) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(hashtextextended('privacy_policy', 0));
    IF p_effective_at < statement_timestamp() OR EXISTS (
        SELECT 1 FROM privacy_policy_versions WHERE effective_at >= p_effective_at
    ) THEN
        RAISE EXCEPTION 'The new policy must take effect after all previous versions and no earlier than publication';
    END IF;

    INSERT INTO privacy_policy_versions (version, effective_at)
    VALUES (p_version, p_effective_at);
    INSERT INTO privacy_policy_texts (version, locale, body, sha256)
    SELECT p_version, locale, body, encode(sha256(convert_to(body, 'UTF8')), 'hex')
    FROM (VALUES ('en', p_en), ('pt', p_pt)) AS texts(locale, body);
END;
$$;

CREATE FUNCTION prevent_privacy_policy_changes() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Published privacy policies are immutable';
END;
$$;

CREATE TRIGGER immutable_privacy_policy_versions BEFORE UPDATE OR DELETE ON privacy_policy_versions
    FOR EACH ROW EXECUTE FUNCTION prevent_privacy_policy_changes();
CREATE TRIGGER immutable_privacy_policy_texts BEFORE UPDATE OR DELETE ON privacy_policy_texts
    FOR EACH ROW EXECUTE FUNCTION prevent_privacy_policy_changes();

COMMIT;

--==============================================================================
-- Projetos de Análise por Pontos de Função (Multi Tenant)
--==============================================================================

CREATE TABLE projects (
    project     id,
    tenant      id,
    name        brief,
    description description,
    time        datetime        NOT NULL,
    "user"      id,
    count_type  varchar(20) NOT NULL DEFAULT 'application'
        CHECK (count_type IN ('application', 'development', 'enhancement'))
);

COMMENT ON TABLE projects               IS 'Project information.';
COMMENT ON COLUMN projects.project      IS 'Unique Project identificatier.';
COMMENT ON COLUMN projects.tenant       IS 'Tenant owner of the Project.';
COMMENT ON COLUMN projects.name         IS 'Name of the Project.';
COMMENT ON COLUMN projects.description  IS 'Description of the Project.';
COMMENT ON COLUMN projects.time         IS 'Project registration time.';
COMMENT ON COLUMN projects.user         IS 'User responsible for the Project.';

ALTER TABLE projects ADD
    CONSTRAINT pk_projects
    PRIMARY KEY (project);

COMMENT ON INDEX pk_projects IS 'Primary key for the Project.';

ALTER TABLE projects ADD
    CONSTRAINT fk_projects_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_projects_tenant ON projects (tenant);

COMMENT ON INDEX ix_projects_tenant IS 'Index to management access on tenant scope.';

ALTER TABLE projects ADD
    CONSTRAINT fk_projects_user
    FOREIGN KEY ("user")
    REFERENCES users ("user");

CREATE INDEX ix_projects_user ON projects ("user");

COMMENT ON INDEX ix_projects_user IS 'Reference index for Users.';

CREATE UNIQUE INDEX uq_projects_tenant_name ON projects(tenant, name);

COMMENT ON INDEX uq_projects_tenant_name IS 'Unique Project Name on a Tenant.';

CREATE TABLE frontiers (
    frontier    id,
    project     id,
    tenant      id,
    name        brief,
    description description,
    use_adjustment_factors boolean NOT NULL DEFAULT false,
    use_empirical_factors boolean NOT NULL DEFAULT false
);

COMMENT ON TABLE frontiers                IS 'Frontier for group Functions on a Project.';
COMMENT ON COLUMN frontiers.frontier      IS 'Unique identifier for Frontier.';
COMMENT ON COLUMN frontiers.project       IS 'Project Identifier.';
COMMENT ON COLUMN frontiers.tenant        IS 'Tenant owner of the Frontier.';
COMMENT ON COLUMN frontiers.name          IS 'Frontier`s Name.';
COMMENT ON COLUMN frontiers.description   IS 'Frontier`s Description';

ALTER TABLE frontiers ADD 
    CONSTRAINT pk_frontiers
    PRIMARY KEY (frontier);

COMMENT ON INDEX pk_frontiers IS 'Primary key for Frontiers.';

ALTER TABLE frontiers ADD
    CONSTRAINT fk_frontiers_project
    FOREIGN KEY (project)
    REFERENCES projects (project);

CREATE INDEX ix_frontiers_project ON frontiers (project);

COMMENT ON INDEX ix_frontiers_project IS 'Index to relate Frontiers and Projects.';

ALTER TABLE frontiers ADD
    CONSTRAINT fk_frontiers_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_frontiers_tenant ON frontiers (tenant);

COMMENT ON INDEX ix_frontiers_tenant IS 'Index to management access on tenant scope.';

CREATE UNIQUE INDEX uq_frontiers_project_name ON frontiers (project, name);

COMMENT ON INDEX uq_frontiers_project_name IS 'Unique index for exclusive frontiers`s name on a Project.';

CREATE TABLE frontier_counts (
    count_id uuid PRIMARY KEY,
    frontier uuid NOT NULL REFERENCES frontiers(frontier) ON DELETE CASCADE,
    tenant uuid NOT NULL REFERENCES tenants(tenant),
    source_count uuid REFERENCES frontier_counts(count_id) ON DELETE SET NULL,
    name varchar(255) NOT NULL,
    stage varchar(255) NOT NULL DEFAULT '',
    count_type varchar(20) NOT NULL CHECK (count_type IN ('application', 'development', 'enhancement')),
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    use_adjustment_factors boolean NOT NULL DEFAULT false,
    use_empirical_factors boolean NOT NULL DEFAULT false,
    closed_at timestamptz,
    frozen_functions jsonb,
    result jsonb,
    original_frozen_functions jsonb,
    original_result jsonb,
    reconciled_at timestamptz,
    generated_application boolean NOT NULL DEFAULT false,
    UNIQUE (count_id, frontier, tenant),
    CHECK (
        (closed_at IS NULL AND frozen_functions IS NULL AND result IS NULL) OR
        (closed_at IS NOT NULL AND frozen_functions IS NOT NULL
            AND jsonb_typeof(frozen_functions) = 'array'
            AND result IS NOT NULL AND jsonb_typeof(result) = 'object')
    ),
    CONSTRAINT ck_generated_application CHECK (NOT generated_application OR count_type = 'application')
);

CREATE INDEX ix_frontier_counts_frontier ON frontier_counts(frontier, created_at DESC);

CREATE UNIQUE INDEX ux_frontier_counts_generated_application
    ON frontier_counts(source_count) WHERE generated_application;

CREATE TABLE factors (
    frontier    id NOT NULL,
    factor      factor_type NOT NULL,
    tenant      id,
    influence   influence_type NOT NULL,
    count_id    uuid NOT NULL
);

COMMENT ON TABLE factors            IS 'Adjustments Factors for the Frontire.';
COMMENT ON COLUMN factors.factor    IS 'Adjustment Fator for the Frontier.';
COMMENT ON COLUMN factors.tenant    IS 'Tenant owner of the Frontier.';
COMMENT ON COLUMN factors.frontier  IS 'Frontier identifier.';
COMMENT ON COLUMN factors.influence	IS 'Influence value for the factor on this Frontier.';

ALTER TABLE factors ADD
    CONSTRAINT pk_factors
    PRIMARY KEY (count_id, factor);

COMMENT ON INDEX pk_factors IS 'Primary key for the Factor`s Types in a Count.';

ALTER TABLE factors ADD
    CONSTRAINT fk_factors_frontier
    FOREIGN KEY (frontier)
    REFERENCES frontiers (frontier)
    ON DELETE CASCADE;

ALTER TABLE factors ADD
    CONSTRAINT fk_factors_count
    FOREIGN KEY (count_id, frontier, tenant)
    REFERENCES frontier_counts (count_id, frontier, tenant)
    ON DELETE CASCADE;

CREATE INDEX ix_factors_frontier ON factors (frontier);

COMMENT ON INDEX ix_factors_frontier IS 'Index to relate to Frontier.';

CREATE INDEX ix_factors_factor ON factors (factor);

COMMENT ON INDEX ix_factors_factor IS 'Index to relate to Fator`s Types.';

ALTER TABLE factors ADD
    CONSTRAINT fk_factors_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_factors_tenant ON factors (tenant);

COMMENT ON INDEX ix_factors_tenant IS 'Index to management access on tenant scope.';

CREATE INDEX ix_factors_influence ON factors (influence);

COMMENT ON INDEX ix_factors_influence IS 'Influence value for the Factor`s Type on this Frontier.';

CREATE TABLE empiricals (
    frontier    id NOT NULL,
    empirical   empirical_type NOT NULL,
    tenant      id,
    value       INTEGER NOT NULL,
    count_id    uuid NOT NULL
);

COMMENT ON TABLE empiricals            IS 'Empirical Adjusts Factors for the Frontier.';
COMMENT ON COLUMN empiricals.frontier  IS 'Frontier identifier.';
COMMENT ON COLUMN empiricals.empirical IS 'Empirical`s Factor.';
COMMENT ON COLUMN empiricals.tenant    IS 'Tenant owner of the Empirical.';
COMMENT ON COLUMN empiricals.value     IS 'Percent of influence for the Empirical`s Factor.';

ALTER TABLE empiricals ADD
    CONSTRAINT pk_empiricals
    PRIMARY KEY (count_id, empirical);

COMMENT ON INDEX pk_empiricals IS 'Primary key for the Empirical`s Factors in a Count.';

ALTER TABLE empiricals ADD
    CONSTRAINT fk_empiricals_frontier
    FOREIGN KEY (frontier)
    REFERENCES frontiers (frontier)
    ON DELETE CASCADE;

ALTER TABLE empiricals ADD
    CONSTRAINT fk_empiricals_count
    FOREIGN KEY (count_id, frontier, tenant)
    REFERENCES frontier_counts (count_id, frontier, tenant)
    ON DELETE CASCADE;

CREATE INDEX ix_empiricals_frontier ON empiricals (frontier);

COMMENT ON INDEX ix_empiricals_frontier IS 'Index to relate to Frontier.';

CREATE INDEX ix_empiricals_empirical ON empiricals (empirical);

COMMENT ON INDEX ix_empiricals_empirical IS 'Index to relate to Empirical`s Factors.';

ALTER TABLE empiricals ADD
    CONSTRAINT fk_empiricals_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_empiricals_tenant ON empiricals (tenant);

COMMENT ON INDEX ix_empiricals_tenant IS 'Index to management access on tenant scope.';

CREATE TABLE functions (
    function    id,
    frontier    id,
    tenant      id,
    type        function_type NOT NULL,
    name        brief,
    description description,
    der_count   integer
        CHECK (der_count IS NULL OR (type IN ('EE', 'CE', 'SE') AND der_count > 0)),
    der_details jsonb
        CHECK (der_details IS NULL OR (type IN ('EE', 'CE', 'SE') AND jsonb_typeof(der_details) = 'object')),
    count_action varchar(20) NOT NULL DEFAULT 'regular'
        CHECK (count_action IN ('regular', 'added', 'changed', 'deleted', 'conversion')),
    previous_points integer,
    count_id    uuid NOT NULL,
    baseline_function_id uuid,
    CONSTRAINT function_previous_points_check CHECK (
        (count_action = 'changed' AND previous_points IS NOT NULL AND (
            (type = 'ALI' AND previous_points IN (7, 10, 15)) OR
            (type = 'AIE' AND previous_points IN (5, 7, 10)) OR
            (type IN ('EE', 'CE') AND previous_points IN (3, 4, 6)) OR
            (type = 'SE' AND previous_points IN (4, 5, 7))
        )) OR (count_action <> 'changed' AND previous_points IS NULL)
    )
);

COMMENT ON TABLE functions              IS 'Set of All Functions for the Frontier.';
COMMENT ON COLUMN functions.function    IS 'Unique identifier for Function.';
COMMENT ON COLUMN functions.frontier    IS 'Identifier of the Frontier that owns the Function.';
COMMENT ON COLUMN functions.tenant      IS 'Tenant owner of the Function';
COMMENT ON COLUMN functions.type        IS 'Functions`s type.';
COMMENT ON COLUMN functions.name        IS 'Name of the Function.';
COMMENT ON COLUMN functions.description IS 'Description for the Function.';

ALTER TABLE functions ADD 
    CONSTRAINT pk_functions
    PRIMARY KEY (function);

COMMENT ON INDEX pk_functions IS 'Primary key for Functions.';

ALTER TABLE functions ADD
    CONSTRAINT fk_functions_frontier
    FOREIGN KEY (frontier)
    REFERENCES frontiers (frontier);

ALTER TABLE functions ADD
    CONSTRAINT fk_functions_count
    FOREIGN KEY (count_id, frontier, tenant)
    REFERENCES frontier_counts (count_id, frontier, tenant);

CREATE INDEX ix_functions_frontier ON functions (frontier);

COMMENT ON INDEX ix_functions_frontier IS 'Reference index to the function`s owning frontier.';

ALTER TABLE functions ADD
    CONSTRAINT fk_functions_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_functions_tenant ON functions (tenant);

COMMENT ON INDEX ix_functions_tenant IS 'Index to management access on tenant scope.';

CREATE INDEX ix_functions_type ON functions (type);

COMMENT ON INDEX ix_functions_type IS 'Reference index to the functions`s type.';

CREATE TABLE functions_datas () INHERITS (functions);

COMMENT ON TABLE functions_datas                IS 'Set of Functions of type Data (ALI, AIE) for the Frontier.';
COMMENT ON COLUMN functions_datas.function      IS 'Unique identifier for Function.';
COMMENT ON COLUMN functions_datas.frontier      IS 'Identifier of the Frontier that owns the Function.';
COMMENT ON COLUMN functions_datas.tenant        IS 'Tenant owner of the Function';
COMMENT ON COLUMN functions_datas.type          IS 'Functions`s type. Only for Data on type 1 and 2.';
COMMENT ON COLUMN functions_datas.name          IS 'Name of the Function.';
COMMENT ON COLUMN functions_datas.description   IS 'Description for the Function.';

ALTER TABLE functions_datas ADD 
    CONSTRAINT pk_functions_datas
    PRIMARY KEY (function);

COMMENT ON INDEX pk_functions_datas IS 'Primary key for Functions of type Data.';

ALTER TABLE functions_datas ADD
    CONSTRAINT fk_functions_datas_frontier
    FOREIGN KEY (frontier)
    REFERENCES frontiers (frontier);

ALTER TABLE functions_datas ADD
    CONSTRAINT fk_functions_datas_count
    FOREIGN KEY (count_id, frontier, tenant)
    REFERENCES frontier_counts (count_id, frontier, tenant);

CREATE INDEX ix_functions_datas_count ON functions_datas(count_id);

CREATE INDEX ix_functions_datas_frontier ON functions_datas (frontier);

COMMENT ON INDEX ix_functions_datas_frontier IS 'Reference index to the Functions`s owning Frontier.';

ALTER TABLE functions_datas ADD
    CONSTRAINT fk_functions_datas_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_functions_datas_tenant ON functions_datas (tenant);

COMMENT ON INDEX ix_functions_datas_tenant IS 'Index to management access on tenant scope.';

CREATE INDEX ix_functions_datas_type ON functions_datas (type);

COMMENT ON INDEX ix_functions_datas_type IS 'Reference index to the functions`s type.';

ALTER TABLE functions_datas ADD 
    CONSTRAINT check_functions_datas_type
    CHECK (type IN ('ALI', 'AIE'));

CREATE TABLE functions_transactions () INHERITS (functions);

COMMENT ON TABLE functions_transactions                 IS 'Set of Functions of type Transaction (EE, CE, SE) for the Frontier.';
COMMENT ON COLUMN functions_transactions.function       IS 'Unique identifier for Function.';
COMMENT ON COLUMN functions_transactions.frontier       IS 'Identifier of the Frontier that owns the Function.';
COMMENT ON COLUMN functions_transactions.tenant         IS 'Tenant owner of the Function.';
COMMENT ON COLUMN functions_transactions.type           IS 'Functions`s type. Only for Transactions on type 3, 4 and 5.';
COMMENT ON COLUMN functions_transactions.name           IS 'Name of the Function.';
COMMENT ON COLUMN functions_transactions.description    IS 'Description for the Function.';

ALTER TABLE functions_transactions ADD 
    CONSTRAINT pk_functions_transactions
    PRIMARY KEY (function);

COMMENT ON INDEX pk_functions_transactions IS 'Primary key for Functions of type Transaction.';

ALTER TABLE functions_transactions ADD
    CONSTRAINT fk_functions_transactions_frontier
    FOREIGN KEY (frontier)
    REFERENCES frontiers (frontier);

ALTER TABLE functions_transactions ADD
    CONSTRAINT fk_functions_transactions_count
    FOREIGN KEY (count_id, frontier, tenant)
    REFERENCES frontier_counts (count_id, frontier, tenant);

CREATE INDEX ix_functions_transactions_count ON functions_transactions(count_id);

CREATE INDEX ix_functions_transactions_frontier ON functions_transactions (frontier);

COMMENT ON INDEX ix_functions_transactions_frontier IS 'Reference index to the Function`s owning Frontier.';

ALTER TABLE functions_transactions ADD
    CONSTRAINT fk_functions_transactions_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_functions_transactions_tenant ON functions_transactions (tenant);

COMMENT ON INDEX ix_functions_transactions_tenant IS 'Index to management access on tenant scope.';

CREATE INDEX ix_functions_transactions_type ON functions_transactions (type);

COMMENT ON INDEX ix_functions_transactions_type IS 'Reference index to the functions`s type.';

ALTER TABLE functions_transactions ADD 
    CONSTRAINT check_functions_transactions_type
    CHECK (type IN ('CE', 'EE', 'SE'));

CREATE TABLE alrs (
    function    id,
    alr         id,
    tenant      id
);

COMMENT ON TABLE alrs           IS 'Referenced Logical Files.';
COMMENT ON COLUMN alrs.function IS 'Unique identifier for a Function of type Transaction..';
COMMENT ON COLUMN alrs.alr      IS 'Unique identifier for a Function if type Data.';
COMMENT ON COLUMN alrs.tenant   IS 'Tenant owner of the Function.';

ALTER TABLE alrs ADD
    CONSTRAINT pk_alrs
    PRIMARY KEY (function, alr);

COMMENT ON INDEX pk_alrs IS 'Index for association between Transaction and Data functions.';

ALTER TABLE alrs ADD 
    CONSTRAINT fk_alrs_function
    FOREIGN KEY (function)
    REFERENCES functions_transactions (function)
    ON DELETE CASCADE;

CREATE INDEX ix_alrs_function ON alrs (function);

COMMENT ON INDEX ix_alrs_function IS 'Reference index to the functions of type Transaction.';

ALTER TABLE alrs ADD
    CONSTRAINT fk_alrs_alr
    FOREIGN KEY (alr)
    REFERENCES functions_datas (function)
    ON DELETE CASCADE;

CREATE INDEX ix_alrs_alr ON alrs (alr);

COMMENT ON INDEX ix_alrs_alr IS 'Reference index to the functions of type Data.';

ALTER TABLE alrs ADD
    CONSTRAINT fk_alrs_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_alrs_tenant ON alrs (tenant);

COMMENT ON INDEX ix_alrs_tenant IS 'Index to management access on tenant scope.';

CREATE TABLE rlrs (
    function    id,
    name        brief,
    description description,
    tenant      id
);

COMMENT ON TABLE rlrs               IS 'Referenced Logical Records.';
COMMENT ON COLUMN rlrs.function     IS 'Unique identifier for a Function.';
COMMENT ON COLUMN rlrs.name         IS 'Name of the Referenced Logical Record.';
COMMENT ON COLUMN rlrs.tenant       IS 'Tenant owner of the Function.';
COMMENT ON COLUMN rlrs.description  IS 'Description for the Referenced Logical Record.';

ALTER TABLE rlrs ADD
    CONSTRAINT pk_rlrs
    PRIMARY KEY (function, name);

COMMENT ON INDEX pk_rlrs IS 'Primary key for Referenced Logial Records.';

ALTER TABLE rlrs ADD 
    CONSTRAINT fk_rlrs_functions_datas
    FOREIGN KEY (function)
    REFERENCES functions_datas (function)
    ON DELETE CASCADE;

CREATE INDEX ix_rlrs_function ON rlrs (function);

COMMENT ON INDEX ix_rlrs_function IS 'Reference index to the Functions.';

ALTER TABLE rlrs ADD
    CONSTRAINT fk_rlrs_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_rlrs_tenant ON rlrs (tenant);

COMMENT ON INDEX ix_rlrs_tenant IS 'Index to management access on tenant scope.';

CREATE TABLE ders (
    function    id,
    rlr         brief,
    name        brief,
    description description,
    tenant      id
);

COMMENT ON TABLE ders               IS 'Referenced Elementary Data.';
COMMENT ON COLUMN ders.function     IS 'Unique identifier for a Referenced Elementary Data.';
COMMENT ON COLUMN ders.rlr          IS 'Identifier for a Referenced Logical Record.';
COMMENT ON COLUMN ders.name         IS 'Name of the Referenced Elementary Data.';
COMMENT ON COLUMN ders.description  IS 'Description for the Referenced Elementary Data.';
COMMENT ON COLUMN ders.tenant       IS 'Tenant owner of the Referenced Elementary Data.';

ALTER TABLE ders ADD
    CONSTRAINT pk_ders
    PRIMARY KEY (function, rlr, name);

COMMENT ON INDEX pk_ders IS 'Primary key for Referenced Rlementary Data.';

ALTER TABLE ders ADD
    CONSTRAINT fk_ders_rlrs
    FOREIGN KEY (function, rlr)
    REFERENCES rlrs (function, name)
    ON DELETE CASCADE;

CREATE INDEX ix_ders_rlr ON ders (function, rlr);

COMMENT ON INDEX ix_ders_rlr IS 'Reference index to the Referenced Logical Records.';

ALTER TABLE ders ADD
    CONSTRAINT fk_ders_tenant
    FOREIGN KEY (tenant)
    REFERENCES tenants (tenant);

CREATE INDEX ix_ders_tenant ON ders (tenant);
COMMENT ON INDEX ix_ders_tenant IS 'Index to management access on tenant scope.';
