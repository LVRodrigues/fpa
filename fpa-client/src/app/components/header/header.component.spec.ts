import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { provideRouter, Router } from '@angular/router';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { BehaviorSubject, of } from 'rxjs';
import { environment } from '../../../environments/environment';
import { AppComponent } from '../../app.component';
import { ServiceTermsService } from '../../services/service-terms.service';
import { routes } from '../../app.routes';

describe('User management navigation', () => {
	it('limits the header action and the page to administrators across token renewals', async () => {
		const session = new BehaviorSubject({ isAuthenticated: true });
		let roles = ['user'];
		const security = {
			isAuthenticated$: session,
			authenticated: () => session.value,
			userData: () => ({ userData: { sub: 'member-id', name: 'Member' } }),
			getPayloadFromAccessToken: () => of({ realm_access: { roles } }),
		};
		TestBed.configureTestingModule({
			imports: [AppComponent],
			providers: [provideRouter(routes), provideNoopAnimations(), provideHttpClient(), provideHttpClientTesting(),
				{ provide: OidcSecurityService, useValue: security },
				{ provide: ServiceTermsService, useValue: { current: () => of({ acceptance_required: false }) } }],
		});
		const fixture = TestBed.createComponent(AppComponent);
		const router = TestBed.inject(Router);
		const http = TestBed.inject(HttpTestingController);
		fixture.detectChanges();
		await router.navigateByUrl('/users');
		fixture.detectChanges();
		expect(router.url).toBe('/forbidden');
		expect(fixture.nativeElement.querySelector('header a')).toBeNull();

		roles = ['administrator'];
		session.next({ isAuthenticated: true });
		fixture.detectChanges();
		const actions = fixture.nativeElement.querySelectorAll('header button, header a');
		expect(actions[1].textContent).toContain('Change password');
		expect(actions[2].textContent).toContain('Manage users');
		expect(actions[3].textContent).toContain('Sign out');
		expect(actions[2].getAttribute('href')).toBe('/users');
		await router.navigateByUrl('/users');
		fixture.detectChanges();
		http.expectOne(req => req.url === `${environment.apiBaseUrl}/users`).flush({ records: 0, items: [] });
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('main h1').textContent).toContain('Manage users');
		expect(fixture.nativeElement.querySelector('mat-dialog-container')).toBeNull();

		roles = ['user'];
		session.next({ isAuthenticated: true });
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('header a')).toBeNull();
		http.verify();
	});
});
