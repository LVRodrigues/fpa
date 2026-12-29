--==============================================================================
-- Visões
--==============================================================================

CREATE VIEW legal.current_service_terms AS
    SELECT t.text_id, t.version, t.locale, t.body, t.sha256, v.effective_at
    FROM legal.service_terms_texts t JOIN legal.service_terms_versions v USING (version)
    WHERE v.effective_at = (
        SELECT max(effective_at) FROM legal.service_terms_versions
        WHERE effective_at <= statement_timestamp()
    );

CREATE VIEW legal.current_privacy_policy AS
    SELECT t.text_id, t.version, t.locale, t.body, t.sha256, v.effective_at
    FROM legal.privacy_policy_texts t JOIN legal.privacy_policy_versions v USING (version)
    WHERE v.effective_at = (
        SELECT max(effective_at) FROM legal.privacy_policy_versions
        WHERE effective_at <= statement_timestamp()
    );
