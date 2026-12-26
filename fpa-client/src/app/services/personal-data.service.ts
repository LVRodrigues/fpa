import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { environment } from '../../environments/environment';

export interface ContactDetails {
	name: string;
	email: string;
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
	deletion_request: DeletionRequest | null;
}

@Injectable({ providedIn: 'root' })
export class PersonalDataService {
	private readonly http = inject(HttpClient);
	private readonly url = `${environment.apiBaseUrl}/me`;

	read() {
		return this.http.get<PersonalData>(this.url);
	}

	correct(details: ContactDetails) {
		return this.http.put<ContactDetails>(this.url, details);
	}

	exportData() {
		return this.http.get(`${this.url}/export`, { responseType: 'blob' });
	}

	requestDeletion() {
		return this.http.post<DeletionRequest>(`${this.url}/deletion-request`, null);
	}
}
