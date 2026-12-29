import { HttpClient } from '@angular/common/http';
import { inject, Injectable, signal } from '@angular/core';
import { tap } from 'rxjs';
import { PrivacyAcknowledgment } from './privacy-policy.service';
import { TermsAcceptance } from './service-terms.service';
import { environment } from '../../environments/environment';

export interface ContactInput {
	first_name: string;
	last_name: string;
	email: string;
}

export interface ContactDetails extends ContactInput {
	name: string;
	email_verified: boolean;
}

export interface DeletionRequest {
	request_id: string;
	requested_at: string;
}

export interface PersonalData extends ContactDetails {
	user: string;
	tenant: string;
	organization: string;
	registered_at: string;
	projects: { project: string; name: string }[];
	privacy_policy_acknowledgments: PrivacyAcknowledgment[];
	service_terms_acceptances: TermsAcceptance[];
	deletion_request: DeletionRequest | null;
}

@Injectable({ providedIn: 'root' })
export class PersonalDataService {
	private readonly http = inject(HttpClient);
	private readonly url = `${environment.apiBaseUrl}/me`;
	private readonly displayName = signal<{ user: string; name: string } | null>(null);

	nameFor(user: string): string | undefined {
		const profile = this.displayName();
		return profile?.user === user ? profile.name : undefined;
	}

	read() {
		return this.http.get<PersonalData>(this.url).pipe(
			tap(({ user, name }) => this.displayName.set({ user, name })),
		);
	}

	correct(details: ContactInput) {
		return this.http.put<ContactDetails>(this.url, details).pipe(
			tap(({ name }) => this.displayName.update(profile => profile && { ...profile, name })),
		);
	}

	changePassword(currentPassword: string, newPassword: string) {
		return this.http.put<void>(`${this.url}/password`, {
			current_password: currentPassword,
			new_password: newPassword,
		});
	}

	exportData() {
		return this.http.get(`${this.url}/export`, { responseType: 'blob' });
	}

	requestDeletion() {
		return this.http.post<DeletionRequest>(`${this.url}/deletion-request`, null);
	}
}
