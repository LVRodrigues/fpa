import { ApplicationConfig, provideZoneChangeDetection } from '@angular/core';
import { provideRouter } from '@angular/router';

import { routes } from './app.routes';
import { provideAnimationsAsync } from '@angular/platform-browser/animations/async';
import { provideHttpClient, withInterceptors, withXhr } from '@angular/common/http';
import { legalDocumentsInterceptor } from './guards/legal-documents';
import { authConfig } from './auth.config';
import { authInterceptor, provideAuth, withAppInitializerAuthCheck } from 'angular-auth-oidc-client';

export const appConfig: ApplicationConfig = {
	providers: [
		provideZoneChangeDetection({ eventCoalescing: true }),
		provideRouter(routes),
		provideAnimationsAsync(),
		provideAuth(authConfig, withAppInitializerAuthCheck()),
		provideHttpClient(withXhr(), withInterceptors([authInterceptor(), legalDocumentsInterceptor])),
	]
};
