import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { map, take } from 'rxjs';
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
