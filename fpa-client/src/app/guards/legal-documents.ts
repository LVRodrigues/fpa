import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { ActivatedRoute, Router } from '@angular/router';
import { catchError, throwError } from 'rxjs';
import { environment } from '../../environments/environment';

export function returnDestination(route: ActivatedRoute): string | null {
	const destination = route.snapshot.queryParamMap.get('returnTo');
	return destination && /^\/(home|users|projects)(?:[/?#]|$)/.test(destination) ? destination : null;
}

// A new version can take effect while the user is working on a project.
export const legalDocumentsInterceptor: HttpInterceptorFn = (request, next) => {
	const router = inject(Router);
	return next(request).pipe(catchError((error: HttpErrorResponse) => {
		if (request.url.startsWith(`${environment.apiBaseUrl}/`) && error.status === 403) {
			const code = error.error?.error;
			const path = code === 'TERMS_ACCEPTANCE_REQUIRED' ? '/terms'
				: code === 'PRIVACY_ACKNOWLEDGMENT_REQUIRED' ? '/privacy' : null;
			if (path && !router.url.startsWith('/terms') && !router.url.startsWith('/privacy')) {
				void router.navigate([path], { queryParams: { returnTo: router.url }, replaceUrl: true });
			}
		}
		return throwError(() => error);
	}));
};
