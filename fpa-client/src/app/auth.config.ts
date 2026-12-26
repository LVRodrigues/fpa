import { LogLevel, PassedInitialConfig } from 'angular-auth-oidc-client';
import { environment } from '../environments/environment';

export const authConfig: PassedInitialConfig = {
	config: {
		logLevel: LogLevel.None,
		authority: 'http://localhost:8080/realms/default', 
		redirectUrl: document.baseURI,
		postLogoutRedirectUri: document.baseURI,
		clientId: 'fpa-client',
		scope: 'openid profile offline_access ', // + your scopes
		responseType: 'code',
		silentRenew: true,
		useRefreshToken: true,
		renewTimeBeforeTokenExpiresInSeconds: 30,
		secureRoutes: ['http://localhost:8080', environment.apiBaseUrl],
	}
};
