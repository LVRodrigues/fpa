import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { catchError, map, of, switchMap, take } from 'rxjs';
import { ServiceTermsService } from '../services/service-terms.service';
import { AuthService } from '../services/auth.service';

export const isAdministrator = () =>
    inject(AuthService).isAdministrator() || inject(Router).parseUrl('/forbidden');

export const isAuthenticated = () => {
    const security = inject(OidcSecurityService);
    const router = inject(Router);

    return security.isAuthenticated$.pipe(
        take(1),
        map(({ isAuthenticated }) => {
            if (isAuthenticated) {
                return true;
            }
            return router.parseUrl('/forbidden');
        })
    );
};

export const checkLegalDocuments: CanActivateFn = (_route, state) => {
	const security = inject(OidcSecurityService);
	const router = inject(Router);
	const terms = inject(ServiceTermsService);
	const review = (path: string) => router.createUrlTree([path], { queryParams: { returnTo: state.url } });

	return security.isAuthenticated$.pipe(
		take(1),
		switchMap(({ isAuthenticated }) => isAuthenticated ? terms.current().pipe(
			map(document => {
				if (document.acceptance_required) {
					return review('/terms');
				}
				if (document.privacy_acknowledgment_required) {
					return review('/privacy');
				}
				return true;
			}),
			catchError(() => of(review('/terms'))),
		) : of(true)),
	);
};
