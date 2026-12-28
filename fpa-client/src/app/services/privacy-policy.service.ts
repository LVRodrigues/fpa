import { HttpClient } from '@angular/common/http';
import { inject, Injectable, LOCALE_ID } from '@angular/core';
import { environment } from '../../environments/environment';
import { LegalText } from './service-terms.service';

export interface PrivacyPolicy extends LegalText {
	effective_at: string;
	acknowledged_at: string | null;
}

export interface PrivacyAcknowledgment extends LegalText {
	issuer: string;
	acknowledged_at: string;
}

@Injectable({ providedIn: 'root' })
export class PrivacyPolicyService {
	private readonly http = inject(HttpClient);
	private readonly locale = inject(LOCALE_ID).split('-')[0];
	private readonly url = environment.apiBaseUrl;

	current(authenticated: boolean) {
		const path = authenticated ? '/me/privacy-policy' : '/privacy-policy';
		return this.http.get<PrivacyPolicy>(this.url + path, { params: { locale: this.locale } });
	}

	acknowledge(textId: string) {
		return this.http.post<void>(`${this.url}/me/legal-events`, { text_id: textId, action: 'acknowledge' });
	}
}
