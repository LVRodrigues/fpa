import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../environments/environment';
import { PersonalDataComponent } from './personal-data.component';

const url = `${environment.apiBaseUrl}/me`;
const profile = {
	user: 'user-id', tenant: 'tenant-id', organization: 'Example', registered_at: '2026-02-20T12:00:00Z',
	name: 'Example User', first_name: 'Example', last_name: 'User', email: 'user@example.org', email_verified: true,
	projects: [{ project: 'one', name: 'Inventory' }],
	service_terms_acceptances: [{
		version: '1.0', accepted_at: '2026-02-20T12:00:00Z', text_id: 'one', locale: 'pt',
		body: 'Texto aceito', issuer: 'realm', sha256: 'hash',
	}],
	privacy_policy_acknowledgments: [{
		version: '2.0', acknowledged_at: '2026-03-20T12:00:00Z', text_id: 'two', locale: 'en',
		body: 'Original notice', issuer: 'realm', sha256: 'hash',
	}],
	deletion_request: null,
};

describe('PersonalDataComponent', () => {
	let fixture: ComponentFixture<PersonalDataComponent>;
	let http: HttpTestingController;

	beforeEach(() => {
		TestBed.configureTestingModule({
			imports: [PersonalDataComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations()],
		});
		http = TestBed.inject(HttpTestingController);
		fixture = TestBed.createComponent(PersonalDataComponent);
		http.expectOne({ method: 'GET', url }).flush(profile);
		fixture.detectChanges();
	});

	afterEach(() => http.verify());

	it('shows the profile and sends only valid contact fields for correction', () => {
		const component = fixture.componentInstance;
		expect(fixture.nativeElement.textContent).toContain('Inventory');
		expect(component.form.controls.first_name.value).toBe(profile.first_name);
		expect(component.form.controls.last_name.value).toBe(profile.last_name);
		component.form.controls.email.setValue('invalid');
		component.form.markAsDirty();
		component.save();
		http.expectNone(url);
		component.form.setValue({ first_name: '  New Name  ', last_name: ' Silva ', email: 'new@example.org' });
		component.save();
		const request = http.expectOne({ method: 'PUT', url });
		expect(request.request.body).toEqual({ first_name: 'New Name', last_name: 'Silva', email: 'new@example.org' });
		request.flush({ ...request.request.body, name: 'New Name Silva', email_verified: false });
		expect(component.profile()?.name).toBe('New Name Silva');
		expect(component.profile()?.email_verified).toBeFalse();
		expect(component.form.pristine).toBeTrue();
		expect(component.saved()).toBeTrue();
	});

	it('shows the original terms and version in the acceptance history', () => {
		const entry = fixture.nativeElement.querySelector('details details');
		expect(entry.querySelector('summary').textContent).toContain('1.0');
		expect(entry.querySelector('p').textContent).toBe('Texto aceito');
		expect(entry.querySelector('p').lang).toBe('pt');
	});

	it('displays the acknowledged notice independently of the terms of service', () => {
		const entry = fixture.nativeElement.querySelectorAll('details details')[1];
		expect(entry.querySelector('summary').textContent).toContain('2.0');
		expect(entry.querySelector('p').textContent).toBe('Original notice');
		expect(entry.querySelector('p').lang).toBe('en');
	});

	it('downloads the exported JSON without including personal data in the filename', () => {
		const create = spyOn(URL, 'createObjectURL').and.returnValue('blob:profile');
		const click = spyOn(HTMLAnchorElement.prototype, 'click');
		fixture.componentInstance.download();
		const request = http.expectOne({ method: 'GET', url: `${url}/export` });
		const blob = new Blob([JSON.stringify(profile)], { type: 'application/json' });
		request.flush(blob);
		expect(create).toHaveBeenCalledWith(blob);
		expect(click).toHaveBeenCalledTimes(1);
	});

	it('requires confirmation and prevents duplicate deletion requests', () => {
		const component = fixture.componentInstance;
		const endpoint = `${url}/deletion-request`;
		component.requestDeletion();
		http.expectNone(endpoint);
		fixture.nativeElement.querySelector('.delete').click();
		fixture.detectChanges();
		http.expectNone(endpoint);
		component.requestDeletion();
		component.requestDeletion();
		http.expectOne({ method: 'POST', url: endpoint }).flush({
			request_id: 'receipt-id', requested_at: '2026-02-20T12:00:00Z',
		}, { status: 202, statusText: 'Accepted' });
		fixture.detectChanges();
		expect(fixture.nativeElement.textContent).toContain('receipt-id');
		expect(fixture.nativeElement.querySelector('.delete')).toBeNull();
	});
});
