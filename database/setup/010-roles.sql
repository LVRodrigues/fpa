--==============================================================================
-- Access Roles
--==============================================================================
CREATE ROLE "fpa-access";
COMMENT ON ROLE "fpa-access" IS 'Rules for operation users to access the FPA Management application.';

GRANT "fpa-access" TO "fpa-user";

--==============================================================================
-- Tables
--==============================================================================

GRANT SELECT                            ON tenants                  TO "fpa-access";
GRANT SELECT, INSERT                    ON users                    TO "fpa-access";
GRANT SELECT, INSERT                    ON deletion_requests        TO "fpa-access";
GRANT SELECT                            ON service_terms_versions, service_terms_texts TO "fpa-access";
GRANT SELECT, INSERT                    ON service_terms_acceptances TO "fpa-access";
GRANT SELECT                            ON privacy_policy_versions, privacy_policy_texts TO "fpa-access";
GRANT SELECT, INSERT                    ON privacy_policy_acknowledgments TO "fpa-access";
GRANT SELECT                            ON current_privacy_policy TO "fpa-access";
GRANT SELECT, INSERT                    ON versions                 TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON projects                 TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON frontiers                TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON frontier_counts          TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON empiricals               TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON factors                  TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON functions                TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON functions_datas          TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON functions_transactions   TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON alrs                     TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON rlrs                     TO "fpa-access";
GRANT SELECT, INSERT, UPDATE, DELETE    ON ders                     TO "fpa-access";

--==============================================================================
-- Legal document publication
--==============================================================================

REVOKE EXECUTE ON FUNCTION publish_service_terms(uuid, text, timestamptz, boolean, text, text) FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION seed_service_terms(uuid) FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION publish_privacy_policy(text, timestamptz, text, text) FROM PUBLIC;

--==============================================================================
-- Policies (Multi-Tenant)
--==============================================================================

ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenants_policy ON tenants
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE users ENABLE ROW LEVEL SECURITY;
CREATE POLICY users_policy ON users
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE deletion_requests ENABLE ROW LEVEL SECURITY;
CREATE POLICY deletion_requests_policy ON deletion_requests
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE service_terms_versions ENABLE ROW LEVEL SECURITY;
CREATE POLICY service_terms_versions_policy ON service_terms_versions
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE service_terms_texts ENABLE ROW LEVEL SECURITY;
CREATE POLICY service_terms_texts_policy ON service_terms_texts
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE service_terms_acceptances ENABLE ROW LEVEL SECURITY;
CREATE POLICY service_terms_acceptances_policy ON service_terms_acceptances
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE privacy_policy_acknowledgments ENABLE ROW LEVEL SECURITY;
CREATE POLICY privacy_policy_acknowledgments_policy ON privacy_policy_acknowledgments
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE projects ENABLE ROW LEVEL SECURITY;
CREATE POLICY projects_policy ON projects
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE empiricals ENABLE ROW LEVEL SECURITY;
CREATE POLICY empiricals_policy ON empiricals
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE factors ENABLE ROW LEVEL SECURITY;
CREATE POLICY factors_policy ON factors
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE frontiers ENABLE ROW LEVEL SECURITY;
CREATE POLICY frontiers_policy ON frontiers
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE frontier_counts ENABLE ROW LEVEL SECURITY;
CREATE POLICY frontier_counts_policy ON frontier_counts
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE functions ENABLE ROW LEVEL SECURITY;
CREATE POLICY functions_policy ON functions
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE functions_datas ENABLE ROW LEVEL SECURITY;
CREATE POLICY functions_datas_policy ON functions_datas
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE functions_transactions ENABLE ROW LEVEL SECURITY;
CREATE POLICY functions_transactions_policy ON functions_transactions
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE alrs ENABLE ROW LEVEL SECURITY;
CREATE POLICY alrs_policy ON alrs
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE rlrs ENABLE ROW LEVEL SECURITY;
CREATE POLICY rlrs_policy ON rlrs
USING (tenant = current_setting('app.current_tenant')::UUID);

ALTER TABLE ders ENABLE ROW LEVEL SECURITY;
CREATE POLICY ders_policy ON ders
USING (tenant = current_setting('app.current_tenant')::UUID);
