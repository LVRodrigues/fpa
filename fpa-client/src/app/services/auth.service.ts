import { inject, Injectable, LOCALE_ID } from '@angular/core';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { PersonalDataService } from './personal-data.service';

@Injectable({
	providedIn: 'root'
})
export class AuthService {

	private readonly locale = inject(LOCALE_ID);
	private readonly personalData = inject(PersonalDataService);

	constructor(
		private readonly security: OidcSecurityService
	) { }

	login() {
		this.security.authorize(undefined, { customParams: { ui_locales: this.locale } });
	}

	logout() {
		this.security.logoff().subscribe({
			error: () => console.error('Logout failed.'),
		});
	}

	isAuthenticated(): boolean {
		let authenticated = this.security.authenticated;
		return authenticated().isAuthenticated;
	}

	username(): string | undefined {
		const data = this.security.userData().userData;
		return this.personalData.nameFor(data?.sub) ?? data?.name;
	}
}
