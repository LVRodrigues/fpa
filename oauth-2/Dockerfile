FROM quay.io/keycloak/keycloak:26.8.4 AS keycloak

FROM maven:3.9-eclipse-temurin-25 AS provider
COPY --from=keycloak /opt/keycloak/lib/lib/main /libs
COPY provider/ /src/
RUN javac --release 21 -cp '/libs/*' -d /classes /src/*.java \
    && jar --create --file /fpa-provider.jar -C /classes . -C /src META-INF

FROM keycloak
COPY --from=provider /fpa-provider.jar /opt/keycloak/providers/

ENV KEYCLOAK_ADMIN=admin
ENV KEYCLOAK_ADMIN_PASSWORD=admin

COPY themes/fpa/ /opt/keycloak/themes/fpa/
COPY themes/fpa/login/resources/img/app-logo.png /opt/keycloak/themes/fpa/email/resources/img/app-logo.png

COPY --chown=1000:0 \
    default-realm.json \
    tenant-01-realm.json \
    tenant-02-realm.json \
    /opt/keycloak/data/import/

EXPOSE 8080
EXPOSE 8443

ENTRYPOINT [ \
    "/opt/keycloak/bin/kc.sh", \
    "start-dev", \
    "--import-realm"]
