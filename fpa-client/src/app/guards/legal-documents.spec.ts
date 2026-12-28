import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { RouterTestingHarness } from '@angular/router/testing';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { of } from 'rxjs';
import { environment } from '../../environments/environment';
import { HomeComponent } from '../components/home/home.component';
import { PrivacyComponent } from '../components/privacy/privacy.component';
import { ServiceTermsComponent } from '../components/service-terms/service-terms.component';
import { ServiceTermsService } from '../services/service-terms.service';
import { checkLegalDocuments } from './auth.guard';
import { legalDocumentsInterceptor } from './legal-documents';

describe('Required legal documents', () => {
	const destination = '/projects/one?count=two#summary';
	const policy = {
		text_id: 'privacy', version: '1.0', locale: 'en', body: 'Notice',
		effective_at: '2026-01-01T00:00:00Z', acknowledged_at: null,
	};
	let http: HttpTestingController;
	let router: Router;
	let pending: { acceptance_required: boolean; privacy_acknowledgment_required: boolean };

	beforeEach(() => {
		pending = { acceptance_required: true, privacy_acknowledgment_required: true };
		TestBed.configureTestingModule({
			providers: [
				provideHttpClient(withInterceptors([legalDocumentsInterceptor])), provideHttpClientTesting(),
				provideRouter([
					{ path: 'projects/:id', component: HomeComponent, canActivate: [checkLegalDocuments] },
					{ path: 'terms', component: ServiceTermsComponent },
					{ path: 'privacy', component: PrivacyComponent },
				]),
				{ provide: OidcSecurityService, useValue: { isAuthenticated$: of({ isAuthenticated: true }) } },
				{ provide: ServiceTermsService, useValue: {
					current: () => of({ ...policy, ...pending, text_id: 'terms', body: 'Title\nTerms' }),
					accept: () => {
						pending.acceptance_required = false;
						return of(undefined);
					},
				} },
			],
		});
		http = TestBed.inject(HttpTestingController);
		router = TestBed.inject(Router);
	});

	afterEach(() => http.verify());

	it('requires both decisions in order and restores the requested URL', async () => {
		const harness = await RouterTestingHarness.create(destination);
		expect(router.url).toContain('/terms?');
		harness.routeNativeElement!.querySelector('button')!.click();
		await harness.fixture.whenStable();
		expect(router.url).toContain('/privacy?');
		http.expectOne(`${environment.apiBaseUrl}/me/privacy-policy?locale=en`).flush(policy);
		harness.detectChanges();
		harness.routeNativeElement!.querySelector('button')!.click();
		const request = http.expectOne(`${environment.apiBaseUrl}/me/legal-events`);
		expect(request.request.body).toEqual({ text_id: 'privacy', action: 'acknowledge' });
		pending.privacy_acknowledgment_required = false;
		request.flush(null, { status: 204, statusText: 'No Content' });
		await harness.fixture.whenStable();
		expect(router.url).toBe(destination);
	});

	it('redirects an open project when the API requires a new acknowledgment', async () => {
		pending = { acceptance_required: false, privacy_acknowledgment_required: false };
		const harness = await RouterTestingHarness.create(destination);
		const url = `${environment.apiBaseUrl}/projects/one`;
		TestBed.inject(HttpClient).get(url).subscribe({ error: () => {} });
		http.expectOne(url).flush({ error: 'PRIVACY_ACKNOWLEDGMENT_REQUIRED' }, { status: 403, statusText: 'Forbidden' });
		await harness.fixture.whenStable();
		expect(router.url).toContain('/privacy?');
		expect(router.parseUrl(router.url).queryParams['returnTo']).toBe(destination);
		http.expectOne(`${environment.apiBaseUrl}/me/privacy-policy?locale=en`).flush(policy);
	});
});
