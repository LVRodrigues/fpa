import packageJson from '../../package.json';

export const environment = {
    version: packageJson.version,
    production: false,
    release: '2025-01-28T08:47:33-03:00',

    apiBaseUrl: 'http://localhost:5000/api',

    keycloak: {
        url: 'http://localhost:8080',
        realm: 'default',
        clientId: 'fpa-client',
        sessionTimeout: 300000
    }
};
