FROM quay.io/keycloak/keycloak:26.7.4

ENV KEYCLOAK_ADMIN=admin
ENV KEYCLOAK_ADMIN_PASSWORD=admin

COPY themes/fpa/ /opt/keycloak/themes/fpa/
COPY themes/fpa/login/resources/img/app-logo.png /opt/keycloak/themes/fpa/email/resources/img/app-logo.png

COPY --chown=1000:0 \
    default-realm.json \
    tenant-01-realm.json \
    tenant-02-realm.json \
    /opt/keycloak/data/import/

# The default realm is supplied separately from the tracked tenant exports.
RUN sed -i \
    -e '/"loginTheme"[[:space:]]*:/d; /"emailTheme"[[:space:]]*:/d' \
    -e '/"realm"[[:space:]]*:[[:space:]]*"default"/a\  "loginTheme" : "fpa",\n  "emailTheme" : "fpa",' \
    /opt/keycloak/data/import/default-realm.json

EXPOSE 8080
EXPOSE 8443

ENTRYPOINT [ \
    "/opt/keycloak/bin/kc.sh", \
    "start-dev", \
    "--import-realm"]
