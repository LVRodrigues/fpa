import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { RouterTestingHarness } from '@angular/router/testing';
import { environment } from '../../../environments/environment';
import { ServiceTermsComponent } from './service-terms.component';

describe('ServiceTermsComponent', () => {
	it('requires a new decision after a version change and restores the requested page', async () => {
		TestBed.configureTestingModule({
			providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([
				{ path: 'terms', component: ServiceTermsComponent },
				{ path: 'projects', component: ServiceTermsComponent },
			])],
		});
		const http = TestBed.inject(HttpTestingController);
		const router = TestBed.inject(Router);
		const navigate = spyOn(router, 'navigateByUrl').and.callThrough();
		const harness = await RouterTestingHarness.create('/terms?returnTo=%2Fprojects%3Fpage%3D2');
		const base = `${environment.apiBaseUrl}/me`;
		const current = `${base}/legal-documents?locale=en`;
		const decision = `${base}/legal-events`;
		const terms = { text_id: 'first', version: '1.0', locale: 'en', body: 'Title\nBody',
			effective_at: '2026-01-01T00:00:00Z', acceptance_required: true };
		http.expectOne(current).flush(terms);
		harness.detectChanges();
		const accept = () => harness.routeNativeElement!.querySelector('button')!.click();
		accept();
		const first = http.expectOne(decision);
		expect(first.request.body).toEqual({ text_id: 'first', action: 'accept' });
		first.flush({}, { status: 409, statusText: 'Conflict' });
		http.expectOne(current).flush({ ...terms, text_id: 'second', version: '2.0' });
		harness.detectChanges();
		expect(harness.routeNativeElement!.textContent).toContain('2.0');
		http.expectNone(decision);
		navigate.and.resolveTo(true);
		accept();
		const second = http.expectOne(decision);
		expect(second.request.body).toEqual({ text_id: 'second', action: 'accept' });
		second.flush(null, { status: 204, statusText: 'No Content' });
		expect(navigate).toHaveBeenCalledWith('/projects?page=2', { replaceUrl: true });
		http.verify();
	});
});
