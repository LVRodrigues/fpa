--==============================================================================
-- Funções para tratamento de tipos UUID.
--==============================================================================

CREATE EXTENSION "uuid-ossp";

--==============================================================================
-- Terms of service and privacy policy
--==============================================================================

-- An optional revision never clears an outstanding mandatory acceptance.
CREATE FUNCTION service_terms_pending(p_tenant uuid, p_user uuid, p_issuer text)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT NOT EXISTS (
        SELECT 1 FROM service_terms_acceptances a
        JOIN legal.service_terms_versions v USING (version)
        WHERE a.tenant = p_tenant AND a."user" = p_user AND a.issuer = p_issuer
          AND v.effective_at <= statement_timestamp()
          AND v.effective_at >= (
              SELECT max(effective_at) FROM legal.service_terms_versions
              WHERE requires_acceptance AND effective_at <= statement_timestamp()
          )
    );
$$;

-- Publish both translations atomically. The API takes the shared lock when accepting.
CREATE FUNCTION legal.publish_service_terms(
    p_version text, p_effective_at timestamptz,
    p_requires_acceptance boolean, p_en text, p_pt text
) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(hashtextextended('service_terms', 0));
    IF EXISTS (SELECT 1 FROM legal.service_terms_versions) THEN
        IF p_effective_at < statement_timestamp() OR EXISTS (
            SELECT 1 FROM legal.service_terms_versions WHERE effective_at >= p_effective_at
        ) THEN
            RAISE EXCEPTION 'New terms must take effect after all previous versions and no earlier than publication';
        END IF;
    ELSIF NOT p_requires_acceptance OR p_effective_at > statement_timestamp() THEN
        RAISE EXCEPTION 'Initial terms must be effective immediately and require acceptance';
    END IF;

    INSERT INTO legal.service_terms_versions (version, effective_at, requires_acceptance)
    VALUES (p_version, p_effective_at, p_requires_acceptance);
    INSERT INTO legal.service_terms_texts (version, locale, body, sha256)
    SELECT p_version, locale, body, encode(sha256(convert_to(body, 'UTF8')), 'hex')
    FROM (VALUES ('en', p_en), ('pt', p_pt)) AS texts(locale, body);
END;
$$;

CREATE FUNCTION legal.prevent_service_terms_changes() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Published service terms are immutable';
END;
$$;

CREATE TRIGGER immutable_service_terms_versions BEFORE UPDATE OR DELETE ON legal.service_terms_versions
    FOR EACH ROW EXECUTE FUNCTION legal.prevent_service_terms_changes();
CREATE TRIGGER immutable_service_terms_texts BEFORE UPDATE OR DELETE ON legal.service_terms_texts
    FOR EACH ROW EXECUTE FUNCTION legal.prevent_service_terms_changes();

CREATE FUNCTION legal.publish_privacy_policy(
    p_version text, p_effective_at timestamptz, p_en text, p_pt text
) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(hashtextextended('privacy_policy', 0));
    IF p_effective_at < statement_timestamp() OR EXISTS (
        SELECT 1 FROM legal.privacy_policy_versions WHERE effective_at >= p_effective_at
    ) THEN
        RAISE EXCEPTION 'The new policy must take effect after all previous versions and no earlier than publication';
    END IF;

    INSERT INTO legal.privacy_policy_versions (version, effective_at)
    VALUES (p_version, p_effective_at);
    INSERT INTO legal.privacy_policy_texts (version, locale, body, sha256)
    SELECT p_version, locale, body, encode(sha256(convert_to(body, 'UTF8')), 'hex')
    FROM (VALUES ('en', p_en), ('pt', p_pt)) AS texts(locale, body);
END;
$$;

CREATE FUNCTION legal.prevent_privacy_policy_changes() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Published privacy policies are immutable';
END;
$$;

CREATE TRIGGER immutable_privacy_policy_versions BEFORE UPDATE OR DELETE ON legal.privacy_policy_versions
    FOR EACH ROW EXECUTE FUNCTION legal.prevent_privacy_policy_changes();
CREATE TRIGGER immutable_privacy_policy_texts BEFORE UPDATE OR DELETE ON legal.privacy_policy_texts
    FOR EACH ROW EXECUTE FUNCTION legal.prevent_privacy_policy_changes();
