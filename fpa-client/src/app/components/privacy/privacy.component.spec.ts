import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { BehaviorSubject } from 'rxjs';
import { environment } from '../../../environments/environment';
import { PrivacyComponent } from './privacy.component';

const policy = {
	text_id: 'text-1', version: '1.0', locale: 'en', body: 'Introduction\n\nRights\nContact us\nfpa@codesolver.com.br',
	effective_at: '2026-01-01T00:00:00Z', acknowledged_at: null,
};
const publicUrl = `${environment.apiBaseUrl}/privacy-policy?locale=en`;
const privateUrl = `${environment.apiBaseUrl}/me/privacy-policy?locale=en`;
const eventUrl = `${environment.apiBaseUrl}/me/legal-events`;

describe('PrivacyComponent', () => {
	let fixture: ComponentFixture<PrivacyComponent>;
	let http: HttpTestingController;
	let session: BehaviorSubject<{ isAuthenticated: boolean }>;

	beforeEach(() => {
		session = new BehaviorSubject<{ isAuthenticated: boolean }>({ isAuthenticated: false });
		TestBed.configureTestingModule({
			imports: [PrivacyComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([]),
				{ provide: OidcSecurityService, useValue: { isAuthenticated$: session } }],
		});
		http = TestBed.inject(HttpTestingController);
		fixture = TestBed.createComponent(PrivacyComponent);
		http.expectOne(publicUrl).flush(policy);
		fixture.detectChanges();
	});

	afterEach(() => http.verify());

	it('shows the public notice without recording a visit or asking for acknowledgment', () => {
		expect(fixture.nativeElement.textContent).toContain('Introduction');
		expect(fixture.nativeElement.querySelector('a').href).toBe('mailto:fpa@codesolver.com.br');
		expect(fixture.nativeElement.querySelector('button')).toBeNull();
		http.expectNone(eventUrl);
	});

	it('requires a fresh action after publication and shows the saved acknowledgment', () => {
		session.next({ isAuthenticated: true });
		http.expectOne(privateUrl).flush(policy);
		fixture.detectChanges();
		const click = () => fixture.nativeElement.querySelector('button').click();
		click();
		click();
		const request = http.expectOne(eventUrl);
		expect(request.request.body).toEqual({ action: 'acknowledge', text_id: 'text-1' });
		request.flush({}, { status: 409, statusText: 'Conflict' });
		const revised = { ...policy, version: '2.0', text_id: 'text-2' };
		http.expectOne(privateUrl).flush(revised);
		fixture.detectChanges();
		expect(fixture.nativeElement.textContent).toContain('2.0');
		http.expectNone(eventUrl);
		click();
		const fresh = http.expectOne(eventUrl);
		expect(fresh.request.body.text_id).toBe('text-2');
		fresh.flush(null, { status: 204, statusText: 'No Content' });
		http.expectOne(privateUrl).flush({ ...revised, acknowledged_at: '2026-02-01T12:00:00Z' });
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('button')).toBeNull();
		expect(fixture.nativeElement.querySelector('[role="status"]').textContent).toContain('2026');
		session.next({ isAuthenticated: false });
		http.expectOne(publicUrl).flush(revised);
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('[role="status"]')).toBeNull();
	});
});
