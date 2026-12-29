import { inject, Injectable, LOCALE_ID } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { map, of, switchMap } from 'rxjs';
import { PersonalDataService } from './personal-data.service';

@Injectable({
	providedIn: 'root'
})
export class AuthService {

	private readonly locale = inject(LOCALE_ID);
	private readonly personalData = inject(PersonalDataService);

	private readonly security = inject(OidcSecurityService);
	readonly isAdministrator = toSignal(this.security.isAuthenticated$.pipe(
		switchMap(({ isAuthenticated }) => isAuthenticated ? this.security.getPayloadFromAccessToken() : of(null)),
		map(payload => {
			const roles = payload?.realm_access?.roles;
			return Array.isArray(roles) && roles.includes('administrator');
		}),
	), { initialValue: false });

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
