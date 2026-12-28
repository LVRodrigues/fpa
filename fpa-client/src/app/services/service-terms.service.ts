import { HttpClient, HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject, Injectable, LOCALE_ID } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, throwError } from 'rxjs';
import { environment } from '../../environments/environment';

export interface LegalText {
	text_id: string;
	version: string;
	locale: string;
	body: string;
	sha256: string;
}

export interface ServiceTerms extends LegalText {
	effective_at: string;
	acceptance_required: boolean;
}

export interface TermsAcceptance extends LegalText {
	issuer: string;
	accepted_at: string;
}

@Injectable({ providedIn: 'root' })
export class ServiceTermsService {
	private readonly http = inject(HttpClient);
	private readonly locale = inject(LOCALE_ID).split('-')[0];
	private readonly url = `${environment.apiBaseUrl}/me`;

	current() {
		return this.http.get<ServiceTerms>(`${this.url}/legal-documents`, {
			params: { locale: this.locale },
		});
	}

	accept(textId: string) {
		return this.http.post<void>(`${this.url}/legal-events`, { text_id: textId, action: 'accept' });
	}
}

// An already open project may receive a new mandatory version between navigations.
export const termsInterceptor: HttpInterceptorFn = (request, next) => {
	const router = inject(Router);
	return next(request).pipe(catchError((error: HttpErrorResponse) => {
		if (request.url.startsWith(`${environment.apiBaseUrl}/`) &&
			error.status === 403 && error.error?.error === 'TERMS_ACCEPTANCE_REQUIRED' &&
			!router.url.startsWith('/terms')) {
			void router.navigate(['/terms'], { queryParams: { returnTo: router.url }, replaceUrl: true });
		}
		return throwError(() => error);
	}));
};
