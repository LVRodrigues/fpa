FROM postgres:18.6

#ENV POSTGRES_PASSWORD='postgres'
ENV POSTGRES_DB='fpa'
ENV POSTGRES_USER='fpa-admin'
ENV POSTGRES_PASSWORD='fpa-pass'

COPY \
    setup/001-users-docker.sql \
    setup/003-database-roles.sql \
    setup/004-domains.sql \
    setup/005-schemas.sql \
    setup/006-tables.sql \
    setup/007-views.sql \
    setup/008-sequences.sql \
    setup/009-functions.sql \
    setup/010-roles.sql \
    setup/011-populate.sql \
    setup/012-project-adjustments.sql \
    setup/013-frontier-adjustments.sql \
    setup/014-transaction-der-count.sql \
    setup/015-transaction-der-details.sql \
    setup/016-ifpug-counting.sql \
    setup/017-frontier-counts.sql \
    setup/018-count-reconciliation.sql \
    setup/019-generated-application-counts.sql \
    setup/999-desenv.sql \
    /docker-entrypoint-initdb.d/

EXPOSE 5432